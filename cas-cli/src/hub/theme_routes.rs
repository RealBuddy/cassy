use super::*;
use crate::theme::store::{Author, Intent, RevertTo, ThemeChoice, ThemeState, ThemeStore};
use crate::theme::{Refusal, RefusalCode};
use super::super::visual_pages::{PageContentSecurityPolicy, scene_csp};

/// A manual change from Commander: exactly one field.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ThemeWrite {
    /// Apply a built-in colourway.
    colourway: Option<String>,
    /// Re-apply a history entry.
    history_id: Option<String>,
    /// Let supervisors theme Commander to their mood.
    mood_themes: Option<bool>,
    /// `true`: hand the theme back to supervisors.
    hand_back: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ThemeRevert {
    #[serde(default)]
    to: RevertTo,
}

fn store<R: SessionReadModel>(
    state: &HubState<R>,
    action: HubAction,
    method: &str,
    uri: &str,
    headers: &HeaderMap,
) -> Result<ThemeStore, Response> {
    if let Err(error) = authorize(state, action, Scope::MachineRead, headers, method, uri) {
        return Err(with_cors(unauthorized_for(&error), headers));
    }
    let Some(auth) = &state.auth else {
        return Err(with_cors(StatusCode::SERVICE_UNAVAILABLE.into_response(), headers));
    };
    Ok(ThemeStore::new(auth.root()))
}

fn written<R: SessionReadModel>(
    state: &HubState<R>,
    result: Result<ThemeState, Refusal>,
    headers: &HeaderMap,
) -> Response {
    let response = match result {
        Ok(theme) => {
            state.events.theme_changed(theme.revision, theme.set_at);
            Json(theme).into_response()
        }
        Err(refusal) => {
            let status = match refusal.code {
                RefusalCode::HubStateUnwritable => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::UNPROCESSABLE_ENTITY,
            };
            (status, Json(refusal)).into_response()
        }
    };
    with_cors(response, headers)
}

pub(super) async fn read<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    headers: HeaderMap,
) -> Response {
    let store = match store(&state, HubAction::MachineRead, "GET", "/v1/theme", &headers) {
        Ok(store) => store,
        Err(response) => return response,
    };
    match store.read() {
        Ok(theme) => with_cors(Json(theme).into_response(), &headers),
        Err(error) => internal_error(error),
    }
}

pub(super) async fn image<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let store = match store(&state, HubAction::MachineRead, "GET", &format!("/v1/theme/image/{id}"), &headers) {
        Ok(store) => store,
        Err(response) => return response,
    };
    let named = id.len() == 16 && id.bytes().all(|byte| byte.is_ascii_hexdigit());
    let kept = named.then(|| std::fs::read(store.dir().join("images").join(&id)).ok()).flatten();
    let Some((bytes, media_type)) = kept.and_then(|bytes| crate::theme::css::still_image(&bytes).ok().map(|media_type| (bytes, media_type))) else {
        return with_cors(generic_not_found(), &headers);
    };
    let mut response = with_cors(bytes.into_response(), &headers);
    response.headers_mut().insert("content-type", HeaderValue::from_static(media_type));
    response.headers_mut().insert("cache-control", HeaderValue::from_static("private, max-age=31536000, immutable"));
    response
}

/// Mint a ticket for the scene of theme `id`, which Commander puts in an
/// iframe: a frame can't send DPoP, so the ticket in the path is the
/// capability, bound to the minting device and its Commander origin.
pub(super) async fn scene_ticket<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let uri = format!("/v1/theme/scene/{id}");
    let context = match authorize(&state, HubAction::MachineRead, Scope::MachineRead, &headers, "POST", &uri) {
        Ok(Some(context)) => context,
        // A scene needs a paired device's live context to recheck per fetch.
        Ok(None) => return with_cors(unauthorized(), &headers),
        Err(error) => return with_cors(unauthorized_for(&error), &headers),
    };
    let Some(auth) = &state.auth else {
        return with_cors(StatusCode::SERVICE_UNAVAILABLE.into_response(), &headers);
    };
    if ThemeStore::new(auth.root()).scene(&id).is_none() {
        return with_cors(generic_not_found(), &headers);
    }
    let (ticket, expires) = state.scenes.issue("scene", &id, &context, Instant::now());
    let expires_at = chrono::Utc::now() + chrono::Duration::from_std(expires.saturating_duration_since(Instant::now())).unwrap_or_default();
    let mut response = with_cors(
        Json(serde_json::json!({"url": format!("/v1/scenes/{ticket}/{id}"), "expires_at": expires_at.to_rfc3339()})).into_response(),
        &headers,
    );
    response.headers_mut().insert("cache-control", HeaderValue::from_static("no-store"));
    response
}

