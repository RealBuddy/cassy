//! Weekly supervisor-slip tally per project, from stored rows (cas-4f05).
//!
//! Each slip is counted once, in the week it was detected, with the minutes it cost:
//! - `override_proved_wrong`: a red-CI merge override, then an independent verifier
//!   rejection of the same task. Minutes run from the override to the rejection.
//! - `rejected_after_merge`: any other independent verifier rejection of a parked
//!   delivery (one with a cycle). Minutes run from the task's previous review-path
//!   row (verdict, merge gate, override), else the review's own duration.
//! - `repeated_operator_ask`: an operator prompt of three or more words sent again
//!   unchanged in one session. Minutes run from the previous identical ask.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use anyhow::{Context, Result};
use cas_store::{CheckOutcome, InterventionKind, QualityEvent, QualityPayload};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

use super::scorers::sqlite_time;
use super::{minutes_between, project_name};

#[derive(Debug, Default, Serialize)]
pub(super) struct Slips {
    weeks: Vec<Week>,
    /// Why repeated operator asks could not be counted; never a silent zero.
    operator_asks_unread: Option<String>,
}

#[derive(Debug, Serialize)]
struct Week {
    project: String,
    /// Monday (UTC) of the week the slips were detected.
    week_of: NaiveDate,
    rejected_after_merge: Tally,
    override_proved_wrong: Tally,
    repeated_operator_ask: Tally,
}

#[derive(Debug, Default, Serialize)]
struct Tally {
    count: usize,
    minutes: f64,
    subjects: Vec<String>,
}

pub(super) struct Ask {
    id: i64,
    session: String,
    prompt: String,
    at: DateTime<Utc>,
}

