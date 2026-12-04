//! `cas violet draft` against a loopback fake of the hub's Dispatch routes.
//!
//! The fake speaks the hub's wire contract (create answers 201 with upload
//! URLs, PUT stores raw bytes and echoes size and hash, GET returns the staged
//! copy) and records every request, so each test proves what reached the hub
//! and what never left the machine. Assertions are on codes, fields and bytes.

use super::{ScriptedHub, run_cli_at, sha, write_file};
use crate::cli::violet_cmd::hub::VioletError;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const TOKEN: &str = "cloud-bearer-fixture";
const PDF: &[u8] = b"%PDF-1.4 weekly report bytes";
const TEXT: &str = "Weekly report attached. Everything shipped on time.";

/// What the fake hub does instead of the happy path.
#[derive(Clone, Default)]
struct Behavior {
    /// Replaces the create answer.
    create: Option<(u16, Value)>,
    /// Replaces every PUT answer.
    put: Option<(u16, Value)>,
    /// Bytes the hub serves back as the staged copy, whatever was sent.
    staged: Option<Vec<u8>>,
}

struct Seen {
    method: String,
    path: String,
    authorization: Option<String>,
    body: Vec<u8>,
}

struct FakeHub {
    url: String,
    seen: Arc<Mutex<Vec<Seen>>>,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

fn created(base: &str, body: &[u8]) -> Value {
    let request: Value = serde_json::from_slice(body).unwrap();
    let uploads: Vec<Value> = request["files"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let mut upload = file.clone();
            upload["upload_url"] = json!(format!("{base}/api/notify/drafts/d1/files/{index}?k=cap"));
            upload
        })
        .collect();
    json!({
        "draft_id": "d1", "preview_text": request["text"],
        "preview_url": format!("{base}/notify/d/d1?k=cap"),
        "channel": "C0EXTERNAL", "audience": "external",
        "expires_at": "2026-12-04T20:30:00.000Z", "file_uploads": uploads,
    })
}

impl FakeHub {
    fn start(behavior: Behavior) -> Self {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.server_addr());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let (log, halt, base) = (seen.clone(), stop.clone(), url.clone());
        let thread = std::thread::spawn(move || {
            let mut staged: HashMap<String, Vec<u8>> = HashMap::new();
            while !halt.load(Ordering::SeqCst) {
                let Ok(Some(mut request)) = server.recv_timeout(Duration::from_millis(20)) else {
                    continue;
                };
                let method = request.method().as_str().to_string();
                let path = request.url().split('?').next().unwrap().to_string();
                let authorization = request
                    .headers()
                    .iter()
                    .find(|header| header.field.equiv("Authorization"))
                    .map(|header| header.value.as_str().to_string());
                let mut body = Vec::new();
                request.as_reader().read_to_end(&mut body).unwrap();
                let json_reply = |status: u16, value: &Value| (status, value.to_string().into_bytes());
                let (status, payload) = match method.as_str() {
                    "POST" if path == "/api/notify/drafts" => match &behavior.create {
                        Some((status, value)) => json_reply(*status, value),
                        None => json_reply(201, &created(&base, &body)),
                    },
                    "PUT" => {
                        staged.insert(path.clone(), body.clone());
                        match &behavior.put {
                            Some((status, value)) => json_reply(*status, value),
                            None => json_reply(200, &json!({
                                "ok": true, "size_bytes": body.len(), "sha256": sha(&body),
                            })),
                        }
                    }
                    "GET" => match behavior.staged.clone().or_else(|| staged.get(&path).cloned()) {
                        Some(bytes) => (200, bytes),
                        None => json_reply(404, &json!({"ok": false, "code": "not_found"})),
                    },
                    _ => json_reply(404, &json!({"ok": false, "code": "not_found"})),
                };
                log.lock().unwrap().push(Seen { method, path, authorization, body });
                request
                    .respond(tiny_http::Response::from_data(payload).with_status_code(status))
                    .unwrap();
            }
        });
        Self { url, seen, stop, thread: Some(thread) }
    }

    fn requests(&self) -> Vec<(String, String)> {
        self.seen.lock().unwrap().iter().map(|seen| (seen.method.clone(), seen.path.clone())).collect()
    }
}

