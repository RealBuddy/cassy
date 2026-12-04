//! `cas violet draft`: a client-channel draft through the hub's Dispatch route.
//!
//! Client channels (for example `abundant-mines-external`) are served by the
//! Dispatch app, not Violet, so `violet_post` answers `not_member` there by
//! design. A draft stages the message and its files on the hub; nothing
//! reaches Slack until the operator opens the preview link and presses
//! Approve & post.
//!
//! One call validates the text, hashes the files, creates the draft, streams
//! each file to its upload URL, reads every file back from the hub, and only
//! then returns the preview link and its expiry. The hub takes the Cloud
//! bearer from this machine's Cassy login ([`cloud_token`]); the token is
//! never an argument, never logged and never printed. Upload and preview
//! URLs carry the draft's capability key, so only the preview link is shown.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use chrono::{DateTime, Utc};
use clap::Args;
use regex::Regex;
use serde_json::{Value, json};

use super::channels::service_url;
use super::files::{LocalFile, MAX_FILES_PER_MESSAGE, inspect_all};
use super::hub::VioletError;
use super::{RunContext, draft_check, print_json, required};

/// The hub's ceiling for a draft's text.
pub const MAX_TEXT_CHARS: usize = 900;
/// The hub's ceiling for all of a draft's attachments together.
pub const MAX_TOTAL_BYTES: u64 = 4 * 1024 * 1024;
const DRAFTS_PATH: &str = "/api/notify/drafts";

#[derive(Args, Debug, Clone)]
pub struct DraftArgs {
    /// Project id in the hub's notifier registry, for example abundant-mines
    #[arg(long)]
    pub project: String,
    /// Client channel name or ID registered for that project
    #[arg(long)]
    pub channel: String,
    /// Message text: at most 900 characters, no links, no @-mentions
    #[arg(long)]
    pub text: String,
    /// Local file to attach, read from disk (repeatable, up to 10, 4 MiB in total)
    #[arg(long = "file", value_name = "PATH")]
    pub files: Vec<PathBuf>,
    /// Violet hub endpoint, as in `cas integrate violet --url`.
    #[arg(long, default_value = cas_types::violet_compatibility::violet_hub_url())]
    pub url: String,
}

/// Schemes, `<…>` links, mail and tel, `www.` hosts, bare hosts on a common
/// TLD, and any dotted host followed by a path (`example.xyz/report`). A bare
/// `name.ext` on an uncommon TLD is a filename, not a link.
static LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)<[a-z][\w+.\-]*:[^<>\s|]+(?:\|[^<>\n]*)?>|\b[a-z][\w+.\-]*://\S+|\b(?:mailto|tel):\S+|\bwww\.[a-z0-9\-]+\.[a-z]{2,}|\b(?:[a-z0-9\-]+\.)+(?:com|org|net|io|dev|app|co|ai|us|uk|ly|gov|edu|info|biz)\b(?::\d+)?(?:/\S*)?|\b(?:[a-z0-9\-]+\.)+[a-z]{2,}(?::\d+)?/\S*",
    )
    .expect("link pattern")
});
/// Slack `<@U…>` / `<!here>` tokens, and `@name` not glued to a word (an
/// email's `@` follows a letter and is a link, not a mention).
static MENTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<[@!][^>]*>|(?:^|[^\p{L}\p{N}_.+%\-])@[\p{L}\p{N}_]").expect("mention pattern")
});

struct Attachment {
    file: LocalFile,
    content_type: &'static str,
}

/// A draft that passed every local check. Nothing has been sent.
pub struct Prepared {
    project: String,
    channel: String,
    text: String,
    attachments: Vec<Attachment>,
}

fn content_type(filename: &str) -> &'static str {
    match filename.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("pdf") => "application/pdf",
        Some("txt" | "md" | "log" | "csv") => "text/plain",
        _ => "application/octet-stream",
    }
}

