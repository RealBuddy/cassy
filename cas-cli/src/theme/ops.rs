//! What the `theme` MCP tool and `cas theme` do (docs/design/hub-web/agent-themes.md §3).
//!
//! Both are thin callers of [`Themes`]. Everything here blocks: an async caller
//! uses `spawn_blocking`. A change only writes [`ThemeStore`]; the hub's watcher
//! announces it to Commander.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, Utc};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::capture::{self, Capture, CapturesUnavailable};
use super::store::{Author, Intent, RevertTo, ThemeChoice, ThemeState, ThemeStore, mood_interval};
use super::{ContrastReport, Refusal, RefusalCode, Role, SolvedTheme, ThemeSpec, colourways, contrast, default_colourway, solve};

/// A preview is good for this long, then `set` wants a fresh one.
pub fn preview_ttl() -> Duration {
    Duration::minutes(30)
}

/// Roles whose sessions may change the theme: supervisors, interactive
/// sessions, and the operator at a terminal. Factory workers may not.
fn may_change(role: &str) -> bool {
    matches!(role, "supervisor" | "standard" | "operator")
}

fn unwritable(error: impl std::fmt::Display) -> Refusal {
    Refusal::new(RefusalCode::HubStateUnwritable, format!("theme state could not be saved: {error}"))
}

fn out_of_bounds(message: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::OutOfBounds, message)
}

/// What `preview` leaves next to the captures, and what `set` trusts.
#[derive(Debug, Serialize, Deserialize)]
struct SavedPreview {
    preview_id: String,
    previewed_at: DateTime<Utc>,
    theme: SolvedTheme,
    report: ContrastReport,
    /// Whether the agent was shown captures, or only the contrast report.
    captured: bool,
}

/// A solved theme, its contrast report and its captures (or why there are none).
#[derive(Debug)]
pub struct Preview {
    pub preview_id: String,
    pub theme: SolvedTheme,
    pub report: ContrastReport,
    pub report_path: PathBuf,
    pub captures: Result<Vec<Capture>, CapturesUnavailable>,
}

impl Preview {
    /// The compact answer: the solved theme, what moved, the tightest pairs
    /// and where the captures and the full report are.
    pub fn summary(&self) -> Value {
        let mut pairs: Vec<_> = self.report.pairs.iter().collect();
        pairs.sort_by(|a, b| (a.ratio - a.floor).total_cmp(&(b.ratio - b.floor)));
        let tightest: Vec<_> = pairs.into_iter().take(8).collect();
        let mut summary = json!({
            "preview_id": self.preview_id,
            "valid_for_minutes": preview_ttl().num_minutes(),
            "theme": self.theme,
            "contrast": {
                "pairs_checked": self.report.pairs.len(),
                "pairs_failed": self.report.pairs.iter().filter(|pair| !pair.pass).count(),
                "adjusted": self.report.adjusted,
                "tightest": tightest,
                "report_path": self.report_path,
            },
        });
        match &self.captures {
            Ok(captures) => summary["captures"] = json!(captures),
            Err(unavailable) => summary["captures_unavailable"] = json!(unavailable),
        }
        summary
    }
}

/// What `set` was asked to apply. Exactly one source is allowed.
#[derive(Debug, Default)]
pub struct SetRequest {
    /// A raw spec was supplied: refused, because the agent has to look first.
    pub spec: bool,
    pub preview_id: Option<String>,
    pub history_id: Option<String>,
    pub colourway: Option<String>,
    /// `requested` or `mood`.
    pub intent: Option<String>,
}

pub struct Themes {
    store: ThemeStore,
    hub_root: PathBuf,
}

impl Themes {
    pub fn new(hub_root: &Path) -> Self {
        Self { store: ThemeStore::new(hub_root), hub_root: hub_root.to_owned() }
    }

    /// This user's machine hub: `~/.cas/hub`.
    pub fn for_user() -> Result<Self, Refusal> {
        let paths = crate::hub::HubRuntimePaths::default_for_user().map_err(unwritable)?;
        Ok(Self::new(paths.root()))
    }

    fn previews(&self) -> PathBuf {
        self.store.dir().join("previews")
    }

