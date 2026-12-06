//! Visual replies (cas-3aff): a supervisor's HTML page, served by the hub in
//! a locked-down sandbox so Commander can show it inline.
//!
//! The page is untrusted agent output. Threat model:
//! `docs/design/hub-web/visual-replies-threat-model.md`. The controls that
//! live here:
//!
//! - A page is reached only through a short-lived ticket that a
//!   DPoP-authenticated `SessionRead` request minted for one session, one page
//!   artifact and one exact Commander origin. An iframe or a new tab can't
//!   carry DPoP headers, so the ticket in the path is the capability.
//! - Every response carries [`page_csp`]: CSP `sandbox` without
//!   `allow-scripts` or `allow-same-origin` (no script, opaque origin, no
//!   popups or top navigation), no network beyond the hub's own assets and
//!   `data:`, and `frame-ancestors` naming only the minting origin.
//! - Bytes come through the shared session artifact path (`artifact_proxy`):
//!   only committed refs attached to that session's thread, within the size
//!   cap, with Range, never forwarding a bearer. The page must be `text/html`;
//!   siblings only the passive types in [`SUB_ASSET_MIME_ALLOWLIST`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes};
use axum::http::HeaderValue;
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use futures_util::{StreamExt, stream};

use super::AuthContext;

/// How long a minted page ticket opens the page and its assets.
pub(crate) const PAGE_TICKET_TTL: Duration = Duration::from_secs(10 * 60);

/// The page policy, shared byte for byte with the browser journey's machine
/// double so the two can't drift apart.
const PAGE_CSP_TEMPLATE: &str = include_str!("visual_page_csp.txt");

/// The CSP for a page or sub-asset framed by `frame_ancestor` (an exact,
/// already-validated origin such as `https://hub.example`).
pub(crate) fn page_csp(frame_ancestor: &str) -> String {
    PAGE_CSP_TEMPLATE
        .trim()
        .replace("{frame_ancestor}", frame_ancestor)
}

/// Response marker for `security_headers`: serve this sandbox policy in
/// place of Commander's application CSP and frame denial. Only the visual
/// page route sets it; an answer without it keeps Commander's strict policy.
#[derive(Clone)]
pub(crate) struct PageContentSecurityPolicy(pub axum::http::HeaderValue);

/// The page itself: HTML only. Passed to the shared artifact byte path
/// (`artifact_proxy`), which keeps the thread, size, Range and no-bearer rules.
pub(crate) const PAGE_MIME_ALLOWLIST: &[&str] = &["text/html"];

/// Sibling artifacts a page may load: passive media, fonts and stylesheets.
/// A second HTML document, script, JSON or anything unknown is refused.
pub(crate) const SUB_ASSET_MIME_ALLOWLIST: &[&str] =
    &["image/*", "video/*", "audio/*", "font/*", "text/css"];

const SCHEME_SNIFF_BYTES: usize = 16 * 1024;

/// The scheme Commander showed the page under, from the frame URL's `theme`.
pub(crate) fn page_scheme(theme: &str) -> Option<&'static str> {
    match theme {
        "light" => Some("light"),
        "dark" => Some("dark"),
        _ => None,
    }
}

/// The shared tokens' print block: a page forced through `data-scheme` prints
/// the light set, as it does without the attribute. Empty if the tokens have none.
fn print_light() -> &'static str {
    let tokens = include_str!("../../../hub-web/public/cassy-tokens.css");
    let Some(start) = tokens.find("@media print {") else {
        return "";
    };
    let mut depth = 0usize;
    for (at, ch) in tokens[start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return &tokens[start..=start + at];
                }
            }
            _ => {}
        }
    }
    ""
}

