//! `cas doctor` row for memories that already hold a secret-shaped value
//! (cas-7c32). Report only: ids and where the value sits, never the value.
//! New writes are refused by the memory tools; this finds the old ones.

use super::{Check, CheckStatus};
use cas_types::Entry;
use std::path::Path;

const NAME: &str = "memory secrets";

/// Ids listed before counting the rest.
const LISTED: usize = 20;

pub(super) fn check(cas_root: &Path) -> Check {
    let entries = crate::store::open_store_local(cas_root)
        .map_err(|error| error.to_string())
        .and_then(|store| {
            let mut entries = store.list().map_err(|error| error.to_string())?;
            entries.extend(store.list_archived().map_err(|error| error.to_string())?);
            Ok(entries)
        });
    match entries {
        Ok(entries) => check_for(&entries),
        Err(error) => Check::new(NAME, CheckStatus::Warning, format!("cannot scan memories: {error}")),
    }
}

fn check_for(entries: &[Entry]) -> Check {
    let found = crate::memory_secrets::scan(entries);
    if found.is_empty() {
        return Check::new(NAME, CheckStatus::Ok, "no memory holds a secret-shaped value");
    }
    let mut lines = vec![format!(
        "{} memor{} hold{} a secret-shaped value (report only; values are never printed):",
        found.len(),
        if found.len() == 1 { "y" } else { "ies" },
        if found.len() == 1 { "s" } else { "" },
    )];
    lines.extend(found.iter().take(LISTED).map(|(id, hit)| format!("  {id}: {} holds {}", hit.field, hit.kind)));
    if found.len() > LISTED {
        lines.push(format!("  +{} more", found.len() - LISTED));
    }
    lines.push(format!(
        "Way back: rewrite each one redacted (`memory action=update id=<id> content=...`), keep the value in the secret store (Commander kind=secret, saved under {}), and rotate the credential: it has already been stored and may have synced. Doctor changes nothing.",
        crate::config::DEFAULT_SECRETS_DESTINATION,
    ));
    Check::new(NAME, CheckStatus::Warning, lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Built at run time so this file holds no secret-shaped literal.
    fn token() -> String {
        format!("sk-live-{}", "a1B2c3D4e5".repeat(4))
    }

    fn entry(id: &str, title: Option<&str>, content: &str) -> Entry {
        Entry { id: id.into(), title: title.map(str::to_string), content: content.into(), ..Default::default() }
    }

    #[test]
    fn doctor_lists_ids_of_memories_holding_a_secret_without_printing_it_cas_7c32() {
        let value = token();
        let leaked_title = format!("key {value}");
        let entries = [
            entry("clean-1", None, "Authorization: REDACTED"),
            entry("leak-1", None, &format!("key: {value}")),
            entry("leak-2", Some(leaked_title.as_str()), "ordinary"),
        ];
        let report = check_for(&entries);
        assert!(matches!(report.status, CheckStatus::Warning), "{}", report.message);
        assert!(report.message.contains("leak-1"), "{}", report.message);
        assert!(report.message.contains("leak-2"), "{}", report.message);
        assert!(!report.message.contains("clean-1"), "{}", report.message);
        assert!(!report.message.contains(&value), "the value must not be printed: {}", report.message);

        assert!(matches!(check_for(&entries[..1]).status, CheckStatus::Ok));
    }
}
