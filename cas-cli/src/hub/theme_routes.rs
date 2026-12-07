use super::*;
use crate::theme::capture::Viewport;
use crate::theme::library::ThemeLibrary;
use crate::theme::ops::Themes;
use crate::theme::store::{Author, Intent, RevertTo, ThemeChoice, ThemeState, ThemeStore};
use crate::theme::{Refusal, RefusalCode, Role, Scheme, solve};
use base64::Engine as _;
use serde_json::json;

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
        Err(refusal) => refused(refusal),
    };
    with_cors(response, headers)
}

fn refused(refusal: Refusal) -> Response {
    let status = match refusal.code {
        RefusalCode::HubStateUnwritable => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    };
    (status, Json(refusal)).into_response()
}

const LIBRARY: &str = "/v1/theme/library";
const SWATCH_ROLES: [Role; 5] = [Role::Canvas, Role::Surface, Role::Ink, Role::Action, Role::Link];

pub(super) async fn library<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    headers: HeaderMap,
) -> Response {
    if let Err(response) = store(&state, HubAction::MachineRead, "GET", LIBRARY, &headers) {
        return response;
    }
    let result = tokio::task::spawn_blocking(|| {
        let library = Arc::new(ThemeLibrary::for_user()?);
        let mut entries = library.list()?;
        entries.sort_by_key(|entry| !entry.name.eq_ignore_ascii_case("Rose after hours"));
        Ok::<_, Refusal>((library, entries))
    }).await;
    let (library, entries) = match result {
        Ok(Ok(catalog)) => catalog,
        Ok(Err(error)) => return with_cors(refused(error), &headers),
        Err(error) => return with_cors(internal_error(error.into()), &headers),
    };
    let themes: Vec<_> = stream::iter(entries).map(|entry| {
        let library = Arc::clone(&library);
        tokio::task::spawn_blocking(move || {
            let palette = library.get(&entry.name).ok().and_then(|entry| solve(&entry.spec).ok()).map(|solved| {
                let colours = |roles: &std::collections::BTreeMap<Role, String>| SWATCH_ROLES.map(|role| roles[&role].clone());
                json!({"light": colours(&solved.theme.light), "dark": colours(&solved.theme.dark)})
            });
            json!({"name": entry.name, "description": entry.description, "palette": palette})
        })
    }).buffered(4).collect().await;
    match themes.into_iter().collect::<Result<Vec<_>, _>>() {
        Ok(themes) => with_cors(Json(json!({"themes": themes})).into_response(), &headers),
        Err(error) => with_cors(internal_error(error.into()), &headers),
    }
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum LibraryChoice {
    Preview { name: String, viewport: Viewport, scheme: Scheme },
    Apply { name: String, preview_id: String },
}

pub(super) async fn library_choice<R: SessionReadModel>(
    State(state): State<HubState<R>>,
    headers: HeaderMap,
    Json(choice): Json<LibraryChoice>,
) -> Response {
    let store = match store(&state, HubAction::Mutation, "POST", LIBRARY, &headers) {
        Ok(store) => store,
        Err(response) => return response,
    };
    let result = tokio::task::spawn_blocking(move || -> Result<_, Refusal> {
        let library = ThemeLibrary::for_user()?;
        let themes = Themes::new(store.dir().parent().expect("theme directory has a hub root"));
        let now = chrono::Utc::now();
        match choice {
            LibraryChoice::Preview { name, viewport, scheme } => {
                let preview = themes.preview_library(library.get(&name)?.spec, now)?;
                let image = preview.captures.as_ref().ok().into_iter().flatten()
                    .find(|capture| capture.viewport == viewport && capture.scheme == scheme)
                    .and_then(|capture| std::fs::read(&capture.path).ok())
                    .map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes));
                let can_apply = image.is_some() || !preview.theme.paints_freely();
                Ok((json!({"preview_id": preview.preview_id, "image": image, "can_apply": can_apply, "captures_unavailable": preview.captures.as_ref().err()}), None))
            }
            LibraryChoice::Apply { name, preview_id } => {
                themes.set_from_library(Author::operator(), library.get(&name)?.spec, preview_id, Some("requested".into()), now)?;
                let theme = store.read().map_err(|error| Refusal::new(RefusalCode::HubStateUnwritable, error.to_string()))?;
                let announcement = (theme.revision, theme.set_at);
                Ok((json!(theme), Some(announcement)))
            }
        }
    }).await;
    let response = match result {
        Ok(Ok((body, announcement))) => {
            if let Some((revision, set_at)) = announcement {
                state.events.theme_changed(revision, set_at);
            }
            Json(body).into_response()
        }
        Ok(Err(error)) => refused(error),
        Err(error) => internal_error(error.into()),
    };
    with_cors(response, &headers)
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