/// A theme's scene, under the visual-reply sandbox with script allowed
/// ([`scene_csp`]), framed only by the
/// minting device's Commander origin. The minting device is rechecked on
/// every fetch, so revoking it closes the scene.
pub(super) async fn scene<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    Path((ticket, id)): Path<(String, String)>,
) -> Response {
    let Some(held) = state.scenes.resolve(&ticket, Instant::now()).filter(|held| held.page == id) else {
        return generic_not_found();
    };
    let Some(auth) = &state.auth else {
        return generic_not_found();
    };
    if !held.context.has(Scope::MachineRead) || auth.ensure_active_context(&held.context, chrono::Utc::now()).is_err() {
        return generic_not_found();
    }
    let Ok(policy) = HeaderValue::from_str(&scene_csp(&held.context.controller_origin)) else {
        return generic_not_found();
    };
    let Some(html) = ThemeStore::new(auth.root()).scene(&id) else {
        return generic_not_found();
    };
    let mut response = html.into_response();
    let headers = response.headers_mut();
    headers.insert("content-type", HeaderValue::from_static("text/html; charset=utf-8"));
    headers.insert("content-disposition", HeaderValue::from_static("inline"));
    headers.insert("cache-control", HeaderValue::from_static("no-store"));
    response.extensions_mut().insert(PageContentSecurityPolicy(policy));
    response
}

pub(super) async fn write<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    headers: HeaderMap,
    Json(request): Json<ThemeWrite>,
) -> Response {
    let store = match store(&state, HubAction::Mutation, "PUT", "/v1/theme", &headers) {
        Ok(store) => store,
        Err(response) => return response,
    };
    let now = chrono::Utc::now();
    let result = match request {
        ThemeWrite { colourway: Some(key), history_id: None, mood_themes: None, hand_back: None } => {
            store.set(ThemeChoice::Colourway(key), Author::operator(), Intent::Manual, now)
        }
        ThemeWrite { colourway: None, history_id: Some(id), mood_themes: None, hand_back: None } => {
            store.set_from_history(&id, Author::operator(), Intent::Manual, now)
        }
        ThemeWrite { colourway: None, history_id: None, mood_themes: Some(enabled), hand_back: None } => {
            store.set_mood_themes(enabled)
        }
        ThemeWrite { colourway: None, history_id: None, mood_themes: None, hand_back: Some(true) } => store.hand_back(),
        _ => Err(Refusal::new(
            RefusalCode::OutOfBounds,
            "send exactly one of colourway, history_id, mood_themes or hand_back: true",
        )),
    };
    written(&state, result, &headers)
}

pub(super) async fn revert<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    headers: HeaderMap,
    Json(request): Json<ThemeRevert>,
) -> Response {
    let store = match store(&state, HubAction::Mutation, "POST", "/v1/theme/revert", &headers) {
        Ok(store) => store,
        Err(response) => return response,
    };
    written(&state, store.revert(request.to, Author::operator(), chrono::Utc::now()), &headers)
}

/// Announces theme writes made outside this process, such as an agent's
/// `theme set`, by watching `<hub_root>/theme/`. Keep the watcher alive for
/// as long as the hub serves.
pub fn watch_theme(hub_root: &std::path::Path, events: MachineEventBus) -> anyhow::Result<notify::RecommendedWatcher> {
    use notify::Watcher;
    let store = ThemeStore::new(hub_root);
    std::fs::create_dir_all(store.dir())?;
    let dir = store.dir().to_path_buf();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if event.is_err() {
            return;
        }
        if let Ok(theme) = store.read() {
            events.theme_changed(theme.revision, theme.set_at);
        }
    })?;
    watcher.watch(&dir, notify::RecursiveMode::NonRecursive)?;
    Ok(watcher)
}
