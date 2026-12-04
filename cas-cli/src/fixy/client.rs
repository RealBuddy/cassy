//! Fixy integration API client. Reads retry on 429, 5xx and transport
//! failures with bounded backoff; writes retry only on 429, which Fixy
//! rejects before running them. A write with an unknown outcome is
//! `Uncertain` and is never resent: the caller reconciles first. Upload
//! bytes go to the signed storage URL Fixy hands out, never with the key.
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub const DEFAULT_BASE_URL: &str = "https://fixyrs-backend.vercel.app/api/v1/integration";
const ATTEMPTS: u32 = 4;
const MAX_BACKOFF: Duration = Duration::from_secs(30);
/// Fixy throttles at 200 requests a minute; stay under it.
const WINDOW: Duration = Duration::from_secs(60);
const WINDOW_REQUESTS: usize = 190;
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, thiserror::Error)]
pub enum FixyError {
    #[error("Fixy refused the API key (401)")]
    Unauthorized,
    #[error("Fixy denied access to this workspace (403)")]
    Forbidden,
    #[error("Fixy has no such item (404)")]
    NotFound,
    #[error("the Fixy item changed since it was read (409); read it again before writing")]
    Conflict,
    #[error("Fixy is still throttling after retries (429)")]
    RateLimited,
    #[error("the upload URL was refused (HTTP {0}); it expires after an hour, so ask for a new one")]
    UploadRejected(u16),
    #[error("Fixy returned HTTP {status}: {body}")]
    Status { status: u16, body: String },
    #[error("Fixy {method} {path} outcome is unknown ({reason}); not resent, reconcile before writing again")]
    Uncertain { method: String, path: String, reason: String },
    #[error("cannot reach Fixy: {0}")]
    Transport(String),
    #[error("unexpected Fixy response: {0}")]
    Decode(String),
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Me {
    pub uid: String,
    pub display_name: String,
    pub key_name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Workspace {
    pub uid: String,
    pub name: String,
    pub projects: Vec<Project>,
    /// The active custom statuses; none means Fixy's built-in ones apply.
    pub workspace_statuses: Vec<WorkspaceStatus>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WorkspaceStatus {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Project {
    pub uid: String,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub assignee: Option<String>,
    pub due_date: Option<String>,
    /// Sent back as `expectedVersion` on updates.
    pub version: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    data: Vec<Item>,
    next_offset: Option<u64>,
}

pub struct FixyClient {
    base: url::Url,
    key: String,
    agent: ureq::Agent,
    sent: Mutex<VecDeque<Instant>>,
}

impl FixyClient {
    /// The key travels with every request, so plain HTTP is refused except
    /// on this machine.
    pub fn check_base_url(base: &str) -> anyhow::Result<url::Url> {
        let url = url::Url::parse(base.trim().trim_end_matches('/'))?;
        anyhow::ensure!(secure(&url), "Fixy base URL must use https (http only on localhost): {base}");
        Ok(url)
    }

    pub fn new(base: &str, key: &str) -> anyhow::Result<Self> {
        Ok(Self {
            base: Self::check_base_url(base)?,
            key: key.trim().to_owned(),
            agent: ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build(),
            sent: Mutex::default(),
        })
    }

    pub fn me(&self) -> Result<Me, FixyError> {
        decode(self.send("GET", &["me"], &[], None)?)
    }

    pub fn workspaces(&self) -> Result<Vec<Workspace>, FixyError> {
        decode(self.send("GET", &["workspaces"], &[], None)?)
    }

    /// Every item matching `query`, following `nextOffset` until it is null.
    pub fn items(&self, workspace: &str, query: &[(&str, String)]) -> Result<Vec<Item>, FixyError> {
        let mut items = Vec::new();
        let mut offset = 0;
        loop {
            let mut params = query.to_vec();
            params.extend([("limit", "100".to_owned()), ("offset", offset.to_string())]);
            let page: Page = decode(self.send("GET", &["workspaces", workspace, "items"], &params, None)?)?;
            items.extend(page.data);
            match page.next_offset {
                None => return Ok(items),
                Some(next) if next > offset => offset = next,
                Some(next) => return Err(FixyError::Decode(format!("nextOffset {next} does not advance past {offset}"))),
            }
        }
    }

    pub fn item(&self, workspace: &str, item: &str) -> Result<Item, FixyError> {
        let value: Value = decode(self.send("GET", &["workspaces", workspace, "items", item], &[], None)?)?;
        // The guide does not say whether the full ticket is wrapped in `data`.
        let value = match value.get("data") {
            Some(data) if value.get("id").is_none() => data.clone(),
            _ => value,
        };
        serde_json::from_value(value).map_err(|error| FixyError::Decode(error.to_string()))
    }

    /// Every record of a child collection (`notes`, `attachments`, ...) of an
    /// item, as a bare array or a page whose `nextOffset` is followed.
    pub fn list(&self, segments: &[&str]) -> Result<Vec<Value>, FixyError> {
        let mut rows = Vec::new();
        let mut offset = 0;
        loop {
            let params = if offset == 0 { vec![] } else { vec![("offset", offset.to_string())] };
            let (page, next) = match decode::<Value>(self.send("GET", segments, &params, None)?)? {
                Value::Array(page) => (page, None),
                Value::Object(mut page) => match page.remove("data") {
                    Some(Value::Array(data)) => (data, page.get("nextOffset").and_then(Value::as_u64)),
                    _ => return Err(FixyError::Decode("list response has no data array".to_owned())),
                },
                _ => return Err(FixyError::Decode("list response is neither an array nor a page".to_owned())),
            };
            rows.extend(page);
            match next {
                None => return Ok(rows),
                Some(next) if next > offset => offset = next,
                Some(next) => return Err(FixyError::Decode(format!("nextOffset {next} does not advance past {offset}"))),
            }
        }
    }

    /// PUT `bytes` to the signed storage URL Fixy issued for an upload. The
    /// Fixy key is not sent there. A refused URL is `UploadRejected`: it has
    /// expired or was already used, and the caller asks for a new one.
    pub fn put_upload(&self, url: &str, mime: &str, bytes: &[u8]) -> Result<(), FixyError> {
        let url = url::Url::parse(url).map_err(|error| FixyError::Decode(format!("upload URL: {error}")))?;
        if !secure(&url) {
            return Err(FixyError::Decode("upload URL must use https".to_owned()));
        }
        match self.agent.request_url("PUT", &url).set("Content-Type", mime).timeout(UPLOAD_TIMEOUT).send_bytes(bytes) {
            Ok(_) => Ok(()),
            Err(ureq::Error::Status(status @ (400 | 401 | 403 | 404), _)) => Err(FixyError::UploadRejected(status)),
            Err(ureq::Error::Status(status, response)) => {
                Err(FixyError::Status { status, body: response.into_string().unwrap_or_default().chars().take(300).collect() })
            }
            Err(ureq::Error::Transport(error)) => Err(FixyError::Transport(error.to_string())),
        }
    }

    /// One write (`POST`, `PATCH`, `PUT`, `DELETE`) to `segments` under the
    /// base URL. Send `expectedVersion` in `body` on updates; a stale one is
    /// `Conflict`. Returns the response JSON, `Null` when there is none.
    pub fn write(&self, method: &str, segments: &[&str], body: &Value) -> Result<Value, FixyError> {
        let text = self.send(method, segments, &[], Some(body))?.into_string().map_err(|error| FixyError::Decode(error.to_string()))?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|error| FixyError::Decode(error.to_string()))
    }

    fn send(&self, method: &str, segments: &[&str], query: &[(&str, String)], body: Option<&Value>) -> Result<ureq::Response, FixyError> {
        let mut url = self.base.clone();
        url.path_segments_mut().expect("checked base URL").pop_if_empty().extend(segments);
        let read = method == "GET";
        let mut attempt = 0;
        loop {
            attempt += 1;
            let last = attempt == ATTEMPTS;
            self.throttle();
            let mut request = self.agent.request_url(method, &url).set("Authorization", &format!("Bearer {}", self.key));
            for (name, value) in query {
                request = request.query(name, value);
            }
            let result = match body {
                Some(body) => request.send_json(body),
                None => request.call(),
            };
            let wait = match result {
                Ok(response) => return Ok(response),
                Err(ureq::Error::Status(status, response)) if !last && (status == 429 || (read && status >= 500)) => {
                    crate::cloud::rate_limit::retry_after(&response).map_or(Duration::from_secs(1 << attempt), |wait| wait.min(MAX_BACKOFF))
                }
                Err(ureq::Error::Transport(_)) if read && !last => Duration::from_secs(1 << attempt),
                Err(ureq::Error::Status(status, response)) => {
                    return Err(match status {
                        401 => FixyError::Unauthorized,
                        403 => FixyError::Forbidden,
                        404 => FixyError::NotFound,
                        409 => FixyError::Conflict,
                        429 => FixyError::RateLimited,
                        500.. if !read => uncertain(method, url.path(), format!("HTTP {status}")),
                        _ => FixyError::Status { status, body: response.into_string().unwrap_or_default().chars().take(300).collect() },
                    });
                }
                Err(ureq::Error::Transport(error)) if read => return Err(FixyError::Transport(error.to_string())),
                Err(ureq::Error::Transport(error)) => return Err(uncertain(method, url.path(), error.to_string())),
            };
            std::thread::sleep(wait);
        }
    }

    /// Hold each request until fewer than `WINDOW_REQUESTS` went out in the
    /// last `WINDOW`.
    fn throttle(&self) {
        let mut sent = self.sent.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let now = Instant::now();
        while sent.front().is_some_and(|at| now.duration_since(*at) >= WINDOW) {
            sent.pop_front();
        }
        if sent.len() >= WINDOW_REQUESTS {
            std::thread::sleep(WINDOW.saturating_sub(now.duration_since(sent[0])));
            sent.pop_front();
        }
        sent.push_back(Instant::now());
    }
}

/// https, or http on this machine.
fn secure(url: &url::Url) -> bool {
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    !url.cannot_be_a_base() && (url.scheme() == "https" || (url.scheme() == "http" && local))
}

fn uncertain(method: &str, path: &str, reason: String) -> FixyError {
    FixyError::Uncertain { method: method.to_owned(), path: path.to_owned(), reason }
}

fn decode<T: DeserializeOwned>(response: ureq::Response) -> Result<T, FixyError> {
    response.into_json().map_err(|error| FixyError::Decode(error.to_string()))
}
