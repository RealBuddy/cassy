# Supervisor wakes per day, before and after "status stops waking agents"

Read-only measurement spike. Source: each project's `.cas/cas.db` on soundwave and on prowl (over `ssh`, opened `mode=ro`), plus `~/.cas/logs/factory/*/daemon-trace.log`. Cassy at `7ea454b3fe`. No product code was changed.

## Answer

- **The first 24 hours met both targets on one scope only: soundwave's Cassy source project.** Pushed wakes fell 462 to 327 a day (target at most 360) and the no-op share fell 35.3% to 22.6% (target at least 10 points down).
- **Nothing else met them.** Soundwave across all five projects stayed at 537 wakes a day and gained 4.3 points. Prowl got worse on both: 153 to 367 wakes a day, no-op share 30.1% to 44.4%.
- **The no-op gain did not last.** From Dec 2 on, soundwave's Cassy project is back at 47.3% no-op on pushed wakes, 12 points above the 35.3% before-window figure.
- **Causality is unproven.** The release carried a second wake change and workload moved; details under Caveats. Do not read the soundwave first-day drop as the effect of the change alone.
- **The idle-factory wake from v4.72.0 has fired once so far.** That is too little to give a rate. Section below.

## Definitions

- **Release.** cas-1a8e first ships in `v4.64.0` (tagged Nov 30 at 8:58 AM ET). `v4.63.0` has neither `delivery_classification.rs` nor `DeliveryClass::State` (checked with `git ls-tree` and `git grep`).
- **Install instant.** The first daemon hot-upgrade from 4.63.0 to 4.64.0 in `daemon-trace.log`, not the binary mtime. Soundwave: Nov 30 at 8:59:36 AM ET. Prowl: Nov 30 at 9:00:49 AM ET.
- **Windows.** Before is the 24 hours ending at install, after is the 24 hours starting at install, each machine on its own instant. Persistence window: Dec 1 at 7:00 PM ET to Dec 4 at 8:36 AM ET (61 h 36 min, 2.567 days), which ends just before v4.72.0 reached soundwave.
- **Wake.** One supervisor model turn: a `quality_events` row with `kind='turn'`, `origin='local'`, `project_id=''` whose `actor` is a supervisor session (role `supervisor` in `agent_session_ends` or `agents`; zero turns were unmapped on either machine).
- **Pushed wake.** A wake whose `woken_by` is not `operator` or `terminal`: Cassy or a peer started the turn. This is the number the target is read against, because an operator-typed turn is not a wake.
- **No-op.** The turn's own `no_op` flag: no successful mutating action in the turn (`quality_turns.rs`).
- **Baseline of about 420 a day** in the design brief counted nudge-minutes, not turns, and its project scope is not recoverable. This report therefore shows the Cassy project alone and every project on the machine.

## Acceptance table

Wake means pushed wake. Both windows are exactly 24 hours, so counts are per day.

| Machine and scope | Wakes/day before | Wakes/day after | At most 360 | No-op before | No-op after | Change | At least 10 pts down |
| --- | --- | --- | --- | --- | --- | --- | --- |
| soundwave, Cassy project | 462 | 327 | Met | 35.3% | 22.6% | −12.7 pts | Met |
| soundwave, all five projects | 537 | 537 | Not met | 37.6% | 33.3% | −4.3 pts | Not met |
| prowl, all projects | 153 | 367 | Not met | 30.1% | 44.4% | +14.3 pts | Not met |
| prowl, Cassy project | 135 | 240 | Met | 28.1% | 37.9% | +9.8 pts | Not met |

Notes on reading it:

- Prowl was already under 360 before, so that target never constrained it. It crossed 360 only machine-wide, and only because the Gabber Studio project went from 19 to 150 turns.
- Soundwave's five projects are `cassy`, `abundant-mines`, `domdms`, `pulse-card` and `gabber-studio`. Prowl has data in `cassy` and `gabber-studio` only.
- Against all supervisor turns, including operator-typed ones, soundwave's Cassy project is 525 to 383 a day (31.0% to 19.8% no-op, −11.2 pts), so it misses the 360 target on that reading and meets the 10-point one.