impl Drop for FakeHub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A machine logged in to Cassy Cloud with [`TOKEN`], and its project root.
fn logged_in() -> (crate::test_support::TestEnvGuard, TempDir, PathBuf) {
    let env = crate::test_support::TestEnvGuard::temp_home();
    let temp = TempDir::new().unwrap();
    let root = crate::store::init_cas_dir(temp.path()).unwrap();
    crate::cloud::CloudConfig { token: Some(TOKEN.into()), ..Default::default() }
        .save_to_cas_dir(&root)
        .unwrap();
    (env, temp, root)
}

fn run_draft(
    hub: &FakeHub,
    root: &Path,
    text: &str,
    files: &[&Path],
    json: bool,
) -> (String, Result<(), VioletError>) {
    let mut argv = vec![
        "draft", "--project", "abundant-mines", "--channel", "abundant-mines-external",
        "--url", hub.url.as_str(), "--text", text,
    ];
    for &file in files {
        argv.push("--file");
        argv.push(file.to_str().unwrap());
    }
    run_cli_at(&argv, &ScriptedHub::default(), json, &|_| None, None, Some(root))
}

#[test]
fn a_draft_with_a_file_is_created_uploaded_read_back_and_returns_the_preview_link() {
    let (_env, _temp, root) = logged_in();
    let hub = FakeHub::start(Behavior::default());
    let dir = TempDir::new().unwrap();
    let pdf = write_file(&dir, "weekly.pdf", PDF);

    let (output, result) = run_draft(&hub, &root, TEXT, &[&pdf], false);
    result.unwrap();

    assert_eq!(
        hub.requests(),
        [("POST", "/api/notify/drafts"), ("PUT", "/api/notify/drafts/d1/files/0"), ("GET", "/api/notify/drafts/d1/files/0")]
            .map(|(method, path)| (method.to_string(), path.to_string())),
    );
    let seen = hub.seen.lock().unwrap();
    assert_eq!(seen[0].authorization.as_deref(), Some(format!("Bearer {TOKEN}").as_str()));
    let create: Value = serde_json::from_slice(&seen[0].body).unwrap();
    assert_eq!(create, json!({
        "project": "abundant-mines", "channel": "abundant-mines-external", "text": TEXT,
        "files": [{"filename": "weekly.pdf", "content_type": "application/pdf",
                   "size_bytes": PDF.len(), "sha256": sha(PDF)}],
    }));
    assert_eq!(seen[1].body, PDF, "the file's own bytes are what is uploaded");
    assert_eq!(seen[1].authorization, None, "the bearer goes to the create route only");
    drop(seen);

    assert!(output.contains(&format!("{}/notify/d/d1?k=cap", hub.url)), "{output}");
    assert!(output.contains("3:30 PM ET"), "{output}");
    assert!(!output.contains(TOKEN), "the token is never printed");
    assert!(!output.contains("files/0"), "upload URLs carry the capability and are never printed");

    let (output, result) = run_draft(&hub, &root, TEXT, &[&pdf], true);
    result.unwrap();
    let receipt: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(receipt["ok"], true);
    assert_eq!(receipt["draft_id"], "d1");
    assert_eq!(receipt["expires_at_et"], "3:30 PM ET");
    assert_eq!(receipt["files"][0]["sha256"], sha(PDF));
    assert_eq!(receipt["files"][0]["verified"], true);
    assert!(!output.contains(TOKEN) && !output.contains("files/0"));
}

