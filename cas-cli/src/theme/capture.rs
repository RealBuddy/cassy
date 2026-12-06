//! Headless captures of the theme specimen (docs/design/hub-web/agent-themes.md §5).
//!
//! [`capture`] serves the embedded `theme-specimen.html` from a throwaway
//! loopback listener, photographs it with a headless browser at desktop and
//! phone size in both schemes, and keeps the newest [`KEEP_PREVIEWS`] folders.
//! It blocks: a caller on an async runtime uses `spawn_blocking`.
//!
//! A machine with no usable browser gets [`CapturesUnavailable`] saying why and
//! how to fix it, never an empty success, so a preview can still return its
//! contrast report and tell the agent plainly that it could not look.

use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;

use super::Scheme;
use super::store::ThemeChoice;

/// Preview folders kept under `previews/`, newest first.
pub const KEEP_PREVIEWS: usize = 20;

const CAPTURE_TIMEOUT: Duration = Duration::from_secs(20);
const SPECIMEN: &str = "theme-specimen.html";
const FIX_BROWSER: &str = "run `npx playwright install chromium-headless-shell`, or set CAS_THEME_BROWSER to a Chrome or Chromium executable";

/// What the hub serves under `/commander/`: bytes and content type by name.
type Assets = fn(&str) -> Option<(&'static [u8], &'static str)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Viewport {
    Desktop,
    Phone,
}

impl Viewport {
    pub const ALL: [Viewport; 2] = [Viewport::Desktop, Viewport::Phone];

    fn name(self) -> &'static str {
        match self {
            Viewport::Desktop => "desktop",
            Viewport::Phone => "phone",
        }
    }

    fn size(self) -> (u32, u32) {
        match self {
            Viewport::Desktop => (1280, 800),
            Viewport::Phone => (390, 844),
        }
    }
}

fn scheme_name(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::Light => "light",
        Scheme::Dark => "dark",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Capture {
    pub viewport: Viewport,
    pub scheme: Scheme,
    pub path: PathBuf,
}

/// Why no captures were made, and what the operator or agent can do about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CapturesUnavailable {
    pub why: String,
    pub fix: String,
}

impl std::fmt::Display for CapturesUnavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.why, self.fix)
    }
}

impl std::error::Error for CapturesUnavailable {}

fn unavailable(why: impl Into<String>, fix: impl Into<String>) -> CapturesUnavailable {
    CapturesUnavailable { why: why.into(), fix: fix.into() }
}

/// Photographs `choice` into `<previews_dir>/<choice id>/{desktop,phone}-{light,dark}.png`.
/// A folder that already holds all four is returned as it is.
pub fn capture(previews_dir: &Path, choice: &ThemeChoice) -> Result<Vec<Capture>, CapturesUnavailable> {
    let browser = BrowserSearch::from_env().find()?;
    run(&browser, crate::hub::commander_capture_asset, previews_dir, choice)
}

fn run(browser: &Path, assets: Assets, previews_dir: &Path, choice: &ThemeChoice) -> Result<Vec<Capture>, CapturesUnavailable> {
    if assets(SPECIMEN).is_none() {
        return Err(unavailable(
            "this cas build has no theme specimen page (hub-web/dist/theme-specimen.html was not built into it)",
            "build the hub web app with `npm run build` in hub-web, then rebuild cas",
        ));
    }
    let dir = previews_dir.join(choice.id());
    let planned: Vec<Capture> = Viewport::ALL
        .into_iter()
        .flat_map(|viewport| {
            Scheme::ALL.map(|scheme| Capture { viewport, scheme, path: dir.join(format!("{}-{}.png", viewport.name(), scheme_name(scheme))) })
        })
        .collect();
    if planned.iter().all(|capture| std::fs::metadata(&capture.path).is_ok_and(|meta| meta.len() > 0)) {
        return Ok(planned);
    }
    std::fs::create_dir_all(&dir).map_err(|error| unavailable(format!("could not create {}: {error}", dir.display()), "make the hub's theme folder writable"))?;
    let theme_query = match choice {
        ThemeChoice::Colourway(key) => format!("colourway={}", urlencoding::encode(key)),
        ThemeChoice::Custom(theme) => {
            let json = serde_json::to_string(theme).map_err(|error| unavailable(format!("could not encode the theme: {error}"), "report this as a bug"))?;
            format!("theme={}", urlencoding::encode(&json))
        }
    };
    let server = SpecimenServer::start(assets).map_err(|error| unavailable(format!("could not open a loopback listener: {error}"), "free up local ports and retry"))?;
    let failure = std::thread::scope(|scope| {
        let shots: Vec<_> = planned
            .iter()
            .map(|capture| {
                let url = format!(
                    "http://{}/commander/{SPECIMEN}?scheme={}&{theme_query}",
                    server.addr,
                    scheme_name(capture.scheme)
                );
                scope.spawn(move || shoot(browser, &url, capture.viewport.size(), &capture.path))
            })
            .collect();
        shots.into_iter().filter_map(|shot| shot.join().expect("capture thread").err()).next()
    });
    drop(server);
    if let Some(failure) = failure {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(failure);
    }
    prune(previews_dir);
    Ok(planned)
}

