//! Rubric scorers over the friction ledger (cas-a5eb). Each scorer is a
//! four-label rubric (name, question, labels with value, description and
//! score) shared by the report and any later judge. A hit is a label below the
//! pass line between 0.8 and 0.4, and it names its subject and evidence ids.
//!
//! Measurement only: nothing here gates, refuses or writes. The source is the
//! review rounds Cassy already keeps in `quality_events`.
use std::collections::BTreeMap;
use std::path::Path;

use cas_store::CheckOutcome;
use chrono::{DateTime, Utc};
use serde::Serialize;

use super::{DeliveryReviews, LedgerReport};

#[derive(Debug, Serialize)]
pub(super) struct Label {
    value: &'static str,
    description: &'static str,
    score: f64,
}

const fn label(value: &'static str, description: &'static str, score: f64) -> Label {
    Label { value, description, score }
}

#[derive(Debug, Serialize)]
pub(super) struct Hit {
    /// The delivery the hit is about.
    pub subject: String,
    pub label: &'static str,
    pub score: f64,
    pub measure: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Serialize)]
pub(super) struct Scorer {
    pub name: &'static str,
    pub question: &'static str,
    pub labels: &'static [Label],
    /// Subjects graded, including passes.
    pub scored: usize,
    /// Count per label value over every graded subject.
    pub tally: BTreeMap<&'static str, usize>,
    pub hits: Vec<Hit>,
    /// Subjects seen but not gradable, with why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unscored: Vec<String>,
    /// Why the source could not be read at all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<String>,
}

const PASS_LINE: f64 = 0.6;

impl Scorer {
    fn new(name: &'static str, question: &'static str, labels: &'static [Label]) -> Self {
        Self { name, question, labels, scored: 0, tally: BTreeMap::new(), hits: Vec::new(), unscored: Vec::new(), unavailable: None }
    }

    /// Grade one subject by label index; keep it as a hit below the pass line.
    fn grade(&mut self, index: usize, subject: String, measure: String, evidence: Vec<String>) {
        let label = &self.labels[index];
        self.scored += 1;
        *self.tally.entry(label.value).or_default() += 1;
        if label.score < PASS_LINE {
            self.hits.push(Hit { subject, label: label.value, score: label.score, measure, evidence });
        }
    }
}

const REVIEW_ROUNDS: &[Label] = &[
    label("first_pass", "one review round: the delivery passed when first reviewed", 1.0),
    label("one_return", "two rounds: returned once, then passed with no further cost", 0.8),
    label("repeated_returns", "three or four rounds: review returned it repeatedly; an earlier check would have saved rounds", 0.4),
    label("review_loop", "five or more rounds: the same delivery cycled through review", 0.2),
];

const SUPERVISOR_ALONE: &[Label] = &[
    label("independent", "an independent reviewer recorded the approving verdict", 1.0),
    label("independent_then_supervisor", "an independent reviewer graded this delivery; the supervisor recorded the final pass", 0.8),
    label("supervisor_alone", "the supervisor approved it directly and no independent reviewer graded it", 0.4),
    label("supervisor_alone_repeated", "the supervisor graded it alone over several rounds, including its own rejections", 0.2),
];

/// Every scorer for one report. Sources that cannot be read leave that scorer
/// `unavailable`, never a silent zero.
pub(super) fn score(cas_root: &Path, report: &LedgerReport) -> Vec<Scorer> {
    let local = crate::cloud::resolve_canonical_id(cas_root).unwrap_or_default();
    let db = crate::qa_batch::release_close::read_connection(cas_root);
    let mut scorers = vec![review_rounds(&report.reviews)];
    scorers.push(match &db {
        Ok(db) => supervisor_alone(db, &report.reviews, &local),
        Err(e) => unavailable(Scorer::new("supervisor_alone", Q_SUPERVISOR, SUPERVISOR_ALONE), e),
    });
    scorers
}

fn unavailable(mut scorer: Scorer, reason: &str) -> Scorer {
    scorer.unavailable = Some(reason.to_string());
    scorer
}