/// `head`, the start of a page, with `scheme` made its colour scheme (cas-56ad).
///
/// Safari gives a framed page the device's scheme, not the embedder's, and a
/// page without script can't be told. A page that declares both schemes
/// therefore gets, after its doctype so the document keeps its rendering mode,
/// an `<html>` start tag carrying `data-scheme`, which the shared tokens key
/// on (the parser merges the page's own `<html>` attributes into it), a
/// `color-scheme` rule for `light-dark()` and the tokens' print block. The
/// rule is on screen only: paper stays dark ink on white under either scheme.
/// A page that declares one scheme or none is left alone: forcing dark on a
/// page that styles only its background would hand it light text on that
/// background. `None` means untouched.
pub(crate) fn with_scheme(head: &[u8], scheme: &str) -> Option<Vec<u8>> {
    let lower = head.to_ascii_lowercase();
    let has = |needle: &[u8]| lower.windows(needle.len()).any(|window| window == needle);
    if !has(b"color-scheme") || !(has(b"light dark") || has(b"dark light")) {
        return None;
    }
    let mut at = if lower.starts_with(b"\xEF\xBB\xBF") {
        3
    } else {
        0
    };
    loop {
        while lower.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        if !lower[at..].starts_with(b"<!--") {
            break;
        }
        at += lower[at..].windows(3).position(|window| window == b"-->")? + 3;
    }
    if lower[at..].starts_with(b"<!doctype") {
        at += lower[at..].iter().position(|&byte| byte == b'>')? + 1;
    }
    let rule = format!(
        "<html data-scheme=\"{scheme}\"><style>@media screen{{html:root{{color-scheme:{scheme}!important}}}}{}</style>",
        print_light()
    );
    let mut out = Vec::with_capacity(head.len() + rule.len());
    out.extend_from_slice(&head[..at]);
    out.extend_from_slice(rule.as_bytes());
    out.extend_from_slice(&head[at..]);
    Some(out)
}

/// `response`, a page's full body, with [`with_scheme`] applied to its start.
/// Only the first [`SCHEME_SNIFF_BYTES`] are held; the rest streams through.
pub(crate) async fn declare_scheme(response: Response, scheme: &str) -> Response {
    let (mut parts, body) = response.into_parts();
    let mut rest = body.into_data_stream();
    let mut head = Vec::new();
    let mut failed = None;
    while head.len() < SCHEME_SNIFF_BYTES {
        match rest.next().await {
            Some(Ok(chunk)) => head.extend_from_slice(&chunk),
            Some(Err(error)) => {
                failed = Some(error);
                break;
            }
            None => break,
        }
    }
    let rewritten = if failed.is_some() {
        None
    } else {
        with_scheme(&head, scheme)
    };
    if let Some(rewritten) = &rewritten {
        let length = parts
            .headers
            .get("content-length")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<usize>().ok());
        if let Some(length) = length {
            let grown = length + rewritten.len() - head.len();
            parts
                .headers
                .insert("content-length", HeaderValue::from(grown));
        }
        // Offsets into this rewritten body mean nothing to the stored page.
        parts.headers.remove("accept-ranges");
    }
    let first = Bytes::from(rewritten.unwrap_or(head));
    let tail = if failed.is_some() {
        stream::empty().boxed()
    } else {
        rest.boxed()
    };
    let items = stream::iter(std::iter::once(Ok(first)).chain(failed.map(Err))).chain(tail);
    Response::from_parts(parts, Body::from_stream(items))
}

/// What a ticket opens, and on whose authority: the minting device's
/// context, rechecked live on every fetch, so revoking it closes the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PageTicket {
    pub session: String,
    pub page: String,
    pub context: AuthContext,
    pub expires: Instant,
}

/// Minted tickets, in memory only: a hub restart drops them all.
#[derive(Clone, Default)]
pub(crate) struct PageTickets {
    tickets: Arc<Mutex<HashMap<String, PageTicket>>>,
}