All supervisor turns:

| Machine and scope | Turns/day before | after | No-op before | after |
| --- | --- | --- | --- | --- |
| soundwave, Cassy project | 525 | 383 | 31.0% | 19.8% |
| soundwave, all five projects | 663 | 704 | 30.6% | 25.7% |
| prowl, all projects | 163 | 404 | 28.2% | 40.3% |
| prowl, Cassy project | 144 | 254 | 26.4% | 35.8% |

## Did it last

Persistence window, same definitions, divided by 2.567 days.

| Machine and scope | All turns/day | Pushed wakes/day | No-op, all | No-op, pushed |
| --- | --- | --- | --- | --- |
| soundwave, Cassy project | 148 (379) | 100 (256) | 31.9% | 47.3% |
| soundwave, all five projects | 360 (923) | 226 (581) | 27.5% | 43.7% |
| prowl, all projects | 177 (455) | 140 (359) | 28.4% | 35.9% |
| prowl, Cassy project | 8 (20) | 6 (16) | 60.0% | 75.0% |

- Wake volume fell a long way, but so did work: Cassy-project worker turns were 473 a day before and 38 a day in this window. Prowl's Cassy project has too few turns (20) to read.
- The no-op share on pushed wakes is higher than before the change on soundwave's Cassy project (47.3% against 35.3%). The first-day drop was inside the project's normal day-to-day range: all-turn no-op by ET day for Nov 20 to Nov 29 was 36.8, 41.9, 40.7, 37.6, 40.4, 32.3, 31.6, 32.8, 54.8 and 29.1 percent. After: Nov 30 22.1, Dec 1 33.7, Dec 2 19.2, Dec 3 36.3.

## Workload, and what the mix did

Soundwave, Cassy project. Tasks closed are project-wide and synced across machines, so treat the last row as a rough normalizer.

| | Before | After | Persistence window (per day) |
| --- | --- | --- | --- |
| Worker turns | 473 | 476 | 38 |
| Tasks closed | 52 | 126 | 22 |
| Pushed wakes per closed task | 8.9 | 2.6 | 4.5 |

Pushed wakes by notice kind, soundwave Cassy project, before to after: `reminder_fired` 111 to 3, `premerge_verification` 63 to 21, `release_cut_ready` 24 to 0; up: `merge_ready` 70 to 85, `task_started` 0 to 28, `supervisor_stalled` 2 to 14, `worker_stalled` 5 to 20. On prowl the largest after-window no-op sources were `supervisor_stalled` (35 wakes, 26 no-op), `task_closed` (19, 17) and `task_started` (15, 14).

Cross-check from the daemon trace, not the quality table: `delivered` lines to the Cassy project's supervisors went from 527 to 387 (−27%), matching the turn drop. In the prompt queue, 528 `supervisor_digest` rows with a delivery timestamp before were replaced by `state` rows after (829 created, 758 with a delivery timestamp).

## v4.72.0 idle-factory wake, called out separately

This is a new wake that did not exist in either window above. Nothing here is measured as a rate yet.

