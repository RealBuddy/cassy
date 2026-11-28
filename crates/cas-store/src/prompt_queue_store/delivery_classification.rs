use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryClass {
    Wake,
    State,
    Delete,
}

pub fn delivery_class(kind: &str) -> DeliveryClass {
    use DeliveryClass::*;
    match kind {
        "wake" | "ask" | "answer" | "blocker" | "secret" | "operator_commander_msg" | "notice:blocker" | "worker_status:blocked"
        | "lifecycle_relay:task_blocked" | "worker_attention:progress_stalled"
        | "supervisor_unread" | "director_ci_failed" | "notice:train_ci_red"
        | "notice:premerge_verification:rejected" | "notice:premerge_verification:supervisor_call"
        | "notice:premerge_verification:decision" | "notice:premerge_candidate_failed"
        | "premerge_candidate_ready" | "director_ready_to_merge" | "task_awaiting_merge"
        | "release_cut_ready" | "train_ready" | "capacity_wait:decision"
        | "reminder_fired:time" | "peer_message:ask" | "peer_message:answer" | "peer_message:blocker" | "peer_message:secret"
        | "agent_msg:ask" | "agent_msg:answer" | "notice:factory_binary_skew"
        | "task_assignment" | "lifecycle:reopened" | "worker_stall_nudge"
        | "supervisor_mail" | "train_main_sync:rebase" => Wake,
        "auto_clear_skipped_digest" | "lifecycle:closed" | "context_reset_notice" | "delete" => Delete,
        "merge_outcome" | "task_started" | "task_ready" | "task_closed" | "train_merge"
        | "director_liveness" | "worker_status:in_progress" | "worker_status:partial"
        | "worker_idle" | "worker_stalled" | "ack_receipt" | "batch_receipt_offer"
        | "release_closeout" | "progress_close_refused" | "supervisor_digest:quiet"
        | "delivery_stalled_notice" | "batch_close_hold" | "repeat-review-train-detached"
        | "auto_clear_done" | "supervisor-handoff" | "supervisor_boot_prompt"
        | "release_train_cut" | "train_main_sync" | "worker_boot_prompt"
        | "notice:premerge_verification:approved" | "capacity_wait"
        | "reminder_fired:event" | "peer_message:status" | "agent_msg:status"
        | "state" | "notice_digest" | "supervisor_digest" | "worker_peer_copy" => State,
        _ if kind.starts_with("merge_ready:") || kind.starts_with("cut_ready:") => Wake,
        _ => State,
    }
}

fn attribute<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

pub(super) struct Event {
    pub kind: String,
    pub boundary: Option<(String, String)>,
}