/// One capture: a fresh browser process with a throwaway profile and no display.
fn shoot(browser: &Path, url: &str, (width, height): (u32, u32), out: &Path) -> Result<(), CapturesUnavailable> {
    let name = browser.display();
    let profile = tempfile::tempdir().map_err(|error| unavailable(format!("could not make a browser profile folder: {error}"), "free up disk space"))?;
    let mut log = tempfile::tempfile().map_err(|error| unavailable(format!("could not open a browser log: {error}"), "free up disk space"))?;
    let mut command = Command::new(browser);
    // The page is this build's own embedded specimen on loopback, so the
    // sandbox buys nothing, and Linux distros that restrict user namespaces
    // refuse to start Chrome with it.
    // Reduced motion zeroes the theme's motion tokens, so the dialog is
    // already open and opaque when the page is photographed, not mid fade-in.
    command.args(["--headless=new", "--no-sandbox", "--disable-gpu", "--hide-scrollbars", "--no-first-run", "--force-prefers-reduced-motion", "--virtual-time-budget=5000"]);
    if cfg!(target_os = "linux") {
        command.arg("--ozone-platform=headless");
    }
    command
        .arg(format!("--user-data-dir={}", profile.path().display()))
        .arg(format!("--window-size={width},{height}"))
        .arg(format!("--screenshot={}", out.display()))
        .arg(url)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log.try_clone().map_err(|error| unavailable(format!("could not open a browser log: {error}"), "free up disk space"))?);
    let mut child = command.spawn().map_err(|error| unavailable(format!("could not start {name}: {error}"), FIX_BROWSER))?;
    let deadline = Instant::now() + CAPTURE_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(25)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let Some(status) = status else {
        return Err(unavailable(format!("{name} did not finish a capture within {} seconds", CAPTURE_TIMEOUT.as_secs()), FIX_BROWSER));
    };
    let mut signature = [0u8; 8];
    let is_png = File::open(out).and_then(|mut file| file.read_exact(&mut signature)).is_ok() && signature == *b"\x89PNG\r\n\x1a\n";
    if !status.success() || !is_png {
        return Err(unavailable(format!("{name} exited with {status} and wrote no screenshot: {}", log_tail(&mut log)), FIX_BROWSER));
    }
    Ok(())
}

/// The last 300 characters the browser wrote to its stderr.
fn log_tail(log: &mut File) -> String {
    let mut bytes = Vec::new();
    if log.seek(SeekFrom::Start(0)).is_ok() {
        let _ = log.read_to_end(&mut bytes);
    }
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim();
    text[text.char_indices().rev().nth(299).map_or(0, |(start, _)| start)..].to_owned()
}

/// Removes all but the newest [`KEEP_PREVIEWS`] preview folders.
pub(super) fn prune(previews_dir: &Path) {
    let Ok(entries) = std::fs::read_dir(previews_dir) else { return };
    let mut folders: Vec<(SystemTime, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            meta.is_dir().then_some(())?;
            Some((meta.modified().ok()?, entry.path()))
        })
        .collect();
    folders.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, old) in folders.into_iter().skip(KEEP_PREVIEWS) {
        let _ = std::fs::remove_dir_all(old);
    }
}