- **What it is.** `IdleFactoryReadyWork` (`cas-cli/src/ui/factory/director/events.rs:726`): no agent other than the supervisor is live and an unassigned, open, non-gate, not start-gated task exists. It reuses the `SupervisorStalled` relay, so the first wake comes after `stall_after_secs` (600 s, `crates/cas-factory/src/config.rs:167`) and repeats every `SUPERVISOR_STALL_REFIRE_SECS` (600 s, `events.rs:18`).
- **Ceiling.** One wake per 10 minutes per idle factory: at most 6 an hour, 144 a day, per factory that stays idle with ready work. It is skipped under a project hold, when no worker slot is free (`lifecycle.rs:347`), and while an operator question is open.
- **Installed.** Soundwave Dec 4 at 8:36:46 AM ET, prowl at 8:40:17 AM ET.
- **Observed.** One wake, in the `shopping` project on soundwave at 8:47:24 AM ET, 10 min 38 s after install, delivered in under a second. Zero in the Cassy project (workers were running) and zero on prowl, as of about 8:58 AM ET, with no second wake from `shopping` yet. Twenty minutes of data is not a rate.
- **Re-measure** later with `sqlite3 -readonly <db> "select count(*), min(created_at), max(created_at) from prompt_queue where created_at >= '2026-12-04T13:36:46' and prompt like '%no workers are running and ready work waits%'"` on each project database. Compare to the 144 a day ceiling, and read the no-op share of those turns from the `supervisor_stalled` row of `top_notice_kinds_pushed` in `measure.py`.

## Caveats

- Turn counts are model turns attributed to a supervisor session, not queue rows. The queue cross-check agrees on direction and size for soundwave.
- Windows are activity-dependent. Work moved between projects and machines between the windows (Gabber Studio on prowl went from 19 to 150 turns), so machine-wide numbers move with workload, not only with wake policy.
- The same release, `v4.64.0`, also carried cas-7a05 (routine receipts are state, one wake per approved candidate, one wake line per supervisor pane). `v4.65.0` and `v4.66.0` followed within about 11 hours. The measurement cannot separate these.
- Quality turn events cover only sessions the daemon scanned. The no-op flag is the daemon's judgement of the turn, not a human review.
- Soundwave's "after" window began 8:59 AM ET on a Monday; its "before" window was a Sunday. The weekday difference is part of the workload difference.

## Exact commands

Windows are UTC because the databases store UTC.

- Soundwave install instant, run on soundwave: `python3 -I versions.py` (Appendix B). Result: Nov 30 at 13:59:36 UTC, session `crisp-badger-46`. Prowl, run there: 14:00:49 UTC, session `watchful-cobra-39`.
- Turn counts, one process per machine, over every project database on it (a database without the quality or queue tables prints an `error` row and is skipped):

```text
python3 -I measure.py 2026-11-30T13:59:36 ~/Petrastella/*/.cas/cas.db            # soundwave
ssh prowl 'python3 -I - 2026-11-30T14:00:49 ~/Petrastella/*/.cas/cas.db' < measure.py   # prowl
```

- Trace cross-check: `python3 -I trace_delivered.py 2026-11-30T13:59:36 wild-newt-41,fair-dragon-24 ~/.cas/logs/factory/*/daemon-trace.log` (Appendix C).

The core of `measure.py` is one query per project database, joined to supervisor sessions in Python:

```sql
SELECT actor, occurred_at, payload FROM quality_events
WHERE kind='turn' AND origin='local' AND project_id='' AND occurred_at >= :from;
-- payload: json_extract(payload,'$.woken_by'), '$.notice_kind', '$.no_op'
```

## Appendix A: measure.py

