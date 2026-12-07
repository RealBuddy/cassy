//! Team-scoped Commander theme library in Cassy Cloud.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;
use url::Url;

use crate::cloud::{CloudConfig, auth::CloudRequestExt, mutation_request};

use super::{Refusal, RefusalCode, ThemeSpec};

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct LibraryTheme {
    id: String,
    pub name: String,
    pub description: String,
    author: LibraryAuthor,
    machine: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct LibraryAuthor {
    user_id: String,
    email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct LibraryThemeSpec {
    #[serde(flatten)]
    pub metadata: LibraryTheme,
    pub spec: ThemeSpec,
}

#[derive(Deserialize)]
struct ThemeResponse<T> {
    theme: T,
}

#[derive(Deserialize)]
struct ListResponse {
    themes: Vec<LibraryTheme>,
}

pub(crate) struct ThemeLibrary {
    url: Url,
    token: String,
}

impl ThemeLibrary {
    pub(crate) fn for_project(cas_root: &Path) -> Result<Self, Refusal> {
        let config = CloudConfig::load_from_cas_dir_inheriting_user_credentials(cas_root)
            .map_err(|error| unavailable(format!("could not read Cloud configuration: {error}")))?;
        let team = config.active_team_id();
        Self::from_config(config, team)
    }

    pub(crate) fn for_user() -> Result<Self, Refusal> {
        let config = CloudConfig::load_user()
            .map_err(|error| unavailable(format!("could not read Cloud configuration: {error}")))?;
        let team = config.default_team_id.clone().or_else(|| match config.teams.as_slice() {
            [team] => Some(team.id.clone()),
            _ => None,
        });
        Self::from_config(config, team)
    }

    fn from_config(config: CloudConfig, team: Option<String>) -> Result<Self, Refusal> {
        let token = config
            .token
            .filter(|token| !token.is_empty())
            .ok_or_else(|| unavailable("run `cas login` to use the team theme library"))?;
        let team = team.ok_or_else(|| {
            unavailable("choose a Cloud team to use its theme library")
        })?;
        Self::new(&config.endpoint, token, &team)
    }

    fn new(endpoint: &str, token: String, team: &str) -> Result<Self, Refusal> {
        let mut url = Url::parse(endpoint).map_err(|_| unavailable("invalid Cloud endpoint"))?;
        url.path_segments_mut()
            .map_err(|_| unavailable("invalid Cloud endpoint"))?
            .pop_if_empty()
            .extend(["api", "teams", team, "themes"]);
        Ok(Self { url, token })
    }

    fn entry_url(&self, name: &str) -> Url {
        let mut url = self.url.clone();
        url.path_segments_mut()
            .expect("team library URL has path segments")
            .push(name);
        url
    }

    pub(crate) fn save(
        &self,
        mut spec: ThemeSpec,
        name: Option<&str>,
        description: Option<&str>,
        machine: &str,
    ) -> Result<LibraryTheme, Refusal> {
        require_portable(&spec)?;
        spec.name = library_name(name.unwrap_or(&spec.name))?.to_owned();
        let url = self.entry_url(&spec.name);
        let response: ThemeResponse<LibraryTheme> = decode(
            mutation_request("PUT", url.as_str())
                .timeout(TIMEOUT)
                .set("Authorization", &format!("Bearer {}", self.token))
                .cloud_send_json(json!({"spec": spec, "description": description.unwrap_or_default(), "machine": machine})),
        )?;
        Ok(response.theme)
    }

    pub(crate) fn list(&self) -> Result<Vec<LibraryTheme>, Refusal> {
        let response: ListResponse = self.read(&self.url)?;
        Ok(response.themes)
    }

    pub(crate) fn get(&self, name: &str) -> Result<LibraryThemeSpec, Refusal> {
        let response: ThemeResponse<LibraryThemeSpec> =
            self.read(&self.entry_url(library_name(name)?))?;
        Ok(response.theme)
    }

    fn read<T: DeserializeOwned>(&self, url: &Url) -> Result<T, Refusal> {
        decode(
            ureq::get(url.as_str())
                .timeout(TIMEOUT)
                .set("Authorization", &format!("Bearer {}", self.token))
                .cloud_call(),
        )
    }
}

fn library_name(name: &str) -> Result<&str, Refusal> {
    let name = name.trim();
    if matches!(name, "." | "..")
        || !(1..=40).contains(&name.chars().count())
        || name.chars().any(char::is_control)
    {
        return Err(Refusal::new(
            RefusalCode::OutOfBounds,
            "give a theme name of 1 to 40 characters on one line, other than `.` or `..`",
        ));
    }
    Ok(name)
}

pub(super) fn require_portable(spec: &ThemeSpec) -> Result<(), Refusal> {
    if spec.background_image.is_some() {
        return Err(local_background());
    }
    Ok(())
}

pub(super) fn local_background() -> Refusal {
    Refusal::new(
        RefusalCode::ImageRefused,
        "a library theme cannot use a machine-local background_image path; use a data image in CSS",
    )
}

fn unavailable(message: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::LibraryUnavailable, message)
}

fn decode<T: DeserializeOwned>(result: Result<ureq::Response, ureq::Error>) -> Result<T, Refusal> {
    let response = result.map_err(|error| match error {
        ureq::Error::Status(400, _) => Refusal::new(RefusalCode::OutOfBounds, "Cloud rejected the theme library request; check the name, description, spec and machine label"),
        ureq::Error::Status(401, _) => unavailable(crate::cloud::auth::EXPIRED_MESSAGE),
        ureq::Error::Status(403, _) => unavailable("this Cloud account cannot access the team's theme library (HTTP 403)"),
        ureq::Error::Status(404, _) => Refusal::new(RefusalCode::LibraryNotFound, "Cloud could not find this entry in the team's theme library"),
        ureq::Error::Status(413, _) => Refusal::new(RefusalCode::LibrarySpecTooLarge, "Cloud limits library theme specs to 64 KiB of JSON"),
        ureq::Error::Status(status, _) => unavailable(format!("Cloud returned HTTP {status} for the theme library")),
        ureq::Error::Transport(error) => unavailable(format!("could not reach the theme library: {error}")),
    })?;
    response
        .into_json()
        .map_err(|error| unavailable(format!("invalid theme library response: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn theme_library_round_trips_team_entries_and_reports_cloud_refusals() {
        let server = MockServer::start().await;
        let library_path = "/api/teams/team-a/themes";
        let entry_path = "/api/teams/team-a/themes/Rose%20%2F%20%E9%9B%AA";
        let name = "Rose / 雪";
        let description = "Quiet rose\nwith a hint of snow.";
        let mut entry = json!({
            "id": "theme-1", "name": name, "description": description,
            "author": {"user_id":"operator-a", "email":"operator@example.test"},
            "machine": "soundwave", "created_at": "2026-12-07T04:00:00Z", "updated_at": "2026-12-07T04:00:00Z",
        });
        let auth = || header("Authorization", "Bearer fixture-token");
        Mock::given(method("GET"))
            .and(path(library_path))
            .and(auth())
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"themes": [entry.clone()]})),
            )
            .expect(1)
            .mount(&server)
            .await;

        let spec: ThemeSpec = serde_json::from_value(json!({
            "name": name, "seeds": {"canvas": "#EFE6EC", "accent": "#C2416B"},
        }))
        .unwrap();
        entry["spec"] = json!(spec);
        for (status, description, machine) in
            [(201u16, description, "soundwave"), (200, "", "prowl")]
        {
            let mut saved = entry.clone();
            saved["machine"] = json!(machine);
            saved["description"] = json!(description);
            Mock::given(method("PUT"))
                .and(path(entry_path))
                .and(auth())
                .and(body_json(
                    json!({"spec": spec, "description": description, "machine": machine}),
                ))
                .respond_with(ResponseTemplate::new(status).set_body_json(json!({"theme": saved})))
                .expect(1)
                .mount(&server)
                .await;
        }
        Mock::given(method("GET"))
            .and(path(entry_path))
            .and(auth())
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"theme": entry})))
            .expect(1)
            .mount(&server)
            .await;

        for (verb, path_value, status) in [
            ("GET", "/api/teams/team-a/themes/missing", 404u16),
            ("PUT", "/api/teams/team-a/themes/oversized", 413),
            (
                "GET",
                "/api/teams/team-b/themes/Rose%20%2F%20%E9%9B%AA",
                403,
            ),
        ] {
            Mock::given(method(verb))
                .and(path(path_value))
                .and(auth())
                .respond_with(ResponseTemplate::new(status))
                .expect(1)
                .mount(&server)
                .await;
        }

        let endpoint = server.uri();
        tokio::task::spawn_blocking(move || {
            let a = ThemeLibrary::new(&endpoint, "fixture-token".into(), "team-a").unwrap();
            let b = ThemeLibrary::new(&endpoint, "fixture-token".into(), "team-b").unwrap();
            let mut draft = spec.clone();
            draft.name = "Draft".into();
            let saved = a
                .save(draft, Some("  Rose / 雪  "), Some(description), "soundwave")
                .unwrap();
            assert_eq!(
                (
                    saved.name.as_str(),
                    saved.description.as_str(),
                    saved.machine.as_deref()
                ),
                (name, description, Some("soundwave"))
            );
            let listed = a.list().unwrap();
            assert_eq!(listed.len(), 1);
            assert_eq!(listed[0].id, saved.id);
            assert_eq!(listed[0].description, description);
            assert!(json!(listed[0]).get("spec").is_none());
            assert_eq!(a.get(name).unwrap().spec, spec);
            let updated = a.save(spec.clone(), None, None, "prowl").unwrap();
            assert_eq!(
                (updated.id, updated.description, updated.machine.as_deref()),
                (saved.id, String::new(), Some("prowl"))
            );

            let mut large = spec;
            large.css = Some(" ".repeat(65_536));
            assert_eq!(
                a.save(large, Some("oversized"), None, "prowl")
                    .unwrap_err()
                    .code,
                RefusalCode::LibrarySpecTooLarge
            );
            assert_eq!(
                a.get("missing").unwrap_err().code,
                RefusalCode::LibraryNotFound
            );
            assert_eq!(
                b.get(name).unwrap_err().code,
                RefusalCode::LibraryUnavailable
            );
        })
        .await
        .unwrap();
    }
}
