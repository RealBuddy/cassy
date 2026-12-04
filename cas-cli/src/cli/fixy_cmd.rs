//! `cas fixy` — Fixy tickets assigned to you as Cassy tasks (cas-bab2).
use std::io::{IsTerminal, Read};
use std::path::Path;

use clap::Subcommand;

use crate::config::Config;

#[derive(Debug, Clone, Subcommand)]
pub enum FixyCommands {
    /// Check the saved Fixy API key; with none saved, read one from a
    /// hidden prompt or stdin, check it and save it as a secret
    Connect,
    /// List the Fixy workspaces and projects the key can reach
    Workspaces,
    /// Create or update a task for each Fixy item assigned to you in this
    /// project's Fixy project
    Sync,
}

pub fn execute(command: &FixyCommands, cas_root: &Path) -> anyhow::Result<()> {
    let config = Config::load(cas_root)?;
    match command {
        FixyCommands::Connect => {
            let connection = crate::fixy::connect(cas_root, &config, || {
                if std::io::stdin().is_terminal() {
                    Ok(inquire::Password::new("Fixy API key").without_confirmation().prompt()?)
                } else {
                    let mut key = String::new();
                    std::io::stdin().read_to_string(&mut key)?;
                    Ok(key)
                }
            })?;
            let verb = if connection.saved { "saved in" } else { "already saved in" };
            println!("Connected to Fixy as {} (key {})", connection.me.display_name, connection.me.key_name);
            println!("Key {verb} {}", connection.key_path.display());
        }
        FixyCommands::Workspaces => {
            for workspace in crate::fixy::client(cas_root, &config)?.workspaces()? {
                println!("{}  {}", workspace.name, workspace.uid);
                for project in workspace.projects {
                    println!("  {}  {}", project.name, project.uid);
                }
            }
        }
        FixyCommands::Sync => {
            let client = crate::fixy::client(cas_root, &config)?;
            let mapping = crate::fixy::resolve_mapping(&client, &config, cas_root.parent().unwrap_or(cas_root))?;
            let store = crate::store::open_task_store(cas_root)?;
            let report = crate::fixy::sync(&client, &*store, cas_root, &mapping)?;
            println!("Fixy project {} in workspace {}", mapping.project, mapping.workspace);
            println!("Created {}: {}", report.created.len(), report.created.join(", "));
            println!("Updated {}: {}", report.updated.len(), report.updated.join(", "));
            println!("Unchanged {}", report.unchanged);
            if !report.unassigned.is_empty() {
                println!("No longer assigned to you in this project (tasks kept): {}", report.unassigned.join(", "));
            }
            if !report.deleted.is_empty() {
                println!("Deleted in Fixy (tasks kept): {}", report.deleted.join(", "));
            }
        }
    }
    Ok(())
}