/// Where to look for a browser, in order. Built from the environment once so
/// tests can hand it a different world.
struct BrowserSearch {
    /// `CAS_THEME_BROWSER`.
    configured: Option<OsString>,
    /// Folders holding Playwright's `chromium_headless_shell-<revision>`.
    playwright: Vec<PathBuf>,
    /// Folders searched for the Chrome and Chromium names.
    path: Vec<PathBuf>,
    /// Full paths of macOS app bundles.
    apps: Vec<PathBuf>,
}

impl BrowserSearch {
    fn from_env() -> Self {
        let playwright = match std::env::var_os("PLAYWRIGHT_BROWSERS_PATH").filter(|value| !value.is_empty() && value != "0") {
            Some(path) => vec![PathBuf::from(path)],
            None => dirs::cache_dir().map(|cache| cache.join("ms-playwright")).into_iter().collect(),
        };
        Self {
            configured: std::env::var_os("CAS_THEME_BROWSER").filter(|value| !value.is_empty()),
            playwright,
            path: std::env::var_os("PATH").map(|path| std::env::split_paths(&path).collect()).unwrap_or_default(),
            apps: [
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                "/Applications/Chromium.app/Contents/MacOS/Chromium",
            ]
            .map(PathBuf::from)
            .to_vec(),
        }
    }

    fn find(&self) -> Result<PathBuf, CapturesUnavailable> {
        if let Some(configured) = &self.configured {
            let path = PathBuf::from(configured);
            return if path.is_file() {
                Ok(path)
            } else {
                Err(unavailable(
                    format!("CAS_THEME_BROWSER is {}, which is not a file", path.display()),
                    "point CAS_THEME_BROWSER at a Chrome or Chromium executable, or unset it so cas can search",
                ))
            };
        }
        self.playwright
            .iter()
            .find_map(|root| playwright_headless_shell(root))
            .or_else(|| {
                ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"]
                    .iter()
                    .flat_map(|name| self.path.iter().map(move |dir| dir.join(name)))
                    .chain(self.apps.iter().cloned())
                    .find(|candidate| candidate.is_file())
            })
            .ok_or_else(|| unavailable("no headless browser found (looked for CAS_THEME_BROWSER, Playwright's chromium-headless-shell, then Chrome and Chromium)", FIX_BROWSER))
    }
}

/// The newest `chromium_headless_shell-<revision>/<platform>/chrome-headless-shell`.
fn playwright_headless_shell(root: &Path) -> Option<PathBuf> {
    let mut revisions: Vec<(u64, PathBuf)> = std::fs::read_dir(root)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let revision = name.to_str()?.strip_prefix("chromium_headless_shell-")?.parse().ok()?;
            Some((revision, entry.path()))
        })
        .collect();
    revisions.sort_by(|a, b| b.0.cmp(&a.0));
    revisions.into_iter().find_map(|(_, revision)| {
        std::fs::read_dir(revision).ok()?.filter_map(Result::ok).find_map(|platform| {
            ["chrome-headless-shell", "headless_shell"].iter().map(|name| platform.path().join(name)).find(|binary| binary.is_file())
        })
    })
}

/// A loopback HTTP listener on an ephemeral port that serves `assets` under
/// `/commander/` and nothing else. It lives only while a capture runs.
struct SpecimenServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    accept: Option<JoinHandle<()>>,
}

impl SpecimenServer {
    fn start(assets: Assets) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let accept = std::thread::spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        std::thread::spawn(move || {
                            let _ = respond(stream, assets);
                        });
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(5)),
                    Err(_) => break,
                }
            }
        });
        Ok(Self { addr, stop, accept: Some(accept) })
    }
}

impl Drop for SpecimenServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(accept) = self.accept.take() {
            let _ = accept.join();
        }
    }
}