    /// The current theme, who set it, the history, the built-in colourways
    /// and the vocabulary a spec is written in.
    pub fn read(&self, now: DateTime<Utc>) -> Result<Value, Refusal> {
        let state = self.store.read().map_err(unwritable)?;
        let history: Vec<_> = state
            .history
            .iter()
            .map(|entry| json!({"id": entry.id, "name": name_of(&entry.choice), "author": entry.author, "intent": entry.intent, "set_at": entry.set_at}))
            .collect();
        let next_mood_set_at = state.last_mood_set_at.map(|last| last + mood_interval()).filter(|next| *next > now);
        let current = match &state.current {
            Some(applied) => json!(applied),
            None => json!({"id": default_choice().id(), "choice": default_choice(), "default": true}),
        };
        Ok(json!({
            "current": current,
            "revision": state.revision,
            "set_at": state.set_at,
            "owner": state.owner,
            "mood_themes": state.mood_themes,
            "next_mood_set_at": next_mood_set_at,
            "history": history,
            "colourways": colourways(),
            "default_colourway": default_colourway(),
            "vocabulary": vocabulary(),
        }))
    }

    /// Solves `spec`, photographs it, and records the preview that `set` will
    /// accept for the next 30 minutes. Previews run one at a time per hub.
    pub fn preview(&self, spec: Value, now: DateTime<Utc>) -> Result<Preview, Refusal> {
        self.preview_with(spec, now, capture::capture)
    }

    pub fn preview_with(
        &self,
        spec: Value,
        now: DateTime<Utc>,
        shoot: impl FnOnce(&Path, &ThemeChoice) -> Result<Vec<Capture>, CapturesUnavailable>,
    ) -> Result<Preview, Refusal> {
        let spec: ThemeSpec = serde_json::from_value(spec).map_err(|error| out_of_bounds(format!("the theme spec is not valid: {error}")))?;
        let solved = solve(&spec)?;
        let choice = ThemeChoice::Custom(solved.theme.clone());
        let preview_id = choice.id();

        let previews = self.previews();
        std::fs::create_dir_all(&previews).map_err(unwritable)?;
        let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(previews.join(".lock")).map_err(unwritable)?;
        lock.lock_exclusive().map_err(unwritable)?;

        let captures = shoot(&previews, &choice);
        // A failed capture removes its folder; the report goes in after it,
        // so the folder is also the newest one when old previews are pruned.
        let folder = previews.join(&preview_id);
        std::fs::create_dir_all(&folder).map_err(unwritable)?;
        let saved = SavedPreview { preview_id: preview_id.clone(), previewed_at: now, theme: solved.theme.clone(), report: solved.report.clone(), captured: captures.is_ok() };
        let temporary = tempfile::NamedTempFile::new_in(&folder).map_err(unwritable)?;
        serde_json::to_writer_pretty(temporary.as_file(), &saved).map_err(unwritable)?;
        temporary.as_file().sync_all().map_err(unwritable)?;
        let report_path = folder.join("report.json");
        temporary.persist(&report_path).map_err(unwritable)?;
        capture::prune(&previews);

        Ok(Preview { preview_id, theme: solved.theme, report: solved.report, report_path, captures })
    }

    /// Applies a preview the caller has seen, a history entry or a colourway.
    pub fn set(&self, author: Author, request: SetRequest, now: DateTime<Utc>) -> Result<Value, Refusal> {
        require_role(&author)?;
        if request.spec {
            return Err(Refusal::new(RefusalCode::PreviewRequired, "preview the spec first, look at the captures, then set from its preview_id"));
        }
        let intent = match request.intent.as_deref() {
            Some("requested") => Intent::Requested,
            Some("mood") => Intent::Mood,
            _ => return Err(out_of_bounds("intent is `requested` (the operator asked for it) or `mood` (your own)")),
        };
        let mut captured = None;
        let state = match (request.preview_id, request.history_id, request.colourway) {
            (Some(id), None, None) => {
                let (choice, saw_captures) = self.load_preview(&id, now)?;
                captured = Some(saw_captures);
                self.store.set(choice, author, intent, now)?
            }
            (None, Some(id), None) => self.store.set_from_history(&id, author, intent, now)?,
            (None, None, Some(key)) => self.store.set(ThemeChoice::Colourway(key), author, intent, now)?,
            _ => return Err(out_of_bounds("give exactly one of preview_id, history_id or colourway")),
        };
        let mut applied = describe(&state);
        applied["revision"] = json!(state.revision);
        applied["hub_running"] = json!(self.hub_running());
        if let Some(captured) = captured {
            applied["seen_captures"] = json!(captured);
        }
        applied["revert"] = json!("theme action=revert (back one step) or `cas theme revert` in a terminal");
        Ok(applied)
    }

    /// Goes back one step, or to the default colourway.
    pub fn revert(&self, author: Author, to: Option<&str>, now: DateTime<Utc>) -> Result<Value, Refusal> {
        require_role(&author)?;
        let to = match to {
            None | Some("previous") => RevertTo::Previous,
            Some("default") => RevertTo::Default,
            Some(_) => return Err(out_of_bounds("`to` is `previous` or `default`")),
        };
        let state = self.store.revert(to, author, now)?;
        let mut applied = describe(&state);
        applied["revision"] = json!(state.revision);
        applied["hub_running"] = json!(self.hub_running());
        Ok(applied)
    }

