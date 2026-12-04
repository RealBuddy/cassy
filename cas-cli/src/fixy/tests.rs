//! Behaviour against a local fake Fixy server; no live calls.
use std::collections::HashMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use cas_store::TaskStore;
use serde_json::{Value, json};

use super::*;

struct Request {
    method: String,
    path: String,
    query: HashMap<String, String>,
    authorized: bool,
}

/// A fake Fixy API on 127.0.0.1. `respond` answers each request; every
/// request is logged as `METHOD path`.
struct Fake {
    url: String,
    log: Arc<Mutex<Vec<String>>>,
    server: Arc<tiny_http::Server>,
}

impl Fake {
    fn start(respond: impl Fn(&Request) -> (u16, Value) + Send + 'static) -> Self {
        let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let url = format!("http://{}/api/v1/integration", server.server_addr());
        let log = Arc::new(Mutex::new(Vec::new()));
        let (incoming, seen) = (server.clone(), log.clone());
        std::thread::spawn(move || {
            for mut raw in incoming.incoming_requests() {
                let mut body = String::new();
                raw.as_reader().read_to_string(&mut body).unwrap();
                let parsed = url::Url::parse(&format!("http://fake{}", raw.url())).unwrap();
                let request = Request {
                    method: raw.method().to_string(),
                    path: parsed.path().trim_start_matches("/api/v1/integration").to_owned(),
                    query: parsed.query_pairs().into_owned().collect(),
                    authorized: raw.headers().iter().any(|h| h.field.equiv("Authorization") && h.value.as_str() == "Bearer good-key"),
                };
                seen.lock().unwrap().push(format!("{} {}", request.method, request.path));
                let (status, value) = if request.authorized { respond(&request) } else { (401, json!({"error": "invalid key"})) };
                let response = tiny_http::Response::from_string(if value.is_null() { String::new() } else { value.to_string() })
                    .with_status_code(status)
                    .with_header("Retry-After: 0".parse::<tiny_http::Header>().unwrap());
                let _ = raw.respond(response);
            }
        });
        Self { url, log, server }
    }

    fn requests(&self, line: &str) -> usize {
        self.log.lock().unwrap().iter().filter(|seen| *seen == line).count()
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.server.unblock();
    }
}

/// `<root>/<name>/.cas` with secrets kept in `<root>/creds/<project>`.
fn project(root: &Path, name: &str, fake: &Fake) -> PathBuf {
    let cas_dir = root.join(name).join(".cas");
    std::fs::create_dir_all(&cas_dir).unwrap();
    std::fs::write(
        cas_dir.join("config.toml"),
        format!("[secrets]\ndestination = \"{}/creds/<project>\"\n\n[fixy]\nbase_url = \"{}\"\n", root.display(), fake.url),
    )
    .unwrap();
    cas_dir
}

fn me() -> Value {
    json!({"uid": "u1", "displayName": "Daniel", "keyName": "daniel-cassy"})
}

#[test]
fn connect_saves_only_a_key_fixy_accepts_and_every_project_reuses_it() {
    let fake = Fake::start(|_| (200, me()));
    let root = tempfile::tempdir().unwrap();
    let alpha = project(root.path(), "alpha", &fake);
    let config = Config::load(&alpha).unwrap();
    let saved = root.path().join("creds/alpha").join(KEY_NAME);

    let refused = connect(&alpha, &config, || Ok("bad-key".into())).unwrap_err();
    assert!(matches!(refused.downcast_ref::<FixyError>(), Some(FixyError::Unauthorized)), "{refused:#}");
    assert!(!saved.exists());

    let connection = connect(&alpha, &config, || Ok("good-key\n".into())).unwrap();
    assert!(connection.saved);
    assert_eq!(connection.key_path, saved);
    assert_eq!(connection.me.display_name, "Daniel");
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "good-key");
    use std::os::unix::fs::PermissionsExt as _;
    assert_eq!(std::fs::metadata(&saved).unwrap().permissions().mode() & 0o777, 0o600);

    let beta = project(root.path(), "beta", &fake);
    let connection = connect(&beta, &Config::load(&beta).unwrap(), || panic!("the saved key serves every project")).unwrap();
    assert!(!connection.saved);
    assert_eq!(connection.key_path, saved);
    assert_eq!(fake.requests("GET /me"), 3);
}

#[test]
fn discovery_maps_by_project_name_and_refuses_to_guess() {
    let fake = Fake::start(|_| {
        (200, json!([{"uid": "w1", "name": "Agency", "projects": [
            {"uid": "p1", "name": "Pulsecard", "slug": "pulsecard"},
            {"uid": "p2", "name": "Abundant Mines", "slug": "am"},
            {"uid": "p3", "name": "Twin", "slug": "twin-a"},
            {"uid": "p4", "name": "Twin!", "slug": "twin-b"}
        ]}]))
    });
    let client = FixyClient::new(&fake.url, "good-key").unwrap();
    let map = |folder: &str| resolve_mapping(&client, &Config::default(), &Path::new("/work").join(folder));

    assert_eq!(map("pulse-card").unwrap(), Mapping { workspace: "w1".into(), project: "p1".into() });
    assert_eq!(map("abundant-mines").unwrap().project, "p2");
    assert!(map("twin").is_err(), "two projects match");
    assert!(map("unrelated").is_err(), "no project matches");
    assert_eq!(client.workspaces().unwrap()[0].projects.len(), 4);
}

