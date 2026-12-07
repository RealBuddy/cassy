//! Secret-shaped values in memories (cas-7c32).
//!
//! Memories are searched, synced and shared, so a credential written into one
//! goes everywhere it goes. Detection is the QA evidence secret scan
//! ([`crate::qa_evidence::first_secret`]); this module applies it to a
//! memory's fields and words the refusal. Nothing here ever holds or prints
//! the value, only where it sits and what shape it has.

use cas_types::Entry;

/// Where in a memory a secret-shaped value sits, and its shape.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) field: &'static str,
    pub(crate) kind: &'static str,
}

/// The first secret-shaped value in the given title or content, if any.
pub(crate) fn find(title: Option<&str>, content: Option<&str>) -> Option<Found> {
    [("title", title), ("content", content)]
        .into_iter()
        .find_map(|(field, text)| {
            crate::qa_evidence::first_secret(text?).map(|kind| Found { field, kind })
        })
}

/// The refusal for a write that would keep `found`. `outcome` is what did
/// not happen ("stored" or "changed").
pub(crate) fn refusal(found: &Found, outcome: &str) -> String {
    format!(
        "Nothing was {outcome}: the memory's {} holds {}. Memories are searched, synced and \
         shared, so credentials do not belong in them. Keep the value in the secret store: ask \
         the operator with `coordination action=message target=operator kind=secret \
         summary=<NAME> message=<what it is for>`; Commander saves it under {} and you get the \
         path, never the value. Then write the memory again with that path in place of the value.",
        found.field,
        found.kind,
        crate::config::DEFAULT_SECRETS_DESTINATION,
    )
}

/// Ids of the memories that already hold a secret-shaped value, with where
/// and what shape. Never the value.
pub(crate) fn scan(entries: &[Entry]) -> Vec<(&str, Found)> {
    entries
        .iter()
        .filter_map(|entry| {
            find(entry.title.as_deref(), Some(entry.content.as_str())).map(|found| (entry.id.as_str(), found))
        })
        .collect()
}