fn review_rounds(reviews: &[DeliveryReviews]) -> Scorer {
    let mut scorer = Scorer::new("review_rounds",
        "Did each delivery pass review within two rounds?", REVIEW_ROUNDS);
    for row in reviews {
        let index = match row.rounds.len() { 0 => continue, 1 => 0, 2 => 1, 3 | 4 => 2, _ => 3 };
        scorer.grade(index, delivery(row), format!("{} rounds", row.rounds.len()),
            row.rounds.iter().map(|r| r.verification_id.clone()).collect());
    }
    scorer
}

fn delivery(row: &DeliveryReviews) -> String {
    format!("{} {}", row.task, row.cycle_id.as_deref().unwrap_or("cycle unknown"))
}

const Q_SUPERVISOR: &str = "Was each approved design, spike or deliverable graded by someone other than the supervisor?";

/// Decision-bearing: spikes (designs are spikes) and no-code deliverables.
fn supervisor_alone(db: &rusqlite::Connection, reviews: &[DeliveryReviews], local: &str) -> Scorer {
    let mut scorer = Scorer::new("supervisor_alone", Q_SUPERVISOR, SUPERVISOR_ALONE);
    for row in reviews {
        if row.project != "this project" && row.project != local { continue }
        let Some(last_pass) = row.rounds.iter().rev().find(|r| r.outcome == CheckOutcome::Pass) else { continue };
        let kind: Option<(String, Option<String>)> = db.query_row(
            "SELECT task_type, execution_note FROM tasks WHERE id = ?1", [&row.task],
            |r| Ok((r.get(0)?, r.get(1)?))).ok();
        let Some((task_type, note)) = kind else {
            scorer.unscored.push(format!("{}: task not in this store", row.task));
            continue;
        };
        if task_type != "spike" && note.as_deref() != Some("no-code") { continue }
        let known = |p: &str| p == "independent" || p == "supervisor_direct";
        if !known(&last_pass.provenance) {
            scorer.unscored.push(format!("{}: approving verdict {} has {} provenance", row.task, last_pass.verification_id, last_pass.provenance));
            continue;
        }
        let independent = row.rounds.iter().any(|r| r.provenance == "independent");
        let direct = row.rounds.iter().filter(|r| r.provenance == "supervisor_direct").count();
        let index = match (last_pass.provenance.as_str(), independent) {
            ("independent", _) => 0,
            (_, true) => 1,
            _ if direct > 1 => 3,
            _ => 2,
        };
        let kind = if task_type == "spike" { "spike" } else { "no-code deliverable" };
        scorer.grade(index, delivery(row), format!("{kind}; {direct} supervisor-direct verdict(s)"),
            row.rounds.iter().map(|r| format!("{} {}", r.verification_id, r.provenance)).collect());
    }
    scorer
}

pub(super) fn sqlite_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value).map(|t| t.with_timezone(&Utc)).ok().or_else(||
        chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%.f").ok().map(|t| t.and_utc()))
}

pub(super) fn render(out: &mut String, scorers: &[Scorer]) {
    use std::fmt::Write;
    let _ = writeln!(out, "\nScorers (pass line between 0.8 and 0.4; hits score 0.4 or below)");
    for scorer in scorers {
        let _ = writeln!(out, "  {}: {}", scorer.name, scorer.question);
        let labels = scorer.labels.iter().map(|l| format!("{} {}", l.value, l.score)).collect::<Vec<_>>().join(", ");
        let _ = writeln!(out, "    labels: {labels}");
        if let Some(reason) = &scorer.unavailable {
            let _ = writeln!(out, "    not measured: {reason}");
            continue;
        }
        let tally = scorer.tally.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ");
        let _ = writeln!(out, "    {} scored, {} hit(s){}", scorer.scored, scorer.hits.len(),
            if tally.is_empty() { String::new() } else { format!(" ({tally})") });
        for hit in &scorer.hits {
            let _ = writeln!(out, "    hit {}: {} ({}), {}", hit.subject, hit.label, hit.score, hit.measure);
            let _ = writeln!(out, "      evidence: {}", hit.evidence.join("; "));
        }
        for note in &scorer.unscored {
            let _ = writeln!(out, "    unscored {note}");
        }
    }
}