    /// The saved preview, if this machine made it in the last 30 minutes.
    fn load_preview(&self, id: &str, now: DateTime<Utc>) -> Result<(ThemeChoice, bool), Refusal> {
        if id.len() != 16 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(out_of_bounds("preview_id is the 16-character id a preview returned"));
        }
        let missing = || Refusal::new(RefusalCode::PreviewRequired, format!("there is no preview `{id}` on this machine; preview the spec first"));
        let bytes = std::fs::read(self.previews().join(id).join("report.json")).map_err(|_| missing())?;
        let saved: SavedPreview = serde_json::from_slice(&bytes).map_err(|_| missing())?;
        let choice = ThemeChoice::Custom(saved.theme);
        if saved.preview_id != id || choice.id() != id {
            return Err(missing());
        }
        if now - saved.previewed_at > preview_ttl() {
            return Err(Refusal::new(RefusalCode::PreviewExpired, format!("preview `{id}` is older than {} minutes; preview it again", preview_ttl().num_minutes())));
        }
        Ok((choice, saved.captured))
    }

    fn hub_running(&self) -> bool {
        !crate::hub::HubRuntimePaths::new(&self.hub_root).lock_holders().is_empty()
    }
}

fn require_role(author: &Author) -> Result<(), Refusal> {
    if may_change(&author.role) {
        Ok(())
    } else {
        Err(Refusal::new(RefusalCode::RoleRefused, "only a supervisor or an interactive session changes Commander's theme; ask the supervisor"))
    }
}

fn default_choice() -> ThemeChoice {
    ThemeChoice::Colourway(default_colourway().to_owned())
}

fn name_of(choice: &ThemeChoice) -> &str {
    match choice {
        ThemeChoice::Colourway(key) => key,
        ThemeChoice::Custom(theme) => &theme.name,
    }
}

/// What is current after a change: id, name, author and intent.
fn describe(state: &ThemeState) -> Value {
    match &state.current {
        Some(applied) => json!({"id": applied.id, "name": name_of(&applied.choice), "author": applied.author, "intent": applied.intent, "set_at": applied.set_at}),
        None => json!({"id": default_choice().id(), "name": default_colourway(), "default": true}),
    }
}

