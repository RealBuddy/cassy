use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use anyhow::Result;
use rusqlite::Connection;
use serde::Serialize;

use super::{Distribution, Measure, Span, Time, minutes, parse_time, sensors};

const STAGES: [&str; 8] = [
    "lane_ci",
    "verifier_dispatch",
    "verifier_review",
    "pr_open",
    "enqueue",
    "queue_wait",
    "queue_run",
    "land",
];

#[derive(Serialize)]
pub(super) struct DeliveryWaterfall {
    deliveries: Vec<Delivery>,
    stages: BTreeMap<&'static str, Stage>,
    pr_capture_minutes: f64,
    actions_capture_minutes: f64,
}

#[derive(Serialize)]
struct Stage {
    minutes: Distribution,
    missing: usize,
}

#[derive(Serialize)]
struct Delivery {
    pr: u64,
    task: Option<String>,
    branch: String,
    head: String,
    first_park: Option<Time>,
    final_park: Option<Time>,
    park_count: Option<usize>,
    lane_run: Option<u64>,
    lane_created: Option<Time>,
    lane_green: Option<Time>,
    verifier_dispatch: Option<String>,
    verifier_requested: Option<Time>,
    verifier_claimed: Option<Time>,
    verdict_written: Option<Time>,
    verdict_recorded: Option<Time>,
    pr_opened: Time,
    first_enqueue: Option<Time>,
    last_enqueue: Option<Time>,
    enqueue_count: Option<usize>,
    queue_run: Option<u64>,
    queue_created: Option<Time>,
    queue_finished: Option<Time>,
    merged: Time,
    park_to_main_minutes: Option<f64>,
    phase_minutes: BTreeMap<&'static str, Option<f64>>,
}

fn capture_minutes(mut spans: Vec<Span>, (from, to): Span) -> f64 {
    spans.sort();
    let mut end = from;
    let mut total = 0.0;
    for (start, next) in spans {
        let start = start.max(end);
        let next = next.min(to);
        if start < next {
            total += minutes((start, next));
            end = next;
        }
    }
    total
}

#[derive(Default)]
struct Review {
    id: Option<String>,
    requested: Option<Time>,
    claimed: Option<Time>,
    written: Option<Time>,
    recorded: Option<Time>,
}

fn review(db: &Connection, task: &str, head: &str, (park, opened): Span) -> Result<Review> {
    let mut stmt = db.prepare(
        "SELECT d.id,d.requested_at,h.bound_at,h.consumed_at,d.resolved_at
         FROM verification_dispatches d
         LEFT JOIN verification_handoffs h ON h.capability_id=d.capability_id
         LEFT JOIN delivery_cycles c ON c.cycle_id=d.receipt_id
         LEFT JOIN worker_completion_receipts r ON r.id=d.receipt_id
         WHERE d.task_id=?1 AND d.state='resolved'
           AND julianday(d.requested_at)>=julianday(?3) AND julianday(d.resolved_at)<=julianday(?4)
           AND (c.cycle_id IS NULL OR EXISTS (SELECT 1 FROM json_each(c.anchors) WHERE value=?2))
           AND (r.id IS NULL OR r.commit_sha=?2)
           AND EXISTS (SELECT 1 FROM verifications v WHERE v.dispatch_id=d.id AND v.status='approved')
         ORDER BY julianday(d.requested_at) DESC,d.id DESC LIMIT 1",
    )?;
    let mut rows = stmt.query((task, head, park.to_rfc3339(), opened.to_rfc3339()))?;
    let Some(row) = rows.next()? else {
        return Ok(Review::default());
    };
    let at = |column: usize| -> Result<Option<Time>> {
        Ok(row
            .get::<_, Option<String>>(column)?
            .as_deref()
            .and_then(parse_time))
    };
    Ok(Review {
        id: Some(row.get(0)?),
        requested: at(1)?,
        claimed: at(2)?,
        written: at(3)?,
        recorded: at(4)?,
    })
}