#[test]
fn sync_pages_links_items_once_and_reports_unassigned_or_deleted_items() {
    let item = |id: &str, title: &str| {
        json!({"id": id, "projectId": "p1", "title": title, "description": format!("{title} details"),
               "status": "todo", "assignee": "u1", "dueDate": "2026-12-10T17:00:00.000Z",
               "updatedAt": "2026-12-01T00:00:00.000Z"})
    };
    let items = Arc::new(Mutex::new(vec![item("a1", "Fix login"), item("a2", "Add export"), item("a3", "Tidy footer")]));
    let fake = Fake::start({
        let items = items.clone();
        move |request| {
            let items = items.lock().unwrap();
            match (request.method.as_str(), request.path.as_str()) {
                ("GET", "/me") => (200, me()),
                ("GET", "/workspaces/w1/items") => {
                    let after = request.query.get("updatedAfter").cloned().unwrap_or_default();
                    let matching: Vec<_> = items
                        .iter()
                        .filter(|item| item["assignee"] == request.query["assignee"] && item["projectId"] == request.query["projectId"])
                        .filter(|item| item["updatedAt"].as_str().unwrap() >= after.as_str())
                        .collect();
                    // Two per page whatever the limit, to exercise paging.
                    let offset: usize = request.query["offset"].parse().unwrap();
                    let next = (offset + 2 < matching.len()).then_some(offset + 2);
                    (200, json!({"data": matching.iter().skip(offset).take(2).collect::<Vec<_>>(),
                                 "total": matching.len(), "limit": 2, "offset": offset, "nextOffset": next}))
                }
                ("GET", path) => match items.iter().find(|item| path == format!("/workspaces/w1/items/{}", item["id"].as_str().unwrap())) {
                    Some(item) => (200, item.clone()),
                    None => (404, json!({"error": "not found"})),
                },
                _ => (400, Value::Null),
            }
        }
    });
    let root = tempfile::tempdir().unwrap();
    let store = cas_store::SqliteTaskStore::open(root.path()).unwrap();
    store.init().unwrap();
    let client = FixyClient::new(&fake.url, "good-key").unwrap();
    let mapping = Mapping { workspace: "w1".into(), project: "p1".into() };
    let linked = |item: &str| {
        store.list(None).unwrap().into_iter().find(|task| task.external_ref.as_deref() == Some(format!("fixy:w1/{item}").as_str())).unwrap()
    };

    let first = sync(&client, &store, root.path(), &mapping).unwrap();
    assert_eq!(first.created.len(), 3);
    assert_eq!(fake.requests("GET /workspaces/w1/items"), 2, "three items at two per page");
    let task = linked("a1");
    assert_eq!((task.title.as_str(), task.description.as_str()), ("Fix login", "Fix login details"));
    assert_eq!(task.labels, ["fixy", "fixy-status:todo", "fixy-due:2026-12-10"]);

    let again = sync(&client, &store, root.path(), &mapping).unwrap();
    assert!(again.created.is_empty() && again.updated.is_empty() && again.unassigned.is_empty() && again.deleted.is_empty());
    assert_eq!(store.list(None).unwrap().len(), 3);

    {
        let now = chrono::Utc::now().to_rfc3339();
        let mut items = items.lock().unwrap();
        items[0]["title"] = json!("Fix login on Safari");
        items[0]["status"] = json!("in_progress");
        items[0]["updatedAt"] = json!(now);
        items[1]["assignee"] = json!("u2");
        items[1]["updatedAt"] = json!(now);
        items.remove(2);
    }
    let changed = sync(&client, &store, root.path(), &mapping).unwrap();
    assert_eq!(changed.updated, [linked("a1").id]);
    assert_eq!(changed.unassigned, [linked("a2").id]);
    assert_eq!(changed.deleted, [linked("a3").id]);
    assert_eq!(store.list(None).unwrap().len(), 3, "Fixy changes never delete tasks");
    assert_eq!(linked("a1").title, "Fix login on Safari");
    assert!(linked("a1").labels.contains(&"fixy-status:in_progress".to_owned()));
}

#[test]
fn reads_retry_throttling_writes_are_never_resent_and_conflicts_are_named() {
    let throttled = Arc::new(Mutex::new(false));
    let fake = Fake::start(move |request| match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/me") => {
            let mut throttled = throttled.lock().unwrap();
            *throttled = !*throttled;
            if *throttled { (429, json!({"error": "slow down"})) } else { (200, me()) }
        }
        ("POST", "/workspaces/w1/items") => (500, json!({"error": "storage"})),
        ("PATCH", "/workspaces/w1/items/a1") => (409, json!({"error": "stale expectedVersion"})),
        _ => (400, Value::Null),
    });
    let client = FixyClient::new(&fake.url, "good-key").unwrap();

    assert_eq!(client.me().unwrap().uid, "u1");
    assert_eq!(fake.requests("GET /me"), 2, "a throttled read is retried");

    let create = client.write("POST", &["workspaces", "w1", "items"], &json!({"projectId": "p1", "title": "t", "description": "d"}));
    assert!(matches!(create, Err(FixyError::Uncertain { .. })), "{create:?}");
    assert_eq!(fake.requests("POST /workspaces/w1/items"), 1, "an uncertain write is never resent");

    let update = client.write("PATCH", &["workspaces", "w1", "items", "a1"], &json!({"title": "t", "expectedVersion": 1}));
    assert!(matches!(update, Err(FixyError::Conflict)), "{update:?}");
}