/// Prompts the operator typed in Commander, oldest first.
pub(super) fn operator_asks(root: &Path) -> Result<Vec<Ask>> {
    let db = Connection::open_with_flags(root.join("cas.db"), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .context("cas.db unreadable")?;
    let mut stmt = db.prepare("SELECT id, factory_session, prompt, created_at FROM prompt_queue
        WHERE origin_kind='paired_device' AND operator_verified=1 AND factory_session IS NOT NULL ORDER BY id")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))?;
    let mut asks = Vec::new();
    for row in rows {
        let (id, session, prompt, at) = row?;
        if let Some(at) = sqlite_time(&at) { asks.push(Ask { id, session, prompt, at }); }
    }
    Ok(asks)
}

enum Step { Verdict { fail: bool, cycle: bool, minutes: Option<f64> }, Merge, Override }

fn step(event: &QualityEvent, superseded: &BTreeSet<(&str, &str)>) -> Option<(String, Step)> {
    let task = event.task_id.clone()?;
    let step = match &event.payload {
        QualityPayload::CheckRun { check_id, review: Some(r), outcome, minutes, .. }
            if check_id == "task_verifier" && r.provenance == "independent"
                && matches!(outcome, CheckOutcome::Pass | CheckOutcome::Fail)
                && !superseded.contains(&(event.project_id.as_str(), event.id.as_str())) =>
            Step::Verdict { fail: *outcome == CheckOutcome::Fail, cycle: r.cycle_id.is_some(), minutes: *minutes },
        QualityPayload::CheckRun { check_id, .. } if check_id == crate::quality_ledger::MERGE_GATE_CHECK => Step::Merge,
        QualityPayload::Intervention { intervention: InterventionKind::OverrideMerge, .. } => Step::Override,
        _ => return None,
    };
    Some((task, step))
}

/// `in_window` is asked about the moment each slip was detected.
pub(super) fn compute(history: &[QualityEvent], asks: Result<Vec<Ask>>, in_window: impl Fn(DateTime<Utc>) -> bool) -> Slips {
    let superseded: BTreeSet<_> = history.iter().filter_map(|e| match &e.payload {
        QualityPayload::CheckRun { review: Some(r), .. } => r.supersedes.as_deref().map(|id| (e.project_id.as_str(), id)),
        _ => None,
    }).collect();
    let mut weeks = BTreeMap::<(String, NaiveDate), Week>::new();
    let mut slip = |project: &str, at: DateTime<Utc>, pick: fn(&mut Week) -> &mut Tally, subject: String, minutes: f64| {
        if !in_window(at) { return }
        let week_of = at.date_naive() - Duration::days(i64::from(at.weekday().num_days_from_monday()));
        let week = weeks.entry((project.to_string(), week_of)).or_insert_with(|| Week {
            project: project.to_string(), week_of, rejected_after_merge: Tally::default(),
            override_proved_wrong: Tally::default(), repeated_operator_ask: Tally::default(),
        });
        let tally = pick(week);
        tally.count += 1;
        tally.minutes += minutes;
        tally.subjects.push(subject);
    };

    let mut tasks = BTreeMap::<(String, String), Vec<(&QualityEvent, Step)>>::new();
    let mut seen = BTreeSet::new();
    for event in history {
        let Some((task, step)) = step(event, &superseded) else { continue };
        if let QualityPayload::CheckRun { review: Some(r), .. } = &event.payload
            && matches!(step, Step::Verdict { .. })
            && !seen.insert((event.project_id.as_str(), r.verification_id.as_str())) { continue }
        tasks.entry((project_name(event), task)).or_default().push((event, step));
    }
    for ((project, task), steps) in &mut tasks {
        steps.sort_by_key(|(e, _)| (e.occurred_at, e.seq));
        let first_fail_after = |i: usize| steps[i + 1..].iter().position(|(_, s)| matches!(s, Step::Verdict { fail: true, .. })).map(|p| i + 1 + p);
        let mut claimed = BTreeSet::new();
        for (i, (event, step)) in steps.iter().enumerate() {
            if !matches!(step, Step::Override) { continue }
            if let Some(j) = first_fail_after(i) && claimed.insert(j) {
                let rejected = steps[j].0.occurred_at;
                slip(project, rejected, |w| &mut w.override_proved_wrong, task.clone(), minutes_between(event.occurred_at, rejected));
            }
        }
        for (j, (event, step)) in steps.iter().enumerate() {
            let Step::Verdict { fail: true, cycle: true, minutes } = step else { continue };
            if claimed.contains(&j) { continue }
            let lost = j.checked_sub(1).map_or(minutes.unwrap_or(0.0), |p| minutes_between(steps[p].0.occurred_at, event.occurred_at));
            slip(project, event.occurred_at, |w| &mut w.rejected_after_merge, task.clone(), lost);
        }
    }

    let mut operator_asks_unread = None;
    match asks {
        Ok(asks) => {
            let mut last = BTreeMap::<(String, String), DateTime<Utc>>::new();
            for ask in asks {
                let prompt = ask.prompt.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();
                if prompt.len() < 3 { continue }
                if let Some(previous) = last.insert((ask.session, prompt.join(" ")), ask.at) {
                    slip("this project", ask.at, |w| &mut w.repeated_operator_ask, format!("ask #{}", ask.id), minutes_between(previous, ask.at));
                }
            }
        }
        Err(error) => operator_asks_unread = Some(format!("{error:#}")),
    }
    Slips { weeks: weeks.into_values().collect(), operator_asks_unread }
}

pub(super) fn render(out: &mut String, slips: &Slips) {
    let _ = writeln!(out, "\nSupervisor slips (weekly, minutes lost)");
    if slips.weeks.is_empty() { let _ = writeln!(out, "  none recorded"); }
    let part = |label: &str, tally: &Tally| format!("{label} {} ({:.0} min{}{})", tally.count, tally.minutes,
        if tally.subjects.is_empty() { "" } else { ": " }, tally.subjects.join(", "));
    for week in &slips.weeks {
        let _ = writeln!(out, "  {} week of {}: {}; {}; {}", week.project, week.week_of,
            part("rejected after merge", &week.rejected_after_merge),
            part("override proved wrong", &week.override_proved_wrong),
            part("repeated operator ask", &week.repeated_operator_ask));
    }
    if let Some(reason) = &slips.operator_asks_unread {
        let _ = writeln!(out, "  repeated operator asks unknown ({reason})");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Nov 29 incidents, as stored: cas-c454 merged over red CI and then rejected,
    /// cas-28f7 rejected twice, and an operator asking the same thing twice.
    #[test]
    fn nov_29_override_rejection_and_repeated_ask_are_tallied_with_minutes() {
        let at = |t: &str| DateTime::parse_from_rfc3339(&format!("2026-11-29T{t}Z")).unwrap().with_timezone(&Utc);
        let mut seq = 0;
        let mut row = |t: &str, task: &str, payload: serde_json::Value| {
            seq += 1;
            QualityEvent { seq, id: format!("e{seq}"), occurred_at: at(t), task_id: Some(task.into()), release_version: None,
                actor: None, title: None, link: None, local_note: None, from_cloud: false, project_id: String::new(),
                payload: serde_json::from_value(payload).unwrap() }
        };
        let verdict = |outcome: &str, id: &str, cycle: &str, provenance: &str| serde_json::json!({"kind": "check_run",
            "check_id": "task_verifier", "stage": "verifier", "outcome": outcome, "minutes": 4.0,
            "review": {"verification_id": id, "cycle_id": cycle, "provenance": provenance}});
        let merge = |outcome: &str| serde_json::json!({"kind": "check_run", "check_id": "worktree_merge", "stage": "lane", "outcome": outcome});
        let history = vec![
            row("16:58:15", "cas-c454", verdict("pass", "ver-1", "dc-c454", "independent")),
            row("16:58:24", "cas-c454", merge("fail")),
            row("17:49:26", "cas-c454", merge("pass")),
            row("17:49:26", "cas-c454", serde_json::json!({"kind": "intervention", "intervention": "override_merge"})),
            row("17:51:39", "cas-c454", verdict("fail", "ver-2", "dc-c454", "independent")),
            row("18:31:23", "cas-28f7", verdict("fail", "ver-3", "dc-28f7", "independent")),
            row("19:02:09", "cas-28f7", verdict("fail", "ver-4", "dc-28f7", "independent")),
            row("19:10:00", "cas-direct", verdict("fail", "ver-5", "dc-direct", "supervisor_direct")),
        ];
        let ask = |id, at_: &str, prompt: &str| Ask { id, session: "ready-jay-58".into(), prompt: prompt.into(), at: at(at_) };
        let asks = vec![
            ask(1, "19:41:20", "again"), ask(2, "19:41:30", "again"),
            ask(3, "19:41:42", "Did you look at the tests?"), ask(4, "19:44:00", "did  you look at the TESTS?"),
        ];
        let slips = serde_json::to_value(compute(&history, Ok(asks), |_| true)).unwrap();
        let week = &slips["weeks"][0];
        let minutes = |kind: &str| week[kind]["minutes"].as_f64().unwrap();
        assert_eq!(slips["weeks"].as_array().map(Vec::len), Some(1));
        assert_eq!((week["project"].as_str(), week["week_of"].as_str()), (Some("this project"), Some("2026-11-23")));
        assert_eq!(week["override_proved_wrong"]["subjects"], serde_json::json!(["cas-c454"]));
        assert!((minutes("override_proved_wrong") - (2.0 + 13.0 / 60.0)).abs() < 1e-9);
        assert_eq!(week["rejected_after_merge"]["subjects"], serde_json::json!(["cas-28f7", "cas-28f7"]));
        assert!((minutes("rejected_after_merge") - (4.0 + 30.0 + 46.0 / 60.0)).abs() < 1e-9);
        assert_eq!(week["repeated_operator_ask"]["subjects"], serde_json::json!(["ask #4"]));
        assert!((minutes("repeated_operator_ask") - (2.0 + 18.0 / 60.0)).abs() < 1e-9);
        let unread = compute(&history, Err(anyhow::anyhow!("no table")), |_| true);
        assert_eq!(unread.operator_asks_unread.as_deref(), Some("no table"));
    }
}