impl PageTickets {
    /// Mint a ticket and return it with its expiry.
    pub fn issue(
        &self,
        session: &str,
        page: &str,
        context: &AuthContext,
        now: Instant,
    ) -> (String, Instant) {
        let ticket = URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());
        let expires = now + PAGE_TICKET_TTL;
        let mut tickets = self
            .tickets
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        tickets.retain(|_, held| held.expires > now);
        tickets.insert(
            ticket.clone(),
            PageTicket {
                session: session.to_owned(),
                page: page.to_owned(),
                context: context.clone(),
                expires,
            },
        );
        (ticket, expires)
    }

    /// The live ticket, or `None` when it is unknown or expired.
    pub fn resolve(&self, ticket: &str, now: Instant) -> Option<PageTicket> {
        let mut tickets = self
            .tickets
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        tickets.retain(|_, held| held.expires > now);
        tickets.get(ticket).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_opens_only_until_it_expires() {
        let tickets = PageTickets::default();
        let now = Instant::now();
        let context = AuthContext {
            device_id: "device".into(),
            credential_id: "credential".into(),
            device_label: "Phone".into(),
            operator_label: "Daniel".into(),
            controller_origin: "https://controller.example".into(),
            scopes: Default::default(),
            request_id: "request".into(), preview: false,
        };
        let (ticket, expires) = tickets.issue("factory-a", "art-page", &context, now);
        assert_eq!(expires, now + PAGE_TICKET_TTL);
        assert_eq!(tickets.resolve(&ticket, now).unwrap().context, context);
        assert_eq!(tickets.resolve(&ticket, expires), None);
        assert_eq!(tickets.resolve("not-a-ticket", now), None);
    }

    #[test]
    fn only_a_page_that_supports_both_schemes_takes_the_one_on_screen() {
        let before = b"\xEF\xBB\xBF <!-- note -->\n<!DOCTYPE html>";
        let after = b"\n<meta name=\"color-scheme\" content=\"light dark\"><p>report</p>";
        let page = [&before[..], &after[..]].concat();
        let out = with_scheme(&page, "dark").expect("a page that declares both");
        assert!(out.starts_with(before), "the doctype stays first");
        assert!(out.ends_with(after));
        let rule = String::from_utf8(out[before.len()..out.len() - after.len()].to_vec()).unwrap();
        assert!(rule.starts_with("<html data-scheme=\"dark\">"), "{rule}");
        assert!(
            rule.contains("@media screen{html:root{color-scheme:dark!important}}"),
            "{rule}"
        );
        assert!(
            rule.contains("@media print {") && rule.contains("html:root[data-scheme]"),
            "{rule}"
        );
        let bare = with_scheme(b"<html style=\"color-scheme: dark light\">", "light").unwrap();
        assert!(
            bare.starts_with(b"<html data-scheme=\"light\"><style>")
                && bare.ends_with(b"<html style=\"color-scheme: dark light\">")
        );
        let tokens = include_str!("../../../hub-web/public/cassy-tokens.css");
        for scheme in ["light", "dark"] {
            assert!(tokens.contains(&format!("html[data-scheme=\"{scheme}\"] {{")));
        }
        assert_eq!(
            with_scheme(
                b"<!doctype html><meta name=color-scheme content=dark>",
                "light"
            ),
            None
        );
        assert_eq!(
            with_scheme(b"<!doctype html><body style=\"background:#fff\">", "dark"),
            None
        );
    }

    fn page_response(chunks: Vec<Result<&'static str, &'static str>>, length: usize) -> Response {
        let body = Body::from_stream(stream::iter(
            chunks
                .into_iter()
                .map(|chunk| chunk.map(Bytes::from).map_err(std::io::Error::other)),
        ));
        let mut response = Response::new(body);
        response
            .headers_mut()
            .insert("content-length", HeaderValue::from(length));
        response
            .headers_mut()
            .insert("accept-ranges", HeaderValue::from_static("bytes"));
        response
    }

    #[tokio::test]
    async fn a_served_page_keeps_its_length_and_its_failures() {
        let head = "<!doctype html><meta name=color-scheme content='light dark'>";
        let tail = "<h1>report</h1>";
        let response = page_response(vec![Ok(head), Ok(tail)], head.len() + tail.len());
        let response = declare_scheme(response, "dark").await;
        let length: usize = response.headers()["content-length"]
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!(!response.headers().contains_key("accept-ranges"));
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(bytes.len(), length);
        assert!(bytes.len() > head.len() + tail.len());
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(text.ends_with(tail), "{text}");

        let plain = page_response(vec![Ok("<h1>plain</h1>")], 14);
        let plain = declare_scheme(plain, "dark").await;
        assert_eq!(plain.headers()["content-length"], "14");
        assert!(plain.headers().contains_key("accept-ranges"));
        assert_eq!(
            &axum::body::to_bytes(plain.into_body(), usize::MAX)
                .await
                .unwrap()[..],
            b"<h1>plain</h1>"
        );

        let broken = page_response(vec![Ok(head), Err("upstream ended")], 99);
        let broken = declare_scheme(broken, "dark").await;
        assert!(
            axum::body::to_bytes(broken.into_body(), usize::MAX)
                .await
                .is_err()
        );
    }
}