#[test]
fn a_draft_the_hub_would_refuse_never_leaves_the_machine() {
    let (_env, _temp, root) = logged_in();
    let hub = FakeHub::start(Behavior::default());
    let dir = TempDir::new().unwrap();
    let small = write_file(&dir, "weekly.pdf", PDF);
    let big = write_file(&dir, "big.bin", &vec![7u8; 4 * 1024 * 1024 + 1]);
    let many: Vec<PathBuf> = (0..11).map(|n| write_file(&dir, &format!("n{n}.pdf"), PDF)).collect();
    let many: Vec<&Path> = many.iter().map(PathBuf::as_path).collect();

    let long = "x".repeat(901);
    let cases: Vec<(&str, Vec<&Path>, &str)> = vec![
        (long.as_str(), vec![], "draft_text_too_long"),
        ("Details at https://example.com/report", vec![], "draft_text_has_link"),
        ("See www.example.com for details", vec![], "draft_text_has_link"),
        ("Write to team@example.com", vec![], "draft_text_has_link"),
        ("Thanks @daniel for the review", vec![], "draft_text_has_mention"),
        ("Heads up <!here> the release is out", vec![], "draft_text_has_mention"),
        ("Thanks <@U123> for the review", vec![], "draft_text_has_mention"),
        (TEXT, many, "invalid_input"),
        (TEXT, vec![big.as_path()], "draft_files_too_large"),
        ("The numbers are in weekly.pdf", vec![], "format_unreadable"),
        (TEXT, vec![small.as_path()], "ok"),
    ];
    for (text, files, code) in cases {
        let (_, result) = run_draft(&hub, &root, text, &files, false);
        if code == "ok" {
            result.unwrap();
        } else {
            assert_eq!(result.unwrap_err().code, code, "{text:?}");
            assert!(hub.requests().is_empty(), "a refused draft reached the hub: {text:?}");
        }
    }
    // Only the final, valid draft reached the hub: one create, one upload, one read back.
    assert_eq!(hub.requests().len(), 3);
}

#[test]
fn a_failed_upload_or_a_wrong_staged_copy_is_reported_without_a_preview_link() {
    let (_env, _temp, root) = logged_in();
    let dir = TempDir::new().unwrap();
    let pdf = write_file(&dir, "weekly.pdf", PDF);
    let refused = Behavior {
        put: Some((422, json!({"ok": false, "code": "file_integrity_mismatch"}))),
        ..Behavior::default()
    };
    let corrupted = Behavior { staged: Some(b"not the file".to_vec()), ..Behavior::default() };
    for behavior in [refused, corrupted] {
        let hub = FakeHub::start(behavior);
        let (output, result) = run_draft(&hub, &root, TEXT, &[&pdf], true);
        let error = result.unwrap_err();
        assert_eq!(error.code, "draft_upload_failed");
        assert!(error.message.contains("weekly.pdf"), "{}", error.message);
        for printed in [output.as_str(), error.message.as_str()] {
            assert!(!printed.contains("notify/d/") && !printed.contains("k=cap"), "{printed}");
            assert!(!printed.contains(TOKEN));
        }
    }
}

#[test]
fn hub_refusals_and_a_missing_login_keep_their_codes() {
    let (_env, _temp, root) = logged_in();
    for (status, body, code) in [
        (401, json!({"ok": false, "code": "unauthorized"}), "draft_unauthorized"),
        (403, json!({"ok": false, "code": "channel_not_allowed"}), "channel_not_allowed"),
        (500, json!({"unexpected": true}), "draft_refused"),
        (201, json!({"draft_id": "d1"}), "hub_bad_response"),
    ] {
        let hub = FakeHub::start(Behavior { create: Some((status, body)), ..Behavior::default() });
        let (_, result) = run_draft(&hub, &root, TEXT, &[], false);
        assert_eq!(result.unwrap_err().code, code, "HTTP {status}");
    }

    let temp = TempDir::new().unwrap();
    let anonymous = crate::store::init_cas_dir(temp.path()).unwrap();
    let hub = FakeHub::start(Behavior::default());
    let (_, result) = run_draft(&hub, &anonymous, TEXT, &[], false);
    assert_eq!(result.unwrap_err().code, "not_logged_in");
    assert!(hub.requests().is_empty(), "no login, no request");
}
