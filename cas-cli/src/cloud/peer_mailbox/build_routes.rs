//! cas-58bd: a routed build ask carries its route key, so a receiver that
//! cannot staff the task refuses back mechanically and its sender settles the
//! route (re-route or local), instead of a chat promise that dies with a session.
use super::*;

pub(crate) const ASK: &str = "CAS_BUILD_ROUTE_V1 ";
const REFUSED: &str = "CAS_BUILD_ROUTE_REFUSED_V1 ";

#[derive(Serialize, Deserialize)]
struct RouteTag {
    key: String,
    task: String,
}

/// The first body line of a routed ask.
pub(crate) fn ask_tag(key: &str, task: &str) -> String {
    format!("{ASK}{}", serde_json::json!({ "key": key, "task": task }))
}

pub(crate) fn ingest(
    root: &Path,
    session: &str,
    recipient: &crate::types::Agent,
    message: &ClaimedPeerMessage,
) -> Result<Option<PeerAckOutcome>, String> {
    let (_, body) = split_message_intent(&message.body);
    let first = body.lines().next().unwrap_or_default();
    if let Some(json) = first.strip_prefix(REFUSED) {
        let Ok(route) = serde_json::from_str::<RouteTag>(json) else { return Ok(Some(PeerAckOutcome::Rejected)) };
        if message.scope != PeerScope::Project
            || crate::cloud::resolve_canonical_id(root).as_deref() != Some(message.project_id.as_str())
        {
            return Ok(Some(PeerAckOutcome::Rejected));
        }
        let refused_by = Some((message.sender_agent_id.as_str(), message.in_reply_to.as_deref()));
        return if crate::factory_build_routing::reclaim(root, session, &route.key, refused_by)? {
            Ok(Some(PeerAckOutcome::Delivered))
        } else {
            Err("project is held; the build-route refusal settles after release".into())
        };
    }
    let Some(json) = first.strip_prefix(ASK) else { return Ok(None) };
    let Ok(route) = serde_json::from_str::<RouteTag>(json) else { return Ok(None) };
    let tasks = crate::store::open_task_store_local(root).map_err(|error| error.to_string())?;
    match tasks.get(&route.task) {
        Ok(_) => Ok(None),
        Err(crate::store::StoreError::TaskNotFound(_) | crate::store::StoreError::NotFound(_)) => {
            let refusal = PeerSend {
                project_id: message.project_id.clone(),
                sender_agent_id: recipient.id.clone(),
                recipient_agent_id: message.sender_agent_id.clone(),
                body: attach_message_intent(
                    &format!("{REFUSED}{json}\nBuild task {} is not in this store yet, so it cannot be staffed here.", route.task),
                    Some("status"),
                    false,
                )?,
                summary: Some(format!("Build route refused: {} not synced here", route.task)),
                in_reply_to: Some(message.id.clone()),
                dedupe_key: format!("build-route-refusal:{}", message.id),
                scope: PeerScope::Project,
                recipient_project_id: None,
            };
            outbox::enqueue_notice(root, refusal, &format!("{}@{}", message.sender_name, message.sender_machine()))?;
            Ok(Some(PeerAckOutcome::Rejected))
        }
        Err(error) => Err(error.to_string()),
    }
}