pub(super) fn event(conn: &Connection, source: &str, prompt: &str, daemon: bool) -> Result<Event> {
    let mut boundary = None;
    let kind = if prompt.contains("<cas-blocker ") {
        "notice:blocker".into()
    } else if prompt.contains("<cas-message-kind kind=\"ask\"/>") {
        "agent_msg:ask".into()
    } else if prompt.contains("<cas-message-kind kind=\"answer\"/>") {
        "agent_msg:answer".into()
    } else if daemon && prompt.starts_with("<cas-peer-message ") {
        let tag = prompt.lines().next().unwrap_or_default();
        if attribute(tag, "in_reply_to").is_some_and(|id| !id.is_empty()) {
            "peer_message:answer".into()
        } else {
            format!("peer_message:{}", attribute(tag, "kind").unwrap_or("ask"))
        }
    } else if daemon && (prompt.contains("<cas-assignment ")
        || cas_types::parse_verification_dispatch_envelope(prompt).is_some()
        || prompt.trim() == "\u{1}cas-control:context-reset\u{1}") {
        "task_assignment".into()
    } else if split_quiet_marker(prompt).0 {
        "supervisor_digest:quiet".into()
    } else if daemon && prompt.starts_with("<cas-supervisor-notice ") {
        let tag = prompt.lines().next().unwrap_or_default();
        let notice = attribute(tag, "kind").unwrap_or_default();
        let id = attribute(tag, "notification_id").and_then(|id| id.parse::<i64>().ok());
        let payload: Option<String> = if let Some(id) = id
            && table_exists(conn, "supervisor_queue")? {
            conn.query_row("SELECT payload FROM supervisor_queue WHERE id=?1", [id], |row| row.get(0)).optional()?
        } else { None };
        let payload: serde_json::Value = payload.as_deref().and_then(|json| serde_json::from_str(json).ok()).unwrap_or_default();
        let context = &payload["context"];
        if notice == "premerge_candidate_ready" {
            boundary = context["task_id"].as_str().zip(context["branch_tip"].as_str())
                .map(|(task, tip)| (task.into(), tip.into()));
        }
        match notice {
            "premerge_verification" => format!("notice:{notice}:{}", context["delivery_status"].as_str().unwrap_or("decision")),
            "premerge_candidate_ready" => notice.into(),
            "capacity_wait" if context["decision_required"] == true => "capacity_wait:decision".into(),
            "train_main_sync" if context["rebase_required"] == true => "train_main_sync:rebase".into(),
            "release_cut_ready" | "train_ready" | "capacity_wait" | "train_main_sync" => notice.into(),
            _ => format!("notice:{notice}"),
        }
    } else if daemon && let Some(id) = crate::parse_reminder_delivery_id(prompt) {
        let trigger: Option<String> = if table_exists(conn, "reminders")? {
            conn.query_row("SELECT trigger_type FROM reminders WHERE id=?1", [id], |row| row.get(0)).optional()?
        } else { None };
        format!("reminder_fired:{}", trigger.as_deref().unwrap_or("time"))
    } else if daemon && let Some(envelope) = cas_types::parse_lifecycle_envelope(prompt) {
        match envelope.transition.as_deref() {
            Some("task_blocked") => "lifecycle_relay:task_blocked".into(),
            Some("task_reopened") => "lifecycle:reopened".into(),
            Some("task_close_rejected") => "wake".into(),
            Some("task_awaiting_merge") => {
                boundary = envelope.branch_tip.map(|tip| (envelope.task_id, tip));
                "task_awaiting_merge".into()
            }
            transition => transition.unwrap_or("task_lifecycle").into(),
        }
    } else if daemon && prompt.starts_with("<worker-attention ") {
        let kind = attribute(prompt.split('>').next().unwrap_or_default(), "kind").unwrap_or_default();
        match kind {
            "worker_progress_stalled" | "progress_stalled" => "worker_attention:progress_stalled".into(),
            "supervisor_unread" => kind.into(),
            "worker_approval_pending" | "workers_died_together" | "pr_lane_failed" | "merged_close_blocked"
            | "delivery_pr_merge_timeout" | "sweep_failed" | "supervisor_stalled" => "notice:blocker".into(),
            _ => kind.into(),
        }
    } else if daemon && cas_types::parse_ci_red_run_envelope(prompt).is_some() {
        "director_ci_failed".into()
    } else if prompt.contains("<cas-worker-action kind=\"status\"") {
        if prompt.lines().any(|line| line.trim() == "status: blocked") { "worker_status:blocked".into() }
        else { "agent_msg:status".into() }
    } else if daemon && prompt.contains("<cas-director-ready>") {
        "director_ready_to_merge".into()
    } else if !daemon {
        "wake".into()
    } else {
        source.into()
    };
    Ok(Event { kind, boundary })
}

pub(super) fn table_exists(conn: &Connection, table: &str) -> Result<bool> {
    Ok(conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)", [table], |row| row.get(0))?)
}

