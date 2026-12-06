//! `cas theme read|revert`: the terminal escape for agent-authored Commander
//! themes. It calls the same module as the `theme` MCP tool.

use anyhow::Result;
use chrono::{DateTime, Local, Utc};
use clap::Subcommand;
use serde_json::Value;

use crate::theme::ops::Themes;
use crate::theme::store::Author;

#[derive(Subcommand, Debug)]
pub enum ThemeCommands {
    /// Show the current theme, who set it, and the history
    Read,
    /// Go back one step, or to the default colourway
    Revert {
        /// `previous` (default) or `default`
        #[arg(long, value_parser = ["previous", "default"])]
        to: Option<String>,
    },
}

pub fn execute(cmd: &ThemeCommands, json: bool) -> Result<()> {
    let themes = Themes::for_user()?;
    let value = match cmd {
        ThemeCommands::Read => themes.read(Utc::now())?,
        ThemeCommands::Revert { to } => themes.revert(Author::operator(), to.as_deref(), Utc::now())?,
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&value)?);
    } else {
        match cmd {
            ThemeCommands::Read => print_read(&value),
            ThemeCommands::Revert { .. } => println!("Now: {}", describe(&value)),
        }
    }
    Ok(())
}

fn describe(entry: &Value) -> String {
    let text = |value: &Value| value.as_str().unwrap_or("").to_owned();
    let name = text(&entry["name"]);
    let by = match (entry["author"]["name"].as_str(), entry["intent"].as_str()) {
        (Some(author), Some(intent)) => format!(" · {author} · {intent}"),
        _ => String::new(),
    };
    let at = entry["set_at"]
        .as_str()
        .and_then(|at| at.parse::<DateTime<Utc>>().ok())
        .map(|at| format!(" · {}", at.with_timezone(&Local).format("%b %-d, %-I:%M %p")))
        .unwrap_or_default();
    format!("{name}{by}{at}")
}

fn print_read(value: &Value) {
    let current = &value["current"];
    let name = match (&current["choice"]["colourway"], &current["choice"]["custom"]["name"]) {
        (Value::String(key), _) => key.clone(),
        (_, Value::String(name)) => name.clone(),
        _ => String::from("default"),
    };
    let mut line = current.clone();
    line["name"] = Value::String(name);
    println!("Theme: {}", describe(&line));
    println!(
        "Revision {} · owner {} · mood themes {}",
        value["revision"],
        value["owner"].as_str().unwrap_or("open"),
        if value["mood_themes"].as_bool().unwrap_or(false) { "on" } else { "off" },
    );
    for entry in value["history"].as_array().into_iter().flatten() {
        println!("  {} {}", entry["id"].as_str().unwrap_or(""), describe(entry));
    }
    println!("Revert with `cas theme revert`, or `cas theme revert --to default`.");
}