```python
#!/usr/bin/env python3
"""Read-only supervisor wake / no-op measurement over a project's cas.db.

usage: python3 -I measure.py <T0 as YYYY-MM-DDTHH:MM:SS UTC> <cas.db> [<cas.db> ...]

Source of truth: quality_events rows with kind='turn', origin='local', project_id=''
(one row per supervisor/worker model turn, written by the daemon's turn accounting;
`no_op` = no successful mutating action observed in the turn). Supervisor turns are
selected by joining `actor` to agent ids whose role is 'supervisor' in
agent_session_ends (ended sessions) or agents (live sessions).
Queue cross-check: prompt_queue rows addressed to those supervisors.
"""
import json
import sqlite3
import sys
from collections import Counter, defaultdict
from datetime import datetime, timedelta

T0 = datetime.strptime(sys.argv[1], "%Y-%m-%dT%H:%M:%S")
FMT = "%Y-%m-%dT%H:%M:%S"
def iso(dt):
    return dt.strftime(FMT)

WINDOWS = {
    "before_24h": (iso(T0 - timedelta(hours=24)), iso(T0)),
    "after_24h": (iso(T0), iso(T0 + timedelta(hours=24))),
    # steady state after the v4.64..v4.66 install churn, up to just before v4.72.0 (2026-12-04T13:36:46Z)
    "steady_2d": ("2026-12-02T00:00:00", "2026-12-04T13:36:00"),
}
SERIES_FROM, SERIES_TO = "2026-11-20T05:00:00", "2026-12-04T23:59:59"  # ET days (UTC-5)


def et_day(ts19):
    return (datetime.strptime(ts19, FMT) - timedelta(hours=5)).strftime("%Y-%m-%d")


def stats(rows):
    n = len(rows)
    noop = sum(1 for r in rows if r["no_op"])
    return {"turns": n, "no_op": noop, "no_op_pct": round(100.0 * noop / n, 1) if n else None}


def measure(path):
    con = sqlite3.connect("file:%s?mode=ro" % path, uri=True)
    con.row_factory = sqlite3.Row
    sup = {}
    for r in con.execute("SELECT agent_id id, json_extract(payload,'$.name') name FROM agent_session_ends WHERE role='supervisor'"):
        sup[r["id"]] = r["name"]
    for r in con.execute("SELECT id, name FROM agents WHERE role='supervisor'"):
        sup[r["id"]] = r["name"]
    role = {}
    for r in con.execute("SELECT agent_id id, role FROM agent_session_ends"):
        role[r["id"]] = r["role"]
    for r in con.execute("SELECT id, role FROM agents"):
        role[r["id"]] = r["role"]

    lo = min(a for a, _ in WINDOWS.values())
    lo = min(lo, SERIES_FROM)
    turns = []
    unmapped = 0
    for r in con.execute(
        "SELECT id, actor, occurred_at, payload FROM quality_events "
        "WHERE kind='turn' AND origin='local' AND project_id='' AND occurred_at>=?", (lo,)
    ):
        if r["actor"] not in role:
            unmapped += 1
            continue
        if r["actor"] not in sup:
            continue
        p = json.loads(r["payload"])
        turns.append({
            "ts": r["occurred_at"][:19],
            "actor": r["actor"],
            "wb": p.get("woken_by", "unknown"),
            "nk": p.get("notice_kind") or "(none)",
            "no_op": bool(p.get("no_op")),
        })

    out = {"db": path, "supervisor_ids": len(sup), "unmapped_turns": unmapped, "windows": {}, "series": {}}
    PUSHED = lambda t: t["wb"] not in ("operator", "terminal")
    # CAS-pushed: also drop the agent's own background-task completions and session boot prompts
    CASPUSH = lambda t: PUSHED(t) and t["nk"] not in ("harness_notification", "cas_startup", "factory_startup")
    for name, (a, b) in WINDOWS.items():
        w = [t for t in turns if a <= t["ts"] < b]
        pushed = [t for t in w if PUSHED(t)]
        out["windows"][name] = {
            "range_utc": [a, b], "all": stats(w), "pushed": stats(pushed),
            "cas_pushed": stats([t for t in w if CASPUSH(t)]),
            "operator_or_terminal": stats([t for t in w if not PUSHED(t)]),
            "by_woken_by": {k: stats([t for t in w if t["wb"] == k]) for k in sorted({t["wb"] for t in w})},
            "top_notice_kinds_pushed": [
                [k, c, sum(1 for t in pushed if t["nk"] == k and t["no_op"])]
                for k, c in Counter(t["nk"] for t in pushed).most_common(14)],
        }
    by_day = defaultdict(list)
    for t in turns:
        if SERIES_FROM <= t["ts"] <= SERIES_TO:
            by_day[et_day(t["ts"])].append(t)
    for d in sorted(by_day):
        rows = by_day[d]
        out["series"][d] = {"all": stats(rows), "pushed": stats([t for t in rows if PUSHED(t)]),
                            "cas_pushed": stats([t for t in rows if CASPUSH(t)])}

    # queue cross-check: rows addressed to a supervisor (by name or the 'supervisor' alias)
    names = sorted({n for n in sup.values() if n})
    qm = ",".join("?" * (len(names) + 1))
    args = names + ["supervisor"]
    q = {}
    for name, (a, b) in WINDOWS.items():
        rows = con.execute(
            "SELECT kind, source, transport_delivered_at IS NOT NULL tr FROM prompt_queue "
            "WHERE target IN (%s) AND substr(created_at,1,19)>=? AND substr(created_at,1,19)<?" % qm, args + [a, b]).fetchall()
        tr = [r for r in rows if r["tr"]]
        q[name] = {
            "rows": len(rows), "transported": len(tr),
            "top_transported_kinds": Counter((r["kind"] or "(null:" + (r["source"] or "").split(":")[0] + ")") for r in tr).most_common(12),
        }
    out["queue"] = q
    # workload normalizers per window: worker turns, tasks closed in this project DB
    wl = {}
    for name, (a, b) in WINDOWS.items():
        wt = 0
        for r in con.execute(
            "SELECT actor FROM quality_events WHERE kind='turn' AND origin='local' AND project_id='' "
            "AND substr(occurred_at,1,19)>=? AND substr(occurred_at,1,19)<?", (a, b)):
            if role.get(r["actor"]) == "worker":
                wt += 1
        tc = con.execute(
            "SELECT count(*) FROM tasks WHERE status='closed' AND task_type!='epic' AND substr(closed_at,1,19)>=? AND substr(closed_at,1,19)<?",
            (a, b)).fetchone()[0]
        wl[name] = {"worker_turns": wt, "tasks_closed": tc}
    out["workload"] = wl
    return out


for p in sys.argv[2:]:
    try:
        print(json.dumps(measure(p)))
    except Exception as e:  # report, never hide
        print(json.dumps({"db": p, "error": repr(e)}))
```

