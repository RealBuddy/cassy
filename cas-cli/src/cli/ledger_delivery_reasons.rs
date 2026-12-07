//! cas-94da: the minutes each recorded delivery reason held a delivery.
//! A reason holds a delivery from its row until the same task's next row, so
//! the median per reason names where the park-to-landed minutes went.
use std::collections::BTreeMap;
use std::fmt::Write;

use anyhow::Result;
use rusqlite::Connection;
use serde::Serialize;

use super::{Distribution, Measure, Span};

#[derive(Serialize)]
pub(super) struct DeliveryReasons {
    by_reason: BTreeMap<String, ReasonMinutes>,
    /// Worker-delivery transitions in the window with no reason row beside
    /// them. The delivery store writes both together, so this stays zero.
    unnamed_transitions: usize,
}

#[derive(Serialize)]
struct ReasonMinutes {
    /// Reasons that began in the window and were followed by another row.
    minutes: Distribution,
    /// Reasons that began in the window and still hold at its end.
    open: usize,
}

pub(super) fn build(db: &Connection, (since, until): Span) -> Result<DeliveryReasons> {
    let rows: Vec<_> = cas_store::delivery_reasons_since(db, since)?
        .into_iter()
        .filter(|row| row.at < until)
        .collect();
    let mut by_reason = BTreeMap::<String, (Vec<f64>, usize)>::new();
    for span in cas_store::reason_spans(&rows) {
        let entry = by_reason.entry(span.reason.clone()).or_default();
        match span.minutes() {
            Some(minutes) => entry.0.push(minutes),
            None => entry.1 += 1,
        }
    }
    Ok(DeliveryReasons {
        by_reason: by_reason
            .into_iter()
            .map(|(reason, (minutes, open))| {
                (reason, ReasonMinutes { minutes: Distribution::from(minutes), open })
            })
            .collect(),
        unnamed_transitions: cas_store::unnamed_delivery_transitions(db, since, until)?,
    })
}

pub(super) fn render(out: &mut String, value: &Measure<DeliveryReasons>) {
    let Measure::Known(reasons) = value else {
        let _ = writeln!(out, "  Delivery reasons (minutes held): {}", value.render(|_| String::new()));
        return;
    };
    let number = |minutes: Option<f64>| minutes.map_or_else(|| "—".into(), |n| format!("{n:.1}"));
    let _ = writeln!(
        out,
        "  Delivery reasons (minutes held): {} transitions without a reason",
        reasons.unnamed_transitions
    );
    let _ = writeln!(
        out,
        "    {:<24} {:>7} {:>7} {:>7} {:>6}",
        "Reason", "Median", "P90", "Samples", "Open"
    );
    for (reason, row) in &reasons.by_reason {
        let _ = writeln!(
            out,
            "    {reason:<24} {:>7} {:>7} {:>7} {:>6}",
            number(row.minutes.median),
            number(row.minutes.p90),
            row.minutes.samples,
            row.open
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cas_store::{DeliveryReason, record_delivery_reason_with_conn};
    use chrono::{Duration, Utc};

    #[test]
    fn the_scorecard_names_the_median_minutes_of_each_reason() {
        let db = Connection::open_in_memory().unwrap();
        use DeliveryReason::{AwaitingMergeOwner, Landed, Parked};
        let start = Utc::now() - Duration::hours(3);
        let held = || DeliveryReason::held("G-178");
        let deliveries = [
            ("cas-a", vec![(0, Parked), (1, held()), (11, AwaitingMergeOwner), (41, Landed)]),
            ("cas-b", vec![(0, Parked), (1, held()), (31, AwaitingMergeOwner), (33, Landed)]),
            ("cas-c", vec![(100, Parked)]),
        ];
        for (task, steps) in deliveries {
            for (minutes, reason) in steps {
                record_delivery_reason_with_conn(
                    &db, task, &reason, None, "test", start + Duration::minutes(minutes),
                )
                .unwrap();
            }
        }
        let window = (start - Duration::minutes(1), start + Duration::minutes(120));
        let reasons = build(&db, window).unwrap();
        assert_eq!(reasons.by_reason["held:G-178"].minutes.median, Some(20.0));
        assert_eq!(reasons.by_reason["awaiting_merge_owner"].minutes.median, Some(16.0));
        assert_eq!(reasons.by_reason["parked"].open, 1);
        assert!(!reasons.by_reason.contains_key("landed"));
        assert_eq!(reasons.unnamed_transitions, 0);
    }
}