/// Every local refusal, before a token is read or a byte is sent.
pub fn prepare(args: &DraftArgs) -> Result<Prepared, VioletError> {
    let project = required(&args.project, "--project")?;
    let channel = required(&args.channel, "--channel")?;
    let text = required(&args.text, "--text")?;
    let length = text.chars().count();
    if length > MAX_TEXT_CHARS {
        return Err(VioletError::local(
            "draft_text_too_long",
            format!("the text is {length} characters; a draft carries at most {MAX_TEXT_CHARS}"),
        ));
    }
    if let Some(link) = LINK.find(&text) {
        return Err(VioletError::local(
            "draft_text_has_link",
            format!("the text contains a link or address ({:?}); drafts carry none, so describe it or attach the file", link.as_str()),
        ));
    }
    if let Some(mention) = MENTION.find(&text) {
        return Err(VioletError::local(
            "draft_text_has_mention",
            format!("the text contains an @-mention ({:?}); drafts carry none, so name the person in plain words", mention.as_str().trim()),
        ));
    }
    if args.files.len() > MAX_FILES_PER_MESSAGE {
        return Err(VioletError::local(
            "invalid_input",
            format!("{} files given; a draft carries at most {MAX_FILES_PER_MESSAGE}", args.files.len()),
        ));
    }
    let files = inspect_all(&args.files)?;
    let total: u64 = files.iter().map(|file| file.size_bytes).sum();
    if total > MAX_TOTAL_BYTES {
        return Err(VioletError::local(
            "draft_files_too_large",
            format!("the files total {total} bytes; a draft carries at most {MAX_TOTAL_BYTES}"),
        ));
    }
    draft_check::check(&[draft_check::DraftMessage {
        label: None,
        text: &text,
        attached: files.iter().map(|file| file.filename.clone()).collect(),
    }])?;
    let attachments = files
        .into_iter()
        .map(|file| Attachment { content_type: content_type(&file.filename), file })
        .collect();
    Ok(Prepared { project, channel, text, attachments })
}

/// The bearer of this machine's Cassy Cloud login, from the project's
/// `cloud.json` or the machine-wide one.
fn cloud_token(cas_root: Option<&Path>) -> Result<String, VioletError> {
    let not_logged_in = || {
        VioletError::local(
            "not_logged_in",
            "no Cassy Cloud login on this machine; run `cas login`, then draft again",
        )
    };
    let config = match cas_root {
        Some(root) => crate::cloud::CloudConfig::load_from_cas_dir_inheriting_user_credentials(root),
        None => crate::cloud::CloudConfig::load_user(),
    }
    .map_err(|_| not_logged_in())?;
    config.token.filter(|token| !token.trim().is_empty()).ok_or_else(not_logged_in)
}

/// A draft the hub staged, with every file read back and matching.
pub struct Receipt {
    draft_id: String,
    preview_url: String,
    expires_at: DateTime<Utc>,
    channel: String,
    audience: String,
    files: Vec<(String, u64, String)>,
}

impl Receipt {
    fn expires_et(&self) -> String {
        crate::cli::release_report::eastern_time(self.expires_at)
    }

