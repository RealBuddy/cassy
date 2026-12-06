//! Sensor health: every measurement the report relies on, classified once.
//! OK means it measured something; EMPTY means zero samples in the window (so a
//! zero is not a finding); BROKEN means the input is missing, unattributable or
//! impossible, so the number beside it cannot be trusted.
use std::fmt::Write;

use serde::Serialize;

use super::sensors::Sensors;
use super::{LedgerReport, Measure};

/// Longest duration a single sample may report before it is a sensor fault.
const IMPOSSIBLE_MINUTES: f64 = 7.0 * 24.0 * 60.0;

/// Epics legitimately run for weeks, so the one-week bound does not judge them.
const EPIC_DURATION_CHECK: &str = "task_duration:epic";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Health {
    Ok,
    Empty,
    Broken,
}

impl Health {
    fn label(self) -> &'static str {
        match self {
            Health::Ok => "OK",
            Health::Empty => "EMPTY",
            Health::Broken => "BROKEN",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct SensorHealth {
    pub sensor: &'static str,
    pub state: Health,
    pub reason: String,
}

fn row(sensor: &'static str, state: Health, reason: impl Into<String>) -> SensorHealth {
    SensorHealth { sensor, state, reason: reason.into() }
}

fn parks(sensors: &Sensors) -> SensorHealth {
    match &sensors.park_to_train_merge {
        Measure::Unknown { unknown } if unknown.contains("no retained first parks") => row("park_to_train_merge", Health::Empty, unknown.clone()),
        Measure::Unknown { unknown } => row("park_to_train_merge", Health::Broken, unknown.clone()),
        Measure::Known(p) if p.first_parks == 0 => row("park_to_train_merge", Health::Empty, "no first parks in the window"),
        Measure::Known(p) if p.merged == 0 => row("park_to_train_merge", Health::Broken, format!("0 of {} first parks merged", p.first_parks)),
        Measure::Known(p) => row("park_to_train_merge", Health::Ok, format!("{} of {} first parks merged", p.merged, p.first_parks)),
    }
}

pub(super) fn assess(report: &LedgerReport) -> Vec<SensorHealth> {
    let mut rows = vec![parks(&report.sensors)];

    let t = &report.turns;
    rows.push(if t.wakes == 0 {
        row("turn_usage", Health::Empty, "no model turns in the window")
    } else if t.missing_tokens > 0 || t.missing_minutes > 0 {
        row("turn_usage", Health::Broken, format!("{} turn(s) without tokens, {} without minutes", t.missing_tokens, t.missing_minutes))
    } else {
        row("turn_usage", Health::Ok, format!("{} turns measured", t.wakes))
    });

    let unknown_wakes: usize = report.wake_classification_missing_inputs.values().sum();
    rows.push(if unknown_wakes == 0 {
        row("wake_classification", Health::Ok, "every wake has a notice kind")
    } else {
        row(
            "wake_classification",
            Health::Broken,
            format!(
                "{unknown_wakes} wake(s) without a notice kind ({})",
                report.wake_classification_missing_inputs.iter().map(|(why, n)| format!("{why} {n}")).collect::<Vec<_>>().join(", ")
            ),
        )
    });

    let c = &report.spend_coverage;
    rows.push(if c.turns == 0 {
        row("turn_spend", Health::Empty, "no model turns in the window")
    } else if c.with_model == 0 {
        row("turn_spend", Health::Empty, format!("0 of {} turns carry model, effort or harness; turns recorded before the producer stored them cannot be split", c.turns))
    } else {
        row("turn_spend", Health::Ok, format!("{} of {} turns carry model identity, {} carry a task", c.with_model, c.turns, c.with_task))
    });

    for scorer in &report.scorers {
        if let Some(why) = &scorer.unavailable {
            rows.push(row(scorer.name, Health::Broken, why.clone()));
        } else if scorer.scored == 0 {
            rows.push(row(scorer.name, Health::Empty, "0 subjects scored in the window"));
        } else {
            rows.push(row(scorer.name, Health::Ok, format!("{} scored, {} hit(s)", scorer.scored, scorer.hits.len())));
        }
    }

    rows.push(if report.features.is_empty() {
        row("feature_feedback", Health::Empty, format!("no feedback rows with known scope ({} unscoped excluded)", report.excluded_unscoped_measurements))
    } else {
        row("feature_feedback", Health::Ok, format!("{} feature(s) with verdicts", report.features.len()))
    });

    let impossible: Vec<String> = report
        .check_cohorts
        .iter()
        .filter(|c| c.check_id != EPIC_DURATION_CHECK)
        .filter_map(|c| {
            let longest = c.row.max_minutes.filter(|m| *m > IMPOSSIBLE_MINUTES)?;
            Some(format!("{} {}: one sample of {longest:.0} min", c.project, c.check_id))
        })
        .collect();
    rows.push(if impossible.is_empty() {
        row("durations", Health::Ok, "no non-epic sample longer than a week")
    } else {
        row("durations", Health::Broken, format!("{} (over a week)", impossible.join("; ")))
    });
    rows
}

/// Anything that is not OK, then the OK rows, one line each.
pub(super) fn render(out: &mut String, health: &[SensorHealth]) {
    let bad = health.iter().filter(|h| h.state != Health::Ok).count();
    let _ = writeln!(out, "\nSensor health: {bad} of {} need attention", health.len());
    for state in [Health::Broken, Health::Empty, Health::Ok] {
        for h in health.iter().filter(|h| h.state == state) {
            let _ = writeln!(out, "  {:<6} {}: {}", state.label(), h.sensor, h.reason);
        }
    }
}
