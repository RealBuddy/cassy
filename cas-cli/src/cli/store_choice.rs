//! cas-e1c7: which store an identity- or config-changing command writes when
//! `CAS_ROOT` and the working directory name different Cassy stores.
//!
//! `CAS_ROOT` wins for every read and most writes: factory workers in clones
//! rely on it (cas-b69a). A command that rewrites project identity or config,
//! though, once rewrote cas-src's `[project] canonical_id` when it was run from
//! another project's directory in a factory shell, and the override notice only
//! printed beside the success line. Those commands now refuse up front, before
//! anything is written, until `--store` picks one of the two stores.

use std::path::PathBuf;

use clap::{Args, ValueEnum};

use crate::store::detect::{RootConflict, find_cas_root, find_cas_root_ignoring_env, root_conflict};

/// The store a guarded command writes when `CAS_ROOT` and the working
/// directory disagree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StoreChoice {
    /// The store `CAS_ROOT` names.
    CasRoot,
    /// The store this working directory resolves to.
    Here,
}

/// `--store`, flattened into each guarded command.
#[derive(Args, Debug, Clone, Default)]
pub struct StoreChoiceArgs {
    /// Write `here` (the working directory's store, which must exist) or
    /// `cas-root`. If both stores exist and differ, a choice is required.
    #[arg(long, value_enum, value_name = "STORE")]
    pub store: Option<StoreChoice>,
}

pub(super) fn write_root(
    command: &str,
    choice: Option<StoreChoice>,
) -> anyhow::Result<Option<PathBuf>> {
    if choice == Some(StoreChoice::Here) {
        return Ok(Some(find_cas_root_ignoring_env(&std::env::current_dir()?)?));
    }

    let resolved = find_cas_root().ok();
    match (choice, root_conflict()) {
        (None, Some(conflict)) => anyhow::bail!(refusal(command, &conflict)),
        (Some(StoreChoice::CasRoot), Some(conflict)) => Ok(Some(conflict.env_root)),
        _ => Ok(resolved),
    }
}

/// The refusal: both stores, nothing written, and the flags that pick one.
pub fn refusal(command: &str, conflict: &RootConflict) -> String {
    format!(
        "`{command}` not run: CAS_ROOT and this directory are different Cassy stores, \
         and this command changes project identity or config.\n\
         \x20 CAS_ROOT store:          {env}\n\
         \x20 this directory's store:  {cwd}\n\
         Nothing was written. Pick the store to write:\n\
         \x20 {command} … --store here       writes {cwd}\n\
         \x20 {command} … --store cas-root   writes {env}\n\
         Or clear the variable for this one command: env -u CAS_ROOT {command} …",
        env = conflict.env_root.display(),
        cwd = conflict.cwd_root.display(),
    )
}