pub(super) fn automatic_merge_pending(conn: &Connection, task: &str, head: &str) -> Result<bool> {
    if !table_exists(conn, "verification_dispatches")? || !agents_table_exists(conn)? {
        return Ok(false);
    }
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM verification_dispatches d JOIN agents a ON a.id=d.verifier_agent_id
          WHERE d.task_id=?1 AND d.state IN ('pending','claimed') AND a.status IN ('active','idle')
            AND julianday(d.deadline_at) > julianday('now')
            AND CASE WHEN json_valid(a.metadata) THEN json_extract(a.metadata,'$.automatic_premerge_dispatch')=d.id ELSE 0 END
            AND CASE WHEN json_valid(d.repository_proof) THEN
              EXISTS(SELECT 1 FROM json_each(d.repository_proof,'$.anchor_commits') WHERE value=?2) ELSE 0 END)",
        params![task, head], |row| row.get(0),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_actions_and_state_use_real_transport_and_hook_selection() {
        use crate::{SqliteSupervisorQueueStore, SupervisorQueueStore, SqliteReminderStore, ReminderStore};
        let dir = tempfile::tempdir().unwrap();
        let queue = SqlitePromptQueueStore::open(dir.path()).unwrap();
        queue.init().unwrap();
        let notices = SqliteSupervisorQueueStore::open(dir.path()).unwrap();
        notices.init().unwrap();
        let reminders = SqliteReminderStore::open(dir.path()).unwrap();
        reminders.init().unwrap();
        let time = reminders.create("supervisor", Some("supervisor"), "watchdog", crate::ReminderTriggerType::Time,
            Some(Utc::now()), None, None, 3600, None).unwrap();
        let event = reminders.create("supervisor", Some("supervisor"), "completion", crate::ReminderTriggerType::Event,
            None, Some("task_completed"), None, 3600, None).unwrap();
        let at = Utc::now().to_rfc3339();
        let mut cases = vec![
            ("worker", "a question without a kind".into(), None, DeliveryClass::Wake),
            ("worker", "question <cas-message-kind kind=\"ask\"/>".into(), None, DeliveryClass::Wake),
            ("worker", "answer <cas-message-kind kind=\"answer\"/>".into(), None, DeliveryClass::Wake),
            ("director", "<cas-blocker worker=\"w\">blocked</cas-blocker>".into(), None, DeliveryClass::Wake),
            ("director", format!("<task-lifecycle transition=\"task_blocked\" task_id=\"cas-x\" new=\"blocked\" occurrence=\"{at}\">blocked</task-lifecycle>"), None, DeliveryClass::Wake),
            ("director", "<ci-red-run branch=\"main\" head_sha=\"abc\" run_id=\"1\">red</ci-red-run>".into(), None, DeliveryClass::Wake),
            ("supervisor", crate::format_reminder_delivery(time, "watchdog", None), None, DeliveryClass::Wake),
            ("supervisor", crate::format_reminder_delivery(event, "completion", None), None, DeliveryClass::State),
            ("director", "future event".into(), None, DeliveryClass::State),
            ("worker", "status: in_progress\n<cas-worker-action kind=\"status\" worker=\"w\"></cas-worker-action>".into(), None, DeliveryClass::State),
            ("worker", "status: blocked\n<cas-worker-action kind=\"status\" worker=\"w\"></cas-worker-action>".into(), None, DeliveryClass::Wake),
            ("context_reset_notice", "reset".into(), None, DeliveryClass::Delete),
            ("director", "restart".into(), Some(("factory_binary_skew", serde_json::json!({}))), DeliveryClass::Wake),
            ("director", "capacity".into(), Some(("capacity_wait", serde_json::json!({"decision_required":true}))), DeliveryClass::Wake),
            ("director", "capacity".into(), Some(("capacity_wait", serde_json::json!({}))), DeliveryClass::State),
            ("director", "sync".into(), Some(("train_main_sync", serde_json::json!({"rebase_required":true}))), DeliveryClass::Wake),
        ];
        for (kind, class) in [
            ("ask", DeliveryClass::Wake),
            ("answer", DeliveryClass::Wake),
            ("blocker", DeliveryClass::Wake),
            ("secret", DeliveryClass::Wake),
            ("status", DeliveryClass::State),
            ("receipt", DeliveryClass::State),
            ("quiet", DeliveryClass::State),
        ] {
            cases.push(("peer:remote@box", format!(
                "<cas-peer-message v=\"1\" id=\"pm-{kind}\" from=\"remote\" from_agent=\"remote-sup\" machine=\"box\" session=\"remote-session\" repo=\"github.com/acme/widgets\" kind=\"{kind}\"/>\nPlease coordinate."
            ), None, class));
        }
        let mut wakes = Vec::new();
        let mut state = Vec::new();
        for (index, (source, mut body, notice, class)) in cases.into_iter().enumerate() {
            if let Some((kind, context)) = notice {
                let n = notices.notify("supervisor", "supervisor_notice", &serde_json::json!({"kind":kind,"context":context}).to_string(), NotificationPriority::Normal).unwrap();
                body = format!("<cas-supervisor-notice kind=\"{kind}\" notification_id=\"{n}\">\n{body}\n</cas-supervisor-notice>");
            }
            let origin = if source == "worker" { QueueOrigin::RegisteredAgent { agent_id:"w".into() } } else { QueueOrigin::Daemon };
            let id = match queue.enqueue_idempotent(source, "supervisor", &body, Some("session"), None, None, &format!("case-{index}"), Some(&origin)).unwrap() {
                EnqueueIdempotentResult::Created(id) | EnqueueIdempotentResult::AlreadyExists(id) => id,
            };
            let stored = queue.conn.lock().unwrap().query_row("SELECT kind FROM prompt_queue WHERE id=?1", [id], |row| row.get::<_, Option<String>>(0)).unwrap();
            assert_eq!(delivery_class(stored.as_deref().unwrap_or("wake")), class);
            match class { DeliveryClass::Wake => wakes.push(id), _ => state.push(id) }
        }
        for (index, status) in ["rejected", "supervisor_call", "approved", "decision"].iter().enumerate() {
            let n = notices.notify("supervisor", "supervisor_notice", &serde_json::json!({"kind":"premerge_verification","context":{"delivery_status":status,"task_id":"cas-x","branch_tip":"a".repeat(40)}}).to_string(), NotificationPriority::Normal).unwrap();
            let body = format!("<cas-supervisor-notice kind=\"premerge_verification\" notification_id=\"{n}\">\nverdict\n</cas-supervisor-notice>");
            let id = match queue.enqueue_idempotent("director", "supervisor", &body, Some("session"), None, None, &format!("verdict-{index}"), Some(&QueueOrigin::Daemon)).unwrap() {
                EnqueueIdempotentResult::Created(id) | EnqueueIdempotentResult::AlreadyExists(id) => id,
            };
            if *status == "approved" { state.push(id); } else { wakes.push(id); }
        }
        let operator = queue.enqueue_operator_message("commander", "supervisor", "operator instruction", Some("session"), None, None, false,
            None, &OperatorStamp { operator:"Operator".into(), device_id:"paired".into(), device_label:"phone".into(),
                scopes:vec!["message:send".into()], verified:true }).unwrap().id();
        wakes.push(operator);
        let mut operator_actions = Vec::new();
        for kind in ["ask", "blocker", "secret"] {
            let body = serde_json::json!({"schema_version":2,"reply_to":null,"message":"Please respond", "summary":"DEPLOY_KEY",
                "device_id":"*","kind":kind,"attachments":[]}).to_string();
            let id = queue.enqueue_urgent_with_outcome("supervisor", "operator", &body, Some("session"), None, None, false,
                Some(&QueueOrigin::RegisteredAgent { agent_id:"supervisor".into() })).unwrap().id();
            queue.stamp_operator_reply(id, kind, &[]).unwrap();
            operator_actions.push(id);
        }
        let replies = queue.peek_operator_replies("session", 100).unwrap();
        assert_eq!(replies.iter().map(|row| row.id).collect::<Vec<_>>(), operator_actions);
        assert!(replies.iter().all(|row| delivery_class(row.kind.as_deref().unwrap()) == DeliveryClass::Wake));
        assert_eq!(queue.peek_for_targets(&["supervisor"], Some("session"), 100).unwrap().iter().map(|row| row.id).collect::<Vec<_>>(), wakes);
        assert_eq!(queue.count_unseen_for_recipient("supervisor", Some("session")).unwrap(), wakes.len());
        let rows = queue.surface_for_recipient_within_budget("supervisor", Some("session"), HookDrain::Unseen, 100, 100_000).unwrap().rows;
        assert_eq!(rows.iter().map(|row| row.id).collect::<Vec<_>>(), wakes);
        assert!(queue.surface_for_recipient_within_budget("supervisor", Some("session"), HookDrain::NoticeDigest, 100, 100_000).unwrap().rows.is_empty());
        assert_eq!(queue.poll_named_for_recipient("supervisor", Some("session"), &state).unwrap().len(), state.len());
        assert_eq!(delivery_class("unknown-future-kind"), DeliveryClass::State);
    }
}