#[cfg(test)]
mod tests {
    //! Each test replays a Nov 11-12 incident through the report's real path.
    use super::*;
    use cas_types::{Task, TaskType};

    fn at(text: &str) -> DateTime<Utc> { DateTime::parse_from_rfc3339(text).unwrap().with_timezone(&Utc) }

    fn store() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = crate::store::init_cas_dir(dir.path()).unwrap();
        (dir, root)
    }

    fn task(root: &Path, id: &str, kind: TaskType, note: Option<&str>) {
        let mut task = Task::new(id.into(), id.into());
        task.task_type = kind;
        task.execution_note = note.map(str::to_string);
        crate::store::open_task_store(root).unwrap().add(&task).unwrap();
    }

    fn review(root: &Path, task: &str, id: &str, outcome: &str, provenance: &str) {
        let payload = serde_json::from_value(serde_json::json!({"kind": "check_run", "check_id": "task_verifier",
            "stage": "verifier", "outcome": outcome,
            "review": {"verification_id": id, "cycle_id": format!("dc-{task}"), "provenance": provenance}})).unwrap();
        let mut event = cas_store::NewQualityEvent::new(id, payload);
        event.task_id = Some(task.into());
        cas_store::record_quality_event(root, &event).unwrap();
    }

    /// The report as `cas scorecard` builds it for work since the last release.
    fn scored(root: &Path, name: &str) -> Scorer {
        let events = cas_store::quality_events_between(root, None, None).unwrap();
        let mut report = super::super::aggregate("unreleased".into(), false,
            Some(at("2026-11-12T00:42:12Z")), Some(at("2026-11-12T13:00:00Z")), &events);
        report.scorers = score(root, &report);
        report.scorers.into_iter().find(|s| s.name == name).unwrap()
    }

    #[test]
    fn review_rounds_flags_a_delivery_above_two_rounds() {
        let (_dir, root) = store();
        for (id, outcome) in [("ver-1", "fail"), ("ver-2", "fail"), ("ver-3", "pass")] { review(&root, "cas-b5cd", id, outcome, "independent"); }
        for (id, outcome) in [("ver-4", "fail"), ("ver-5", "pass")] { review(&root, "cas-ok", id, outcome, "independent"); }
        let scorer = scored(&root, "review_rounds");
        assert_eq!(scorer.scored, 2);
        assert_eq!(scorer.hits.iter().map(|h| (h.subject.as_str(), h.label, h.evidence.clone())).collect::<Vec<_>>(),
            vec![("cas-b5cd dc-cas-b5cd", "repeated_returns", vec!["ver-1".into(), "ver-2".into(), "ver-3".into()])]);
    }

    #[test]
    fn supervisor_alone_flags_decision_verdicts_without_an_independent_reviewer() {
        let (_dir, root) = store();
        task(&root, "cas-3500", TaskType::Spike, Some("no-code"));
        task(&root, "cas-b021", TaskType::Spike, None);
        task(&root, "cas-c6ff", TaskType::Task, Some("no-code"));
        task(&root, "cas-821e", TaskType::Bug, None);
        review(&root, "cas-3500", "ver-a", "fail", "supervisor_direct");
        review(&root, "cas-3500", "ver-b", "pass", "supervisor_direct");
        review(&root, "cas-b021", "ver-c", "pass", "supervisor_direct");
        review(&root, "cas-c6ff", "ver-d", "pass", "independent");
        review(&root, "cas-821e", "ver-e", "pass", "supervisor_direct");
        let scorer = scored(&root, "supervisor_alone");
        assert_eq!(scorer.scored, 3);
        assert_eq!(scorer.hits.iter().map(|h| (h.subject.as_str(), h.label)).collect::<Vec<_>>(),
            vec![("cas-3500 dc-cas-3500", "supervisor_alone_repeated"), ("cas-b021 dc-cas-b021", "supervisor_alone")]);
        assert!(scorer.hits[1].evidence.iter().any(|e| e.starts_with("ver-c")));
    }
}