fn identify(db: &Connection, pull: &sensors::PullTiming) -> Result<Option<String>> {
    let mut stmt = db.prepare(
        "SELECT id FROM tasks WHERE json_extract(deliverables,'$.delivery_pr_number')=?1
         UNION SELECT task_id FROM observed_delivery_merges
           WHERE source_branch=?2 AND source_commit_sha=?3 AND target_branch='main'
         UNION SELECT task_id FROM worker_completion_receipts
           WHERE source_branch=?2 AND commit_sha=?3 AND target_branch='main'
         UNION SELECT task_id FROM delivery_cycles c JOIN tasks t ON t.id=c.task_id
           WHERE (t.branch=?2 OR t.branch IS NULL)
             AND EXISTS (SELECT 1 FROM json_each(c.anchors) WHERE value=?3)",
    )?;
    let tasks = stmt
        .query_map(
            (i64::try_from(pull.number)?, &pull.branch, &pull.head),
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<BTreeSet<String>>>()?;
    Ok((tasks.len() == 1)
        .then(|| tasks.into_iter().next())
        .flatten())
}

pub(super) fn build(root: &Path, db: &Connection, window: Span) -> Result<DeliveryWaterfall> {
    let capture = sensors::recorded_deliveries(root, window.0, window.1)?;
    let fallback_parks: BTreeMap<_, _> = sensors::parks(db)?
        .into_iter()
        .map(|park| (park.task_id, park.parked_at))
        .collect();
    let mut park_stmt = db.prepare(
        "SELECT created_at FROM events WHERE event_type='task_blocked' AND entity_id=?1
         AND summary LIKE 'Task awaiting merge%'",
    )?;
    let mut deliveries = Vec::new();
    for pull in capture.pulls {
        let task = identify(db, &pull)?;
        let mut parks = BTreeSet::new();
        if let Some(task) = task.as_deref() {
            for row in park_stmt.query_map([task], |row| row.get::<_, String>(0))? {
                if let Some(at) = parse_time(&row?).filter(|at| *at <= pull.merged) {
                    parks.insert(at);
                }
            }
            if parks.is_empty()
                && let Some(&at) = fallback_parks.get(task).filter(|at| **at <= pull.merged)
            {
                parks.insert(at);
            }
        }
        let first_park = parks.first().copied();
        let final_park = parks.range(..=pull.opened).next_back().copied();
        let review = match (task.as_deref(), final_park) {
            (Some(task), Some(park)) => review(db, task, &pull.head, (park, pull.opened))?,
            _ => Review::default(),
        };
        let lane = capture
            .workflows
            .iter()
            .filter(|run| {
                run.success
                    && run.event == "push"
                    && run.path == ".github/workflows/lane.yml"
                    && run.branch == pull.branch
                    && run.head == pull.head
                    && run
                        .finished
                        .is_some_and(|at| run.created <= at && at <= pull.opened)
            })
            .max_by_key(|run| (run.finished, run.id));
        let entries = match pull.enqueued {
            Measure::Known(rows) => Some(
                rows.into_iter()
                    .filter(|at| pull.opened <= *at && *at <= pull.merged)
                    .collect::<BTreeSet<_>>(),
            ),
            Measure::Unknown { .. } => None,
        };
        let first_enqueue = entries.as_ref().and_then(|rows| rows.first().copied());
        let last_enqueue = entries.as_ref().and_then(|rows| rows.last().copied());
        let queue_prefix = format!("gh-readonly-queue/main/pr-{}-", pull.number);
        let queue = capture
            .workflows
            .iter()
            .filter(|run| {
                run.success
                    && run.event == "merge_group"
                    && run.branch.starts_with(&queue_prefix)
                    && matches!(
                        run.path.as_str(),
                        ".github/workflows/full-validation.yml" | ".github/workflows/ci.yml"
                    )
                    && run.created >= last_enqueue.unwrap_or(pull.opened)
                    && run
                        .finished
                        .is_some_and(|at| run.created <= at && at <= pull.merged)
            })
            .max_by_key(|run| (run.created, run.id));
        let marks = [
            lane.and_then(|run| run.finished),
            review.requested,
            review.recorded,
            Some(pull.opened),
            first_enqueue,
            queue.map(|run| run.created),
            queue.and_then(|run| run.finished),
            Some(pull.merged),
        ];
        let mut floor = final_park;
        let mut prior = final_park;
        let phase_minutes = STAGES
            .into_iter()
            .zip(marks)
            .map(|(stage, at)| {
                let end = at.map(|at| floor.map_or(at, |floor| at.max(floor)));
                let elapsed = prior.zip(end).map(minutes);
                if end.is_some() {
                    floor = end;
                }
                prior = end;
                (stage, elapsed)
            })
            .collect();
        deliveries.push(Delivery {
            pr: pull.number,
            task,
            branch: pull.branch,
            head: pull.head,
            first_park,
            final_park,
            park_count: first_park.map(|_| parks.len()),
            lane_run: lane.map(|run| run.id),
            lane_created: lane.map(|run| run.created),
            lane_green: lane.and_then(|run| run.finished),
            verifier_dispatch: review.id,
            verifier_requested: review.requested,
            verifier_claimed: review.claimed,
            verdict_written: review.written,
            verdict_recorded: review.recorded,
            pr_opened: pull.opened,
            first_enqueue,
            last_enqueue,
            enqueue_count: entries.as_ref().map(BTreeSet::len),
            queue_run: queue.map(|run| run.id),
            queue_created: queue.map(|run| run.created),
            queue_finished: queue.and_then(|run| run.finished),
            merged: pull.merged,
            park_to_main_minutes: final_park.map(|park| minutes((park, pull.merged))),
            phase_minutes,
        });
    }
    deliveries.sort_by_key(|delivery| (delivery.merged, delivery.pr));
    let stages = STAGES
        .into_iter()
        .map(|stage| {
            let values: Vec<_> = deliveries
                .iter()
                .filter_map(|delivery| delivery.phase_minutes[stage])
                .collect();
            (
                stage,
                Stage {
                    missing: deliveries.len() - values.len(),
                    minutes: Distribution::from(values),
                },
            )
        })
        .collect();
    Ok(DeliveryWaterfall {
        deliveries,
        stages,
        pr_capture_minutes: capture_minutes(capture.pull_coverage, window),
        actions_capture_minutes: capture_minutes(capture.workflow_coverage, window),
    })
}

impl DeliveryWaterfall {
    pub(super) fn queue_entries(&self) -> impl Iterator<Item = (String, Time)> + '_ {
        self.deliveries
            .iter()
            .filter_map(|row| Some((row.task.clone()?, row.first_enqueue?)))
    }

    pub(super) fn landings(&self) -> impl Iterator<Item = (String, Time)> + '_ {
        self.deliveries
            .iter()
            .filter_map(|row| Some((row.task.clone()?, row.merged)))
    }

    pub(super) fn render(&self, out: &mut String) {
        let number = |minutes: Option<f64>| {
            minutes.map_or_else(|| "—".into(), |value| format!("{value:.1}"))
        };
        let _ = writeln!(
            out,
            "  Park to main (minutes): {} merged PRs; capture coverage PR {:.1} min, Actions {:.1} min",
            self.deliveries.len(),
            self.pr_capture_minutes,
            self.actions_capture_minutes
        );
        let _ = writeln!(
            out,
            "    {:<20} {:>7} {:>7} {:>7} {:>7}",
            "Phase", "Median", "P90", "Samples", "Missing"
        );
        for phase in STAGES {
            let stage = &self.stages[phase];
            let _ = writeln!(
                out,
                "    {phase:<20} {:>7} {:>7} {:>7} {:>7}",
                number(stage.minutes.median),
                number(stage.minutes.p90),
                stage.minutes.samples,
                stage.missing
            );
        }
        let _ = writeln!(
            out,
            "    {:>7} {:<12} {:>6} {:>8} {:>8} {:>6} {:>7} {:>7} {:>7} {:>6} {:>7}",
            "PR",
            "Task",
            "Lane",
            "Dispatch",
            "Review",
            "PR",
            "Enqueue",
            "Q wait",
            "Q run",
            "Land",
            "Total"
        );
        for row in &self.deliveries {
            let _ = write!(
                out,
                "    {:>7} {:<12}",
                row.pr,
                row.task.as_deref().unwrap_or("—")
            );
            for (phase, width) in STAGES.into_iter().zip([6, 8, 8, 6, 7, 7, 7, 6]) {
                let _ = write!(out, " {:>width$}", number(row.phase_minutes[phase]));
            }
            let _ = writeln!(out, " {:>7}", number(row.park_to_main_minutes));
        }
    }
}