/// Where each role paints, the bounds a spec must keep, and the pairs the
/// solver guarantees, so a spec can be written without guessing.
fn vocabulary() -> Value {
    let role = |role: Role| match role {
        Role::Canvas => "the page (--bg-root)",
        Role::Mark => "the two flat bands behind the page, and hovered rows (--bg-band, --bg-hover)",
        Role::Surface => "panels, cards, dialogs, bubbles and the composer (--bg-panel)",
        Role::Sunken => "wells, fields and search (--bg-raised); the dark one is also the terminal colour",
        Role::Line => "hairline rules",
        Role::Edge => "control outlines, card edges and glyphs that need 3:1",
        Role::Ink => "primary text",
        Role::Ink2 => "secondary text, timestamps and meta",
        Role::Off => "offline and disabled dots, 3:1 only, never text",
        Role::Action => "the accent: focus ring, selected controls, fills that carry on-action text",
        Role::OnAction => "text on action fills and on machine-accent avatars",
        Role::Link => "links and the verdict mark",
        Role::Select => "the open conversation row and the accent wash",
        Role::You => "the operator's bubble and the send button fill",
        Role::OnYou => "text on the you fill",
    };
    let roles: Vec<_> = Role::ALL.iter().map(|&r| json!({"role": r.name(), "paints": role(r)})).collect();

    // The shipped pair list, grouped as it is written in design-tokens.json.
    let mut pairs: Vec<(String, f64, Vec<String>)> = Vec::new();
    for pair in &contrast::shipped().light.pairs {
        let (fg, bg) = (pair.fg.name(), pair.bg.name().to_owned());
        if pairs.last().is_some_and(|(last, floor, _)| last == fg && *floor == pair.floor) {
            pairs.last_mut().expect("checked above").2.push(bg);
        } else {
            pairs.push((fg.to_owned(), pair.floor, vec![bg]));
        }
    }
    let pairs: Vec<_> = pairs.into_iter().map(|(fg, floor, on)| json!({"fg": fg, "on": on, "min_ratio": floor})).collect();

    json!({
        "roles": roles,
        "bounds": {
            "name": "1 to 40 characters, no newlines",
            "seeds": "canvas and accent, both #RRGGBB and required; an accent with chroma 0.05 or more may not have an OKLCH hue from 45 to 100 degrees, because amber means needs-you",
            "roles": "optional overrides per scheme (light, dark) of the roles above; each is re-solved for contrast and every move is reported",
            "radius": {"container": "8 to 20", "control": "4 to 12", "tag": "2 to 8", "order": "container > control > tag"},
            "shadow": ["none", "soft", "standard", "firm"],
            "motion": {"pace": ["still", "brisk", "standard"], "easing": ["standard", "gentle"], "effects": ["crossfade"]},
        },
        "contrast": {
            "pairs": pairs,
            "also": "needs-ink and danger must read on their tints over canvas, mark, surface and sunken; on-action must read on all five machine accents; adjacent field tones differ by at least 0.02 lightness",
            "fixed": "status colours, machine accents, type, spacing and layout are not part of a theme",
        },
        "example": {
            "name": "Forest night",
            "seeds": {"canvas": "#14201A", "accent": "#5FBF8A"},
            "roles": {"dark": {"link": "#7FD3A4"}},
            "radius": {"container": 14, "control": 8, "tag": 4},
            "shadow": "soft",
            "motion": {"pace": "standard", "easing": "gentle", "effects": ["crossfade"]},
        },
    })
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at(minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 6, 17, minute, 0).unwrap()
    }

    fn agent(role: &str) -> Author {
        Author { name: "agile-hawk-33".into(), role: role.into() }
    }

    fn forest() -> Value {
        json!({"name": "Harbour", "seeds": {"canvas": "#F4F5F7", "accent": "#3B5BDB"}})
    }

    fn requested(preview_id: &str) -> SetRequest {
        SetRequest { preview_id: Some(preview_id.into()), intent: Some("requested".into()), ..SetRequest::default() }
    }

    fn code(result: Result<Value, Refusal>) -> RefusalCode {
        result.unwrap_err().code
    }

    /// Without a browser the preview still returns its report and says why it
    /// could not look; a supervisor may set from it once, inside 30 minutes.
    #[test]
    fn set_only_from_a_preview_inside_thirty_minutes() {
        let temp = tempfile::tempdir().unwrap();
        let themes = Themes::new(temp.path());
        let no_browser = |_: &Path, _: &ThemeChoice| Err(CapturesUnavailable { why: "no browser".into(), fix: "install one".into() });

        assert_eq!(code(themes.set(agent("supervisor"), SetRequest { spec: true, ..requested("") }, at(0))), RefusalCode::PreviewRequired);
        assert_eq!(code(themes.set(agent("supervisor"), requested("0123456789abcdef"), at(0))), RefusalCode::PreviewRequired);

        let preview = themes.preview_with(forest(), at(0), no_browser).unwrap();
        assert!(preview.captures.is_err());
        assert_eq!(preview.report.pairs.iter().filter(|pair| !pair.pass).count(), 0);

        assert_eq!(code(themes.set(agent("worker"), requested(&preview.preview_id), at(1))), RefusalCode::RoleRefused);
        assert_eq!(code(themes.set(agent("supervisor"), requested(&preview.preview_id), at(31))), RefusalCode::PreviewExpired);

        let set = themes.set(agent("supervisor"), requested(&preview.preview_id), at(30)).unwrap();
        assert_eq!(set["id"], preview.preview_id);
        assert_eq!(set["author"]["name"], "agile-hawk-33");
        assert_eq!(set["intent"], "requested");
        assert_eq!(set["seen_captures"], false);

        let read = themes.read(at(30)).unwrap();
        assert_eq!(read["current"]["id"], preview.preview_id);
        assert_eq!(read["owner"], "operator");
        assert_eq!(read["history"][0]["name"], "Harbour");
    }

    /// A worker cannot revert either; the operator at a terminal can, and a
    /// revert returns to the theme before.
    #[test]
    fn revert_goes_back_one_step_for_everyone_but_workers() {
        let temp = tempfile::tempdir().unwrap();
        let themes = Themes::new(temp.path());
        let by = |key: &str| SetRequest { colourway: Some(key.into()), intent: Some("requested".into()), ..SetRequest::default() };
        themes.set(agent("standard"), by("petrol"), at(0)).unwrap();
        themes.set(agent("standard"), by("moss"), at(1)).unwrap();

        assert_eq!(code(themes.revert(agent("worker"), None, at(2))), RefusalCode::RoleRefused);
        let back = themes.revert(Author::operator(), None, at(2)).unwrap();
        assert_eq!(back["name"], "petrol");
        let home = themes.revert(Author::operator(), Some("default"), at(3)).unwrap();
        assert_eq!(home["name"], default_colourway());
        assert_eq!(code(themes.revert(agent("supervisor"), Some("sideways"), at(4))), RefusalCode::OutOfBounds);
    }
}