fn respond(mut stream: TcpStream, assets: Assets) -> std::io::Result<()> {
    // Accepted sockets inherit the listener's non-blocking mode on macOS.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while request.len() < 8192 && !request.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..read]);
    }
    let head = String::from_utf8_lossy(&request);
    let target = head.lines().next().and_then(|line| line.strip_prefix("GET ")).and_then(|rest| rest.split(' ').next()).unwrap_or_default();
    let asset = target.split('?').next().and_then(|path| path.strip_prefix("/commander/")).and_then(assets);
    match asset {
        Some((bytes, content_type)) => {
            write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\ncache-control: no-store\r\nx-content-type-options: nosniff\r\nconnection: close\r\n\r\n",
                bytes.len()
            )?;
            stream.write_all(bytes)
        }
        None => stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::test_support::TestEnvGuard;

    fn stub_assets(name: &str) -> Option<(&'static [u8], &'static str)> {
        (name == SPECIMEN).then_some((b"<!doctype html>".as_slice(), "text/html; charset=utf-8"))
    }

    /// A browser that records how it was run and writes a PNG signature where
    /// `--screenshot=` points. One log line per run, named by its pid.
    fn fake_browser(dir: &Path, log_dir: &Path) -> PathBuf {
        let path = dir.join("fake-browser.sh");
        let script = format!(
            "#!/bin/sh\nfor arg in \"$@\"; do case \"$arg\" in --screenshot=*) out=\"${{arg#--screenshot=}}\" ;; esac; done\n\
             printf '%s|display=%s|wayland=%s\\n' \"$*\" \"${{DISPLAY-unset}}\" \"${{WAYLAND_DISPLAY-unset}}\" > '{}'/$$.log\n\
             printf '\\211PNG\\r\\n\\032\\n' > \"$out\"\n",
            log_dir.display()
        );
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// Four captures in parallel, each in its own headless, display-less run of
    /// the browser, with the theme in the page's address, in a folder named by
    /// the theme's content hash; asking again renders nothing new.
    #[test]
    fn four_headless_runs_without_a_display_land_in_the_preview_folder() {
        let _env = TestEnvGuard::with_vars(&[("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "wayland-0")]);
        let temp = tempfile::tempdir().unwrap();
        let logs = temp.path().join("logs");
        std::fs::create_dir(&logs).unwrap();
        let browser = fake_browser(temp.path(), &logs);
        let previews = temp.path().join("previews");
        let choice = ThemeChoice::Colourway("moss".into());

        let captures = run(&browser, stub_assets, &previews, &choice).unwrap();
        assert_eq!(captures.len(), 4);
        for capture in &captures {
            assert_eq!(capture.path.parent().unwrap(), previews.join(choice.id()));
            assert!(capture.path.is_file(), "{capture:?}");
        }
        let runs: Vec<String> = std::fs::read_dir(&logs).unwrap().map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap()).collect();
        assert_eq!(runs.len(), 4);
        for (size, scheme) in [("1280,800", "light"), ("1280,800", "dark"), ("390,844", "light"), ("390,844", "dark")] {
            let line = runs.iter().find(|line| line.contains(&format!("--window-size={size} ")) && line.contains(&format!("scheme={scheme}&"))).unwrap_or_else(|| panic!("{size} {scheme}: {runs:?}"));
            assert!(line.contains("--headless=new") && line.contains("--force-prefers-reduced-motion ") && line.contains("/commander/theme-specimen.html?") && line.contains("colourway=moss"), "{line}");
            assert!(line.ends_with("|display=unset|wayland=unset\n"), "{line}");
        }

        run(&browser, stub_assets, &previews, &choice).unwrap();
        assert_eq!(std::fs::read_dir(&logs).unwrap().count(), 4, "a folder that is already complete is not rendered again");
    }

    /// The loopback listener hands the browser the specimen and refuses any
    /// other path.
    #[test]
    fn listener_serves_only_the_assets_under_commander() {
        let server = SpecimenServer::start(stub_assets).unwrap();
        let get = |target: &str| {
            let mut stream = TcpStream::connect(server.addr).unwrap();
            write!(stream, "GET {target} HTTP/1.1\r\nhost: x\r\n\r\n").unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).unwrap();
            reply
        };
        let found = get("/commander/theme-specimen.html?scheme=dark");
        assert!(found.starts_with("HTTP/1.1 200") && found.ends_with("<!doctype html>"), "{found}");
        assert!(get("/commander/../etc/passwd").starts_with("HTTP/1.1 404"));
        assert!(get("/theme-specimen.html").starts_with("HTTP/1.1 404"));
    }

    /// No browser, a wrong CAS_THEME_BROWSER and no specimen page each say why
    /// and how to fix it; none is an empty success. A fake Playwright cache is
    /// found newest revision first.
    #[test]
    fn missing_pieces_are_reported_with_their_fix() {
        let temp = tempfile::tempdir().unwrap();
        let nothing = BrowserSearch { configured: None, playwright: vec![temp.path().join("none")], path: vec![temp.path().to_owned()], apps: Vec::new() };
        let missing = nothing.find().unwrap_err();
        assert!(missing.fix.contains("chromium-headless-shell") && missing.fix.contains("CAS_THEME_BROWSER"), "{missing}");
        let wrong = BrowserSearch { configured: Some(temp.path().join("nope").into_os_string()), ..nothing };
        assert!(wrong.find().unwrap_err().why.contains("CAS_THEME_BROWSER"));

        for revision in [1243, 1255] {
            let platform = temp.path().join(format!("chromium_headless_shell-{revision}/chrome-headless-shell-linux64"));
            std::fs::create_dir_all(&platform).unwrap();
            std::fs::write(platform.join("chrome-headless-shell"), "").unwrap();
        }
        let found = playwright_headless_shell(temp.path()).unwrap();
        assert!(found.to_string_lossy().contains("chromium_headless_shell-1255"), "{found:?}");

        let previews = temp.path().join("previews");
        let no_page = run(&found, |_| None, &previews, &ThemeChoice::Colourway("moss".into())).unwrap_err();
        assert!(no_page.why.contains("theme-specimen.html") && !previews.exists(), "{no_page}");
    }

    /// A browser that dies without a screenshot fails the whole preview and
    /// leaves no half-written folder behind.
    #[test]
    fn a_failed_capture_leaves_no_folder() {
        let temp = tempfile::tempdir().unwrap();
        let browser = temp.path().join("broken.sh");
        std::fs::write(&browser, "#!/bin/sh\necho 'no gpu' >&2\nexit 3\n").unwrap();
        std::fs::set_permissions(&browser, std::fs::Permissions::from_mode(0o755)).unwrap();
        let previews = temp.path().join("previews");
        let failure = run(&browser, stub_assets, &previews, &ThemeChoice::Colourway("moss".into())).unwrap_err();
        assert!(failure.why.contains("no gpu"), "{failure}");
        assert_eq!(std::fs::read_dir(&previews).unwrap().count(), 0);
    }

    /// Only the newest twenty previews survive.
    #[test]
    fn only_the_newest_twenty_previews_are_kept() {
        let temp = tempfile::tempdir().unwrap();
        let base = SystemTime::now() - Duration::from_secs(10_000);
        for index in 0..25u64 {
            let folder = temp.path().join(format!("p{index:02}"));
            std::fs::create_dir(&folder).unwrap();
            File::open(&folder).unwrap().set_modified(base + Duration::from_secs(index * 10)).unwrap();
        }
        prune(temp.path());
        let mut kept: Vec<String> = std::fs::read_dir(temp.path()).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        kept.sort();
        assert_eq!(kept.len(), KEEP_PREVIEWS);
        assert_eq!(kept.first().map(String::as_str), Some("p05"));
        assert_eq!(kept.last().map(String::as_str), Some("p24"));
    }

    /// With a real browser and a built specimen, a custom theme comes out as
    /// four PNGs of the right sizes. Skips where neither exists.
    #[test]
    fn real_browser_photographs_the_specimen() {
        let _env = TestEnvGuard::new();
        let Ok(browser) = BrowserSearch::from_env().find() else {
            eprintln!("skipped: no headless browser on this machine");
            return;
        };
        if crate::hub::commander_capture_asset(SPECIMEN).is_none() {
            eprintln!("skipped: this build embeds no theme specimen");
            return;
        }
        let temp = tempfile::tempdir().unwrap();
        let captures = run(&browser, crate::hub::commander_capture_asset, temp.path(), &ThemeChoice::Colourway("graphite".into())).unwrap();
        for capture in captures {
            let bytes = std::fs::read(&capture.path).unwrap();
            let (width, height) = (u32::from_be_bytes(bytes[16..20].try_into().unwrap()), u32::from_be_bytes(bytes[20..24].try_into().unwrap()));
            assert_eq!((width, height), capture.viewport.size(), "{capture:?}");
        }
    }
}
