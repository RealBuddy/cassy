//! MCP servers the operator keeps out of every harness (cas-d54b): one table
//! read by `cas tools init` and `cas doctor`, and the edit `cas doctor --fix`
//! makes to the configs that still register them. Everything else in each
//! file is left byte for byte as written.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Result, anyhow};

use super::fs as ifs;
use crate::accounts::{self, Provider};

/// A server the operator keeps out of every harness, and what agents use instead.
pub struct Removed {
    pub name: &'static str,
    pub instead: &'static str,
}

impl Removed {
    pub fn detail(&self) -> String {
        format!("{} MCP server is removed from every harness; {}", self.name, self.instead)
    }
}

pub static REMOVED: [Removed; 3] = [
    Removed { name: "neon", instead: "use the neonctl CLI" },
    Removed { name: "vercel", instead: "use the vercel CLI" },
    Removed { name: "context7", instead: "use exa-search" },
];

/// The table entry a registered server falls under: its name contains the listed one.
pub fn find(server: &str) -> Option<&'static Removed> {
    let lower = server.to_ascii_lowercase();
    REMOVED.iter().find(|removed| lower.contains(removed.name))
}

/// One config file that registers removed servers, and the file as it reads without them.
pub struct Plan {
    pub file: PathBuf,
    /// Each registered server name with the table entry it falls under.
    pub removed: Vec<(String, &'static Removed)>,
    original: String,
    modified: Option<SystemTime>,
    rewritten: String,
}

impl Plan {
    /// `server (instead)` for each removed server.
    pub fn describe(&self) -> String {
        self.removed
            .iter()
            .map(|(server, removed)| format!("{server} ({})", removed.instead))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Write the file without the removed servers; `false` when the file
    /// changed since it was read, so a harness rewriting it is never clobbered.
    pub fn apply(&self) -> Result<bool> {
        ifs::atomic_write_if_unchanged(&self.file, &self.original, self.modified, &self.rewritten)
    }
}

/// How a config file lists its MCP servers.
#[derive(Clone, Copy)]
enum Format {
    /// Claude's JSON: `mcpServers` at the top and under each project.
    Json,
    /// A TOML table of servers: Codex's `mcp_servers`, the proxy's `servers`.
    Toml(&'static str),
}

/// What dropping the removed servers from `file` would do; `None` when it registers none.
fn plan(file: &Path, format: Format) -> Result<Option<Plan>> {
    let modified = std::fs::metadata(file).and_then(|metadata| metadata.modified()).ok();
    let original = ifs::read_capped(file)?;
    // The parse errors are dropped: a TOML one quotes the offending line, which may hold a credential.
    let stripped = match format {
        Format::Json => strip_json(&original),
        Format::Toml(table) => strip_toml(&original, table),
    };
    let (rewritten, names) = stripped.ok_or_else(|| {
        anyhow!("invalid {} in {}", if matches!(format, Format::Json) { "JSON" } else { "TOML" }, file.display())
    })?;
    if names.is_empty() {
        return Ok(None);
    }
    let removed: Vec<(String, &'static Removed)> = names
        .into_iter()
        .filter_map(|name| find(&name).map(|entry| (name, entry)))
        .collect();
    Ok(Some(Plan { file: file.to_path_buf(), removed, original, modified, rewritten }))
}

/// The config files that can register an MCP server for this project or this
/// user: the project's `.mcp.json`, Codex config and proxy config, the user's
/// proxy config, Claude's `.claude.json` for the default profile and each
/// account, and the Codex configs (the shared base the accounts link to, and
/// any account that keeps its own).
fn config_files(project_root: &Path, home: Option<&Path>, user_proxy: Option<&Path>) -> Vec<(PathBuf, Format)> {
    let (codex, proxy) = (Format::Toml("mcp_servers"), Format::Toml("servers"));
    let mut files = vec![
        (project_root.join(".mcp.json"), Format::Json),
        (project_root.join(".codex/config.toml"), codex),
        (project_root.join(".cas/proxy.toml"), proxy),
    ];
    files.extend(user_proxy.map(|file| (file.to_path_buf(), proxy)));
    if let Some(home) = home {
        files.push((home.join(".claude.json"), Format::Json));
        files.push((Provider::Codex.base_dir(home).join("config.toml"), codex));
        for (provider, name, format) in [(Provider::Claude, ".claude.json", Format::Json), (Provider::Codex, "config.toml", codex)] {
            let homes = accounts::discover(provider, home).unwrap_or_default();
            files.extend(homes.into_iter().map(|account| (account.path.join(name), format)));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files.dedup_by(|a, b| a.0 == b.0);
    // A symlink is another file's business: the Codex accounts link to the shared base, which is listed.
    files.retain(|(file, _)| ifs::is_regular_file(file));
    files
}

/// Every config file for this project and user that registers a removed
/// server, and a note for each file that could not be read.
pub fn scan(project_root: &Path, home: Option<&Path>, user_proxy: Option<&Path>) -> (Vec<Plan>, Vec<String>) {
    let mut plans = Vec::new();
    let mut unreadable = Vec::new();
    for (file, format) in config_files(project_root, home, user_proxy) {
        match plan(&file, format) {
            Ok(Some(found)) => plans.push(found),
            Ok(None) => {}
            Err(error) => unreadable.push(format!("{error:#}")),
        }
    }
    (plans, unreadable)
}

/// `text` without the removed members of its `table` of servers, edited in
/// place so comments, order and every other table stay as written.
fn strip_toml(text: &str, table: &str) -> Option<(String, Vec<String>)> {
    let mut document: toml_edit::DocumentMut = text.parse().ok()?;
    let mut removed = Vec::new();
    if let Some(servers) = document.get_mut(table).and_then(|item| item.as_table_like_mut()) {
        let names: Vec<String> = servers
            .iter()
            .map(|(name, _)| name.to_string())
            .filter(|name| find(name).is_some())
            .collect();
        for name in names {
            servers.remove(&name);
            removed.push(name);
        }
    }
    Some((document.to_string(), removed))
}

/// `text` without the removed members of its `mcpServers` objects, the
/// top-level one and each project's. Only those members' bytes (and the comma beside them) are cut: a
/// round-trip through a JSON value would rewrite the escapes, spacing and
/// number forms of everything else in a file the harness owns.
fn strip_json(text: &str) -> Option<(String, Vec<String>)> {
    serde_json::from_str::<serde_json::Value>(text).ok()?;
    let mut text = text.to_string();
    let mut removed = Vec::new();
    while let Some((server, cut)) = next_removal(&text) {
        text.replace_range(cut, "");
        removed.push(server);
    }
    // A cut that left invalid JSON is never written.
    serde_json::from_str::<serde_json::Value>(&text).ok()?;
    Some((text, removed))
}

/// A member of a JSON object: its key and where its bytes are.
struct Member {
    key: String,
    /// The opening quote of the key.
    start: usize,
    /// The first byte of the value.
    value: usize,
    /// One past the last byte of the value.
    end: usize,
}

/// Where each `mcpServers` object of a Claude config opens: the top-level
/// one and each entry of `projects` (any other nesting is not a registration).
fn server_objects(text: &str) -> Vec<usize> {
    let named = |list: &[Member], key: &str| -> Vec<usize> {
        list.iter().filter(|member| member.key == key).map(|member| member.value).collect()
    };
    let top = members(text, skip_space(text.as_bytes(), 0)).unwrap_or_default();
    let mut opens = named(&top, "mcpServers");
    for projects in named(&top, "projects") {
        for project in members(text, projects).unwrap_or_default() {
            opens.extend(named(&members(text, project.value).unwrap_or_default(), "mcpServers"));
        }
    }
    opens
}

/// The first removed `mcpServers` member, and the bytes to cut so its
/// neighbours keep their commas and layout.
fn next_removal(text: &str) -> Option<(String, Range<usize>)> {
    let bytes = text.as_bytes();
    server_objects(text).into_iter().find_map(|open| {
        let list = members(text, open)?;
        let index = list.iter().position(|member| find(&member.key).is_some())?;
        let cut = if index > 0 {
            list[index - 1].end..list[index].end
        } else if list.len() > 1 {
            list[0].start..list[1].start
        } else {
            (open + 1)..skip_space(bytes, list[0].end)
        };
        Some((list[index].key.clone(), cut))
    })
}

/// The members of the JSON object that opens at `open`. `text` is valid JSON.
fn members(text: &str, open: usize) -> Option<Vec<Member>> {
    let bytes = text.as_bytes();
    if *bytes.get(open)? != b'{' {
        return None;
    }
    let mut found = Vec::new();
    let mut at = skip_space(bytes, open + 1);
    while *bytes.get(at)? != b'}' {
        if bytes[at] != b'"' {
            return None;
        }
        let key_end = string_end(bytes, at)?;
        let key = serde_json::from_str::<String>(&text[at..key_end]).ok()?;
        let colon = skip_space(bytes, key_end);
        if *bytes.get(colon)? != b':' {
            return None;
        }
        let value = skip_space(bytes, colon + 1);
        let end = value_end(bytes, value)?;
        found.push(Member { key, start: at, value, end });
        at = skip_space(bytes, end);
        if *bytes.get(at)? == b',' {
            at = skip_space(bytes, at + 1);
        }
    }
    Some(found)
}

fn skip_space(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(|byte| byte.is_ascii_whitespace()) {
        at += 1;
    }
    at
}

/// One past the closing quote of the string that opens at `at`.
fn string_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut index = at + 1;
    while let Some(&byte) = bytes.get(index) {
        match byte {
            b'\\' => index += 2,
            b'"' => return Some(index + 1),
            _ => index += 1,
        }
    }
    None
}

/// One past the last byte of the JSON value that starts at `at`.
fn value_end(bytes: &[u8], at: usize) -> Option<usize> {
    match *bytes.get(at)? {
        b'"' => string_end(bytes, at),
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut index = at;
            while let Some(&byte) = bytes.get(index) {
                match byte {
                    b'"' => {
                        index = string_end(bytes, index)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(index + 1);
                        }
                    }
                    _ => {}
                }
                index += 1;
            }
            None
        }
        _ => {
            let mut index = at;
            while bytes
                .get(index)
                .is_some_and(|&byte| !byte.is_ascii_whitespace() && !matches!(byte, b',' | b'}' | b']'))
            {
                index += 1;
            }
            Some(index)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What stripping leaves of each shape of `mcpServers`: the cut takes the
    /// removed member and one comma, and nothing else moves.
    #[test]
    fn json_cut_takes_only_the_removed_members_and_one_comma() {
        let cases = [
            ("{\n  \"mcpServers\": {\n    \"a\": {\"x\": 1},\n    \"context7\": {\"u\": \"}\"},\n    \"b\": 2\n  },\n  \"z\": 1\n}\n", "{\n  \"mcpServers\": {\n    \"a\": {\"x\": 1},\n    \"b\": 2\n  },\n  \"z\": 1\n}\n", 1),
            ("{\"mcpServers\":{\"context7\":{\"u\":1},\"b\":2}}", "{\"mcpServers\":{\"b\":2}}", 1),
            ("{\"mcpServers\":{\"b\":2, \"neon\": [1,{\"q\":\"\\\"}\"}] }}", "{\"mcpServers\":{\"b\":2 }}", 1),
            ("{\n  \"mcpServers\": {\n    \"context7\": {}\n  }\n}\n", "{\n  \"mcpServers\": {}\n}\n", 1),
            ("{\n  \"mcpServers\": {\n    \"neon\": 1,\n    \"vercel\": 2,\n    \"keep\": 3,\n    \"Context7-docs\": 4\n  }\n}", "{\n  \"mcpServers\": {\n    \"keep\": 3\n  }\n}", 3),
            // Each project's table is cut too; any other nesting is not a registration.
            ("{\"other\":{\"mcpServers\":{\"neon\":{}}},\"projects\":{\"p\":{\"mcpServers\":{\"context7\":{},\"k\":1}},\"q\":{\"mcpServers\":{\"neon\":{}}}}}", "{\"other\":{\"mcpServers\":{\"neon\":{}}},\"projects\":{\"p\":{\"mcpServers\":{\"k\":1}},\"q\":{\"mcpServers\":{}}}}", 2),
        ];
        for (before, after, count) in cases {
            let (text, removed) = strip_json(before).unwrap();
            assert_eq!((text.as_str(), removed.len()), (after, count), "{before}");
        }
        assert!(strip_json("{\"mcpServers\":{\"context7\":}").is_none());
    }
}