    fn to_json(&self) -> Value {
        json!({
            "ok": true,
            "draft_id": self.draft_id,
            "preview_url": self.preview_url,
            "expires_at": self.expires_at.to_rfc3339(),
            "expires_at_et": self.expires_et(),
            "channel": self.channel,
            "audience": self.audience,
            "files": self.files.iter().map(|(filename, size_bytes, sha256)| json!({
                "filename": filename, "size_bytes": size_bytes, "sha256": sha256, "verified": true,
            })).collect::<Vec<_>>(),
        })
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .build()
}

fn read_json(response: ureq::Response) -> Value {
    let mut bytes = Vec::new();
    let _ = response.into_reader().take(1024 * 1024).read_to_end(&mut bytes);
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

/// The hub's own error code, when it is a plain snake_case identifier.
fn hub_code(body: &Value) -> Option<String> {
    body["code"]
        .as_str()
        .filter(|code| {
            !code.is_empty() && code.len() <= 80 && code.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        })
        .map(str::to_owned)
}

/// A refused create: the hub's code passes through unchanged, and a readability
/// refusal keeps its violations so they print like any other `format_unreadable`.
fn refusal(status: u16, body: &Value) -> VioletError {
    let Some(code) = hub_code(body) else {
        return VioletError::local(
            "draft_refused",
            format!("the hub refused the draft (HTTP {status}) without a code of its own"),
        );
    };
    let mut error = VioletError::local(&code, format!("the hub refused the draft (HTTP {status})"));
    error.retryable = body["retryable"].as_bool().unwrap_or(false);
    if let Some(violations) = body.get("violations").filter(|violations| violations.is_array()) {
        error.envelope = Some(json!({
            "ok": false,
            "error": {
                "code": code,
                "message": error.message,
                "retryable": error.retryable,
                "detail": { "violations": violations },
            }
        }));
    }
    error
}

fn bad_receipt(what: &str) -> VioletError {
    VioletError::local(
        "hub_bad_response",
        format!("the hub's draft receipt has no valid {what}; no preview link is safe to use"),
    )
}

/// Create the draft, upload every file and read each back, then return the
/// receipt. `base` is the hub endpoint; `token` is sent only to it.
pub fn submit(base: &str, token: &str, prepared: &Prepared) -> Result<Receipt, VioletError> {
    let mut create_url = service_url(base).map_err(|message| VioletError::local("invalid_input", message))?;
    create_url.set_path(DRAFTS_PATH);
    create_url.set_query(None);
    create_url.set_fragment(None);
    let agent = agent();
    let body = json!({
        "project": prepared.project,
        "channel": prepared.channel,
        "text": prepared.text,
        "files": prepared.attachments.iter().map(|attachment| json!({
            "filename": attachment.file.filename,
            "content_type": attachment.content_type,
            "size_bytes": attachment.file.size_bytes,
            "sha256": attachment.file.sha256,
        })).collect::<Vec<_>>(),
    });
    let created = match agent
        .post(create_url.as_str())
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(body)
    {
        Ok(response) if response.status() == 201 => read_json(response),
        Ok(response) => {
            return Err(VioletError::local(
                "hub_bad_response",
                format!("the hub answered HTTP {} to a draft, not 201; nothing was posted", response.status()),
            ));
        }
        Err(ureq::Error::Status(401, _)) => {
            return Err(VioletError::local(
                "draft_unauthorized",
                "the hub rejected this machine's Cloud login (HTTP 401); run `cas login`, and check the account belongs to a team the hub serves",
            ));
        }
        Err(ureq::Error::Status(status, response)) => return Err(refusal(status, &read_json(response))),
        Err(ureq::Error::Transport(transport)) => {
            return Err(VioletError::local(
                "hub_unreachable",
                format!("could not reach the hub ({}); no preview link was issued and nothing was posted", transport.kind()),
            ));
        }
    };

    let text_of = |key: &str| created[key].as_str().filter(|value| !value.is_empty()).map(str::to_owned);
    let draft_id = text_of("draft_id").ok_or_else(|| bad_receipt("draft_id"))?;
    let preview_url = text_of("preview_url")
        .filter(|url| service_url(url).is_ok())
        .ok_or_else(|| bad_receipt("preview_url"))?;
    let expires_at = created["expires_at"]
        .as_str()
        .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
        .map(|at| at.with_timezone(&Utc))
        .ok_or_else(|| bad_receipt("expires_at"))?;
    let uploads = created["file_uploads"].as_array().map(Vec::as_slice).unwrap_or_default();
    if uploads.len() != prepared.attachments.len() {
        return Err(bad_receipt("file_uploads"));
    }
    let mut targets = Vec::new();
    for (upload, attachment) in uploads.iter().zip(&prepared.attachments) {
        let url = upload["upload_url"].as_str().and_then(|url| service_url(url).ok());
        match url {
            Some(url) if upload["filename"] == attachment.file.filename.as_str() => targets.push(url),
            _ => return Err(bad_receipt("file_uploads")),
        }
    }

    for (attachment, url) in prepared.attachments.iter().zip(&targets) {
        upload_and_verify(&agent, attachment, url, &draft_id)?;
    }
    Ok(Receipt {
        draft_id,
        preview_url,
        expires_at,
        channel: text_of("channel").unwrap_or_else(|| prepared.channel.clone()),
        audience: text_of("audience").unwrap_or_default(),
        files: prepared
            .attachments
            .iter()
            .map(|attachment| (attachment.file.filename.clone(), attachment.file.size_bytes, attachment.file.sha256.clone()))
            .collect(),
    })
}

/// PUT the file's bytes to its capability URL (no credentials go there), check
/// the hub's receipt, then GET the staged copy and compare it byte for byte.
fn upload_and_verify(
    agent: &ureq::Agent,
    attachment: &Attachment,
    url: &url::Url,
    draft_id: &str,
) -> Result<(), VioletError> {
    let file = &attachment.file;
    let failed = |why: String| {
        VioletError::local(
            "draft_upload_failed",
            format!("{}: {why}; draft {draft_id} cannot be approved and nothing was posted", file.filename),
        )
    };
    let bytes = file.read_checked()?;
    match agent.put(url.as_str()).set("Content-Type", attachment.content_type).send_bytes(&bytes) {
        Ok(response) => {
            let receipt = read_json(response);
            if receipt["ok"] != true
                || receipt["size_bytes"].as_u64() != Some(file.size_bytes)
                || receipt["sha256"] != file.sha256.as_str()
            {
                return Err(failed("the hub's upload receipt does not match the file sent".into()));
            }
        }
        Err(ureq::Error::Status(status, response)) => {
            let code = hub_code(&read_json(response)).unwrap_or_else(|| "no code".into());
            return Err(failed(format!("the hub refused the upload ({code}, HTTP {status})")));
        }
        Err(ureq::Error::Transport(transport)) => {
            return Err(failed(format!("network error sending the file ({})", transport.kind())));
        }
    }
    match agent.get(url.as_str()).call() {
        Ok(response) => {
            let mut staged = Vec::new();
            let read = response.into_reader().take(file.size_bytes + 1).read_to_end(&mut staged);
            if read.is_err() || staged != bytes {
                return Err(failed("the copy the hub staged is not the file sent".into()));
            }
            Ok(())
        }
        Err(ureq::Error::Status(status, _)) => Err(failed(format!("the hub could not read the file back (HTTP {status})"))),
        Err(ureq::Error::Transport(transport)) => Err(failed(format!("network error reading the file back ({})", transport.kind()))),
    }
}

pub fn run(
    args: &DraftArgs,
    context: &RunContext<'_>,
    out: &mut dyn std::io::Write,
) -> Result<(), VioletError> {
    let prepared = prepare(args)?;
    let token = cloud_token(context.cas_root)?;
    let receipt = submit(&args.url, &token, &prepared)?;
    if context.json {
        print_json(out, &receipt.to_json());
        return Ok(());
    }
    let _ = writeln!(out, "PASS — draft ready for approval; nothing is posted until the operator approves");
    let _ = writeln!(out, "channel: {} ({})", receipt.channel, if receipt.audience.is_empty() { "audience unknown" } else { receipt.audience.as_str() });
    for (filename, size_bytes, _) in &receipt.files {
        let _ = writeln!(out, "file: {filename} ({size_bytes} bytes, read back from the hub and matched)");
    }
    let _ = writeln!(out, "preview: {}", receipt.preview_url);
    let _ = writeln!(out, "expires: {}", receipt.expires_et());
    let _ = writeln!(out, "-> Give the operator the preview link to press Approve & post; a change needs a new draft.");
    Ok(())
}