## Appendix B: install-instant finder

```python
import json, glob, os
rows = set()
for f in glob.glob(os.path.expanduser("~/.cas/logs/factory/*/daemon-trace.log")):
    try:
        with open(f, "r", errors="replace") as fh:
            for line in fh:
                if "old_version" not in line or not line.startswith("{"):
                    continue
                try:
                    o = json.loads(line); d = json.loads(o["detail"])
                except Exception:
                    continue
                rows.add((d["at"], d["session"], d["old_version"], d["version"]))
    except OSError:
        pass
for r in sorted(rows):
    if r[0] >= "2026-11-25":
        print(*r)
```

## Appendix C: trace cross-check

```python
import re, subprocess, sys
from collections import Counter
from datetime import datetime, timedelta
# usage: trace_delivered.py <T0> <supervisor-name>[,<name>] <log> [<log>...]
F = "%Y-%m-%dT%H:%M:%S"
t0 = datetime.strptime(sys.argv[1], F)
sup = set(sys.argv[2].split(","))
wins = {"before_24h": (t0 - timedelta(hours=24), t0), "after_24h": (t0, t0 + timedelta(hours=24))}
res = {w: Counter() for w in wins}
rx = re.compile(r'source=(\S+(?: [^ ]+)*?) target_agent=(\S+)')
for log in sys.argv[3:]:
    p = subprocess.Popen(["grep", "-a", 'stage="delivered"', log], stdout=subprocess.PIPE, text=True, errors="replace")
    for line in p.stdout:
        try:
            t = datetime.strptime(line[:19], F)
        except ValueError:
            continue
        m = rx.search(line)
        if not m or m.group(2) not in sup:
            continue
        for w, (a, b) in wins.items():
            if a <= t < b:
                head = m.group(1).split(":")[0]
                res[w]["commander" if head.startswith("commander") else head] += 1
for w in wins:
    print(w, sum(res[w].values()), dict(res[w].most_common(12)))
```
