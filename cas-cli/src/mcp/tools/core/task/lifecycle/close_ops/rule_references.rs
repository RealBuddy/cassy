use super::*;
use crate::rule_refs::{
    RULE_DRIVEN_SITES_EXAMPLE, scope_matches, task_brief, task_context as context,
    task_rule_ids as cited_ids,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Component, Path};

const PREFIX: &str = "RULE REFERENCES REQUIRED";
const DECLARATION: &str = "Rule-driven sites:";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    rule_id: String,
    path: String,
    anchor: String,
    scope: Option<String>,
}

/// Every line naming the field followed by a JSON array declares sites, so a
/// bulleted or quoted declaration is parsed rather than skipped. Text after
/// the array (a closing backtick or prose) is ignored; a malformed array
/// refuses with its line.
fn declarations(text: &str) -> Result<Vec<Site>, String> {
    let mut sites = Vec::new();
    for line in text.lines() {
        let Some((_, rest)) = line.split_once(DECLARATION) else {
            continue;
        };
        let json = rest.trim_start();
        if !json.starts_with('[') {
            continue; // Prose naming the field, not a declaration.
        }
        let values = serde_json::Deserializer::from_str(json)
            .into_iter::<Vec<Site>>()
            .next()
            .unwrap_or_else(|| Ok(Vec::new()))
            .map_err(|error| {
                format!(
                    "{DECLARATION} needs a JSON array of rule_id, path, anchor and scope: {error}\nin: {}",
                    line.trim()
                )
            })?;
        sites.extend(values);
    }
    Ok(sites)
}

fn check_anchor(repo: &Path, head: &str, path: &str, anchor: &str) -> anyhow::Result<()> {
    if anchor.is_empty()
        || path.is_empty()
        || Path::new(path)
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        anyhow::bail!("site needs a repository-relative path and a nonempty anchor");
    }
    let text = crate::qa_impact::io::git(repo, &["cat-file", "blob", &format!("{head}:{path}")])?;
    let matches = text.lines().filter(|line| line.trim() == anchor).count();
    anyhow::ensure!(matches == 1, "anchor must match one trimmed source line (found {matches})");
    Ok(())
}

fn validate(
    repo: &Path,
    head: Option<&str>,
    task: &Task,
    receipt: &str,
    rules: &[Rule],
) -> Result<(), String> {
    let mut sites = declarations(task_brief(task))?;
    let receipt_sites = declarations(receipt)?;
    if receipt_sites.is_empty() {
        sites.extend(declarations(task.deliverables.parked_close_reason.as_deref().unwrap_or_default())?);
    } else {
        sites.extend(receipt_sites);
    }
    let mut missing_ids = cited_ids(task, rules);
    let mut anchors = BTreeMap::new();
    let mut problems = Vec::new();
    for site in &sites {
        let Some(rule) = rules.iter().find(|rule| rule.id == site.rule_id) else {
            return Err(format!(
                "declared site {} cites unknown rule {}",
                site.path, site.rule_id
            ));
        };
        missing_ids.remove(&site.rule_id);
        let scoped = anchors
            .entry((site.rule_id.as_str(), site.path.as_str(), site.anchor.trim()))
            .or_insert(false);
        if let Some(scope) = &site.scope {
            *scoped = true;
            if scope.trim().is_empty() || !scope_matches(rule, scope) {
                problems.push(format!(
                    "{}: {} scope must be nonempty and match stored stakeholder.scope when present",
                    site.path, site.rule_id
                ));
            }
        }
    }
    if missing_ids.is_empty() && anchors.is_empty() {
        return Ok(());
    }
    let head = head.ok_or("cannot resolve the delivered tip for cited rules")?;
    problems.extend(missing_ids.into_iter().map(|id| format!("{id}: no declared site")));
    for ((rule_id, path, anchor), scoped) in anchors {
        if !scoped {
            problems.push(format!("{path}: {anchor} needs a scope for {rule_id} in the declaration"));
        }
        if let Err(error) = check_anchor(repo, head, path, anchor) {
            problems.push(format!("{path}: {anchor}: {error:#}"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{}\nDeclare causal sites in the brief or close receipt as one JSON line:\n{RULE_DRIVEN_SITES_EXAMPLE}\nThe verifier checks undeclared causal changes.",
            problems.join("\n")
        ))
    }
}

impl CasCore {
    // gate[G-48 park as-of]: Rule references required
    pub(super) fn check_rule_reference_delivery(
        &self,
        task: &Task,
        repo: &Path,
        head: Option<&str>,
        receipt: &str,
    ) -> Result<(), String> {
        if !context(task).contains("rule-")
            && !receipt.contains(DECLARATION)
            && !task
                .deliverables
                .parked_close_reason
                .as_deref()
                .unwrap_or_default()
                .contains(DECLARATION)
        {
            return Ok(());
        }
        let rules = self
            .open_rule_store()
            .map_err(|error| crate::gates::tag("G-48", format!("{PREFIX}: {error}")))?
            .list()
            .map_err(|error| crate::gates::tag("G-48", format!("{PREFIX}: cannot read cited rules: {error}")))?;
        validate(repo, head, task, receipt, &rules)
            .map_err(|message| crate::gates::tag("G-48", format!("{PREFIX}:\n{message}")))
    }
}
