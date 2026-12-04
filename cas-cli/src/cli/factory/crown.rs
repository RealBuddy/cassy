use std::path::Path;

use anyhow::{Context, Result};
use clap::Subcommand;

const REFUSED_EXIT: i32 = 75;

#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum CrownCommand {
    /// Exit 75 and name the holder when this supervisor does not hold the project crown
    Require { action: String },
}

pub(super) fn execute(command: &CrownCommand, root: Option<&Path>) -> Result<()> {
    let CrownCommand::Require { action } = command;
    let root = root.context("The project crown requires a Cassy project")?;
    let caller = std::env::var("CAS_AGENT_ID")
        .or_else(|_| std::env::var("CAS_SESSION_ID"))
        .ok();
    if let Some(refusal) = crate::cloud::crown::lead_only_refusal(root, caller.as_deref(), action) {
        eprintln!("{refusal}");
        std::process::exit(REFUSED_EXIT);
    }
    Ok(())
}
