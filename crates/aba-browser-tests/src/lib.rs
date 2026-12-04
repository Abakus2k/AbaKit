//! AbaKit's browser-test harness (owner: foundation). A test opens a [`Session`]: a fresh
//! headless Chrome (a scratch profile, no window) and the test server (the gallery's `dist`,
//! aba-kit's `/aba/` routes and the maud pages, under the production CSP, on 127.0.0.1 with a free
//! port, so several test runs share the machine). The API is blocking: a test is a plain
//! `#[test]` function.
//!
//! ```no_run
//! use aba_browser_tests::{Session, View};
//!
//! let mut s = Session::new();
//! // Every width (320, 390, 1280) in light and dark: no console error, no CSP violation, no
//! // horizontal overflow, a screenshot each.
//! s.check_page("/existing/feedback");
//! s.open("/existing/feedback", View::phone().dark().lang("en"));
//! s.click("[data-state='error-box'] button");
//! assert_eq!(s.focused().tag, "button");
//! s.assert_ax("alert", "The list could not be loaded.");
//! s.assert_clean();
//! ```
//!
//! What every helper checks is in docs/conventions.md, "Browser tests". The gallery's `dist` is
//! built with trunk when it is missing or older than its sources ([`gallery_dist`]); with
//! `ABA_GALLERY_DIST` set the harness uses that folder as it is (CI builds it in a step before).
//!
//! Environment: `ABA_CHROME` (the browser; else Chrome's usual place on Windows, else
//! `google-chrome`, `google-chrome-stable`, `chromium` on the PATH), `ABA_BROWSERS` (how many
//! browsers one test binary runs at once, default 2), `ABA_GALLERY_DIST`, `ABA_GALLERY_NO_BUILD`
//! (never run trunk; fail when `dist` is stale), `CARGO_TARGET_DIR` (screenshots go to
//! `<target>/aba-screens/<checkout>/<test>/`).

pub mod maud_pages;
pub mod server;

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::cdp::browser_protocol::accessibility::{
    GetFullAxTreeParams, GetPartialAxTreeParams,
};
use chromiumoxide::cdp::browser_protocol::emulation::{
    MediaFeature, SetDeviceMetricsOverrideParams, SetEmulatedMediaParams,
};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    InsertTextParams, MouseButton,
};
use chromiumoxide::cdp::browser_protocol::log::{EventEntryAdded, LogEntryLevel};
use chromiumoxide::cdp::browser_protocol::page::AddScriptToEvaluateOnNewDocumentParams;
use chromiumoxide::cdp::js_protocol::runtime::{
    ConsoleApiCalledType, EventConsoleApiCalled, EventExceptionThrown,
};
use chromiumoxide::page::{Page, ScreenshotParams};
use futures_util::StreamExt;
use serde::de::DeserializeOwned;
use tokio::runtime::Runtime;

/// The repository's root (two folders above this crate).
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crates/aba-browser-tests sits two folders below the root")
        .to_path_buf()
}

/// Widths every page is checked at: a small phone, a phone, a desktop.
pub const WIDTHS: [u32; 3] = [320, 390, 1280];

/// A viewport and a look: width and height in CSS pixels, the scheme (`light`, `dark` or
/// `system`), the palette and the language. The gallery reads them from its query
/// (`?scheme=&palette=&lang=`); the browser's `prefers-color-scheme` is emulated to match
/// (`system` emulates light).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub width: u32,
    pub height: u32,
    pub scheme: &'static str,
    pub palette: &'static str,
    pub lang: &'static str,
}

impl View {
    /// `width` px wide, 800 high, light, the aba palette, German.
    pub const fn new(width: u32) -> View {
        View {
            width,
            height: 800,
            scheme: "light",
            palette: "aba",
            lang: "de",
        }
    }

    /// 320 px: a small phone.
    pub const fn small_phone() -> View {
        View::new(320)
    }

    /// 390 px: a phone.
    pub const fn phone() -> View {
        View::new(390)
    }

    /// 1280 px: a desktop.
    pub const fn desktop() -> View {
        View::new(1280)
    }

    pub const fn light(self) -> View {
        View {
            scheme: "light",
            ..self
        }
    }

    pub const fn dark(self) -> View {
        View {
            scheme: "dark",
            ..self
        }
    }

    /// The system's scheme (no `data-theme`); the browser is emulated as light.
    pub const fn system(self) -> View {
        View {
            scheme: "system",
            ..self
        }
    }

    pub const fn palette(self, palette: &'static str) -> View {
        View { palette, ..self }
    }

    pub const fn lang(self, lang: &'static str) -> View {
        View { lang, ..self }
    }

    pub const fn height(self, height: u32) -> View {
        View { height, ..self }
    }

    /// The six views a page is checked in: [`WIDTHS`] times light and dark.
    pub fn all() -> Vec<View> {
        WIDTHS
            .iter()
            .flat_map(|w| [View::new(*w).light(), View::new(*w).dark()])
            .collect()
    }

    /// A short name for screenshots: `390-dark-aba-de`.
    pub fn slug(&self) -> String {
        format!(
            "{}-{}-{}-{}",
            self.width, self.scheme, self.palette, self.lang
        )
    }

    /// `path` with this view's query added (`path` may already have a query).
    pub fn url_path(&self, path: &str) -> String {
        let join = if path.contains('?') { '&' } else { '?' };
        format!(
            "{path}{join}scheme={}&palette={}&lang={}",
            self.scheme, self.palette, self.lang
        )
    }
}

/// The element that has the focus.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
pub struct Focused {
    /// Lower-case tag name (`body` when nothing has the focus).
    pub tag: String,
    pub id: String,
    pub class: String,
    /// The `role` attribute (empty when none).
    pub role: String,
    /// The `aria-label` attribute (empty when none).
    pub label: String,
    /// The trimmed text content, at most 80 characters.
    pub text: String,
}

/// A node of the accessibility tree as Chrome computes it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AxNode {
    pub role: String,
    pub name: String,
    pub description: String,
    pub value: String,
    pub ignored: bool,
    /// The other properties by name (`checked`, `expanded`, `pressed`, `selected`, `disabled`,
    /// `invalid`, `required`, `level`, `live`, `modal`, `focusable`, `focused`, ...).
    pub properties: BTreeMap<String, serde_json::Value>,
}

impl AxNode {
    /// A property's value as text (`"true"`, `"mixed"`, `"2"`), empty when it is not set.
    pub fn prop(&self, name: &str) -> String {
        match self.properties.get(name) {
            None | Some(serde_json::Value::Null) => String::new(),
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
        }
    }
}

fn ax_value_text(
    value: &Option<chromiumoxide::cdp::browser_protocol::accessibility::AxValue>,
) -> String {
    match value.as_ref().and_then(|v| v.value.clone()) {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(serde_json::Value::String(s)) => s,
        Some(other) => other.to_string(),
    }
}

fn ax_node(node: chromiumoxide::cdp::browser_protocol::accessibility::AxNode) -> AxNode {
    let properties = node
        .properties
        .unwrap_or_default()
        .into_iter()
        .map(|p| {
            let name = serde_json::to_value(&p.name)
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            (name, p.value.value.unwrap_or(serde_json::Value::Null))
        })
        .collect();
    AxNode {
        role: ax_value_text(&node.role),
        name: ax_value_text(&node.name),
        description: ax_value_text(&node.description),
        value: ax_value_text(&node.value),
        ignored: node.ignored,
        properties,
    }
}

/// The browser to drive.
pub fn chrome_path() -> PathBuf {
    if let Ok(path) = std::env::var("ABA_CHROME") {
        return PathBuf::from(path);
    }
    let windows = PathBuf::from("C:/Program Files/Google/Chrome/Application/chrome.exe");
    if cfg!(windows) && windows.is_file() {
        return windows;
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    for name in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
        "chrome",
    ] {
        for dir in std::env::split_paths(&path) {
            for candidate in [dir.join(name), dir.join(format!("{name}.exe"))] {
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
    }
    panic!("no Chrome found: set ABA_CHROME to the browser's path");
}

/// The target folder (`CARGO_TARGET_DIR`, else `<root>/target`).
pub fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root().join("target"))
}

/// The newest modification time of the files under `path` (a file or a folder).
fn newest(path: &Path) -> Option<SystemTime> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.is_file() {
        return meta.modified().ok();
    }
    std::fs::read_dir(path)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| newest(&entry.path()))
        .max()
}

/// What the gallery is built from: when one of them is newer than `dist/index.html`, the
/// gallery is built again.
fn gallery_sources(root: &Path) -> Vec<PathBuf> {
    let gallery = root.join("crates").join("aba-gallery");
    vec![
        gallery.join("src"),
        gallery.join("style"),
        gallery.join("index.html"),
        gallery.join("Trunk.toml"),
        gallery.join("boot.js"),
        gallery.join("Cargo.toml"),
        root.join("crates").join("aba-ui"),
        root.join("crates").join("aba-core"),
        root.join("Cargo.lock"),
    ]
}

/// The gallery's built `dist` folder, built with trunk first when it is missing or stale (once
/// per test binary). `ABA_GALLERY_DIST` names a folder to use as it is.
pub fn gallery_dist() -> PathBuf {
    static DIST: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    DIST.get_or_init(|| {
        if let Some(dist) = std::env::var_os("ABA_GALLERY_DIST") {
            let dist = PathBuf::from(dist);
            return if dist.join("index.html").is_file() {
                Ok(dist)
            } else {
                Err(format!(
                    "ABA_GALLERY_DIST={} holds no index.html",
                    dist.display()
                ))
            };
        }
        let root = repo_root();
        let gallery = root.join("crates").join("aba-gallery");
        let dist = gallery.join("dist");
        let built = std::fs::metadata(dist.join("index.html"))
            .and_then(|m| m.modified())
            .ok();
        let sources = gallery_sources(&root)
            .iter()
            .filter_map(|p| newest(p))
            .max();
        let fresh = matches!((built, sources), (Some(b), Some(s)) if b >= s);
        if fresh {
            return Ok(dist);
        }
        let command = format!(
            "cd {} && trunk build   (with CARGO_TARGET_DIR={})",
            gallery.display(),
            target_dir().display()
        );
        if std::env::var_os("ABA_GALLERY_NO_BUILD").is_some() {
            return Err(format!(
                "the gallery's dist is missing or stale; run: {command}"
            ));
        }
        eprintln!("aba-browser-tests: building the gallery: {command}");
        let status = Command::new("trunk")
            .env("TRUNK_SKIP_VERSION_CHECK", "true")
            .arg("build")
            .current_dir(&gallery)
            .status()
            .map_err(|e| format!("trunk did not start ({e}); run: {command}"))?;
        if status.success() && dist.join("index.html").is_file() {
            Ok(dist)
        } else {
            Err(format!("trunk build failed ({status}); run: {command}"))
        }
    })
    .clone()
    .unwrap_or_else(|error| panic!("{error}"))
}

/// At most `ABA_BROWSERS` (default 2) browsers at once in one test binary.
struct Slots {
    used: Mutex<usize>,
    freed: Condvar,
}

fn slots() -> &'static Slots {
    static SLOTS: OnceLock<Slots> = OnceLock::new();
    SLOTS.get_or_init(|| Slots {
        used: Mutex::new(0),
        freed: Condvar::new(),
    })
}

fn max_browsers() -> usize {
    std::env::var("ABA_BROWSERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|n| *n > 0)
        .unwrap_or(2)
}

fn take_slot() {
    let slots = slots();
    let mut used = slots.used.lock().unwrap_or_else(|e| e.into_inner());
    while *used >= max_browsers() {
        used = slots.freed.wait(used).unwrap_or_else(|e| e.into_inner());
    }
    *used += 1;
}

fn give_slot() {
    let slots = slots();
    let mut used = slots.used.lock().unwrap_or_else(|e| e.into_inner());
    *used = used.saturating_sub(1);
    slots.freed.notify_one();
}

/// Records every `securitypolicyviolation` of a page in `window.__abaCsp`. Added by the
/// DevTools protocol before any script of the page runs (the CSP does not apply to it).
const CSP_LISTENER: &str = r#"
window.__abaCsp = [];
document.addEventListener("securitypolicyviolation", (e) => {
  window.__abaCsp.push(e.violatedDirective + " blocked " + (e.blockedURI || "inline") +
    " at " + (e.sourceFile || "") + ":" + e.lineNumber);
});
"#;

/// What the overflow check reports: `null` when the page is not wider than the viewport.
const OVERFLOW_JS: &str = r##"(() => {
  const d = document.documentElement;
  if (d.scrollWidth <= d.clientWidth) return null;
  const w = d.clientWidth, out = [];
  for (const e of document.querySelectorAll("body *")) {
    const r = e.getBoundingClientRect();
    if (r.width > 0 && r.right > w + 0.5) {
      const cls = typeof e.className === "string" && e.className.trim()
        ? "." + e.className.trim().split(/\s+/).join(".") : "";
      out.push(e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + cls + " right=" + Math.round(r.right));
      if (out.length >= 10) break;
    }
  }
  return "page " + d.scrollWidth + " px wide in a " + w + " px viewport; wider elements: " + out.join(", ");
})()"##;

const FOCUSED_JS: &str = r#"(() => {
  const e = document.activeElement || document.body;
  return {
    tag: e.tagName.toLowerCase(),
    id: e.id || "",
    class: typeof e.className === "string" ? e.className : "",
    role: e.getAttribute("role") || "",
    label: e.getAttribute("aria-label") || "",
    text: (e.textContent || "").trim().replace(/\s+/g, " ").slice(0, 80),
  };
})()"#;

/// A browser with one page, and the test server. Every method panics on a failure, with a
/// message that says what was expected.
pub struct Session {
    rt: Runtime,
    addr: SocketAddr,
    browser: Option<Browser>,
    page: Page,
    problems: Arc<Mutex<Vec<String>>>,
    name: String,
    /// The emulated `prefers-color-scheme`, `forced-colors` and `prefers-reduced-motion`.
    media: (String, bool, bool),
    _profile: tempfile::TempDir,
}

impl Session {
    /// A session named after the running test (its thread's name).
    pub fn new() -> Session {
        let name = std::thread::current()
            .name()
            .unwrap_or("session")
            .rsplit("::")
            .next()
            .unwrap_or("session")
            .to_string();
        Session::named(&name)
    }

    /// A session whose screenshots go to `<target>/aba-screens/<checkout>/<name>/`.
    pub fn named(name: &str) -> Session {
        let dist = gallery_dist();
        take_slot();
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("a tokio runtime");
        let profile = tempfile::Builder::new()
            .prefix("aba-chrome-")
            .tempdir()
            .expect("a scratch profile folder");
        let (addr, browser, page, problems) = rt.block_on(async {
            let addr = server::start(dist, 0)
                .await
                .expect("the test server starts");
            let mut config = BrowserConfig::builder()
                .chrome_executable(chrome_path())
                .new_headless_mode()
                .user_data_dir(profile.path())
                .window_size(1280, 800)
                .launch_timeout(Duration::from_secs(30))
                .request_timeout(Duration::from_secs(30))
                .arg("--no-first-run")
                .arg("--no-default-browser-check")
                .arg("--disable-gpu");
            if std::env::var_os("CI").is_some() && cfg!(target_os = "linux") {
                config = config.no_sandbox();
            }
            let config = config.build().expect("a browser config");
            let (browser, mut handler) = Browser::launch(config).await.expect("Chrome starts");
            tokio::spawn(async move { while handler.next().await.is_some() {} });
            let page = browser.new_page("about:blank").await.expect("a page");
            let problems = Arc::new(Mutex::new(Vec::new()));
            listen(&page, problems.clone()).await;
            page.execute(AddScriptToEvaluateOnNewDocumentParams::new(CSP_LISTENER))
                .await
                .expect("the CSP listener");
            (addr, browser, page, problems)
        });
        Session {
            rt,
            addr,
            browser: Some(browser),
            page,
            problems,
            name: name.to_string(),
            media: ("light".into(), false, false),
            _profile: profile,
        }
    }

    /// `http://127.0.0.1:<port><path>`.
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    /// The page, for a DevTools command the helpers do not cover (`page().execute(...)` inside
    /// [`Session::block_on`]).
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Runs `future` on the session's runtime.
    pub fn block_on<F: std::future::Future>(&self, future: F) -> F::Output {
        self.rt.block_on(future)
    }

    fn set_media(&mut self) {
        let (scheme, forced, reduced) = self.media.clone();
        let features = vec![
            MediaFeature::new("prefers-color-scheme", scheme),
            MediaFeature::new("forced-colors", if forced { "active" } else { "none" }),
            MediaFeature::new(
                "prefers-reduced-motion",
                if reduced { "reduce" } else { "no-preference" },
            ),
        ];
        let params = SetEmulatedMediaParams::builder().features(features).build();
        self.rt
            .block_on(self.page.execute(params))
            .expect("emulated media");
    }

    /// Opens a gallery page (`/widgets/buttons`) in `view` and waits until it is ready (the
    /// gallery's `data-gallery-ready`); checks that the gallery was built from this checkout.
    pub fn open(&mut self, path: &str, view: View) {
        self.navigate(&view.url_path(path), view);
        self.wait_until(
            "document.documentElement.dataset.galleryReady === '1'",
            20_000,
        );
        let root: String = self.eval("document.documentElement.dataset.galleryRoot || ''");
        let want = repo_root().join("crates").join("aba-gallery");
        let same = |a: &str, b: &str| {
            let n = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_lowercase();
            n(a) == n(b)
        };
        assert!(
            same(&root, &want.to_string_lossy()) || std::env::var_os("ABA_GALLERY_DIST").is_some(),
            "the gallery's dist was built from {root}, not from this checkout ({}): another clone's \
             build raced this one in the shared target folder; build it again (trunk build)",
            want.display()
        );
    }

    /// Opens any page of the test server (a maud page: `/maud/chips`) in `view` and waits for
    /// its load event. The view's query is added, as for the gallery.
    pub fn open_page(&mut self, path: &str, view: View) {
        self.navigate(&view.url_path(path), view);
    }

    /// Opens `path` exactly as given (no query added), in the current view.
    pub fn open_raw(&mut self, path: &str) {
        let url = self.url(path);
        self.rt
            .block_on(self.page.goto(url.as_str()))
            .unwrap_or_else(|e| panic!("open {url}: {e}"));
        self.wait_until("document.readyState === 'complete'", 10_000);
    }

    fn navigate(&mut self, path: &str, view: View) {
        self.clear_problems();
        let mobile = view.width < 900;
        let metrics = SetDeviceMetricsOverrideParams::new(
            i64::from(view.width),
            i64::from(view.height),
            1.0,
            mobile,
        );
        self.rt
            .block_on(self.page.execute(metrics))
            .expect("the viewport");
        self.media.0 = if view.scheme == "dark" {
            "dark"
        } else {
            "light"
        }
        .to_string();
        self.set_media();
        self.open_raw(path);
    }

    /// Emulates `forced-colors: active` (Windows high contrast) or turns it off again.
    pub fn forced_colors(&mut self, on: bool) {
        self.media.1 = on;
        self.set_media();
    }

    /// Emulates `prefers-reduced-motion: reduce` or turns it off again.
    pub fn reduced_motion(&mut self, on: bool) {
        self.media.2 = on;
        self.set_media();
    }

    /// Reloads the page and waits for its load event.
    pub fn reload(&mut self) {
        self.clear_problems();
        self.rt.block_on(self.page.reload()).expect("reload");
        self.wait_until("document.readyState === 'complete'", 10_000);
    }

    /// The value of a JavaScript expression (it must be JSON: use `!!x`, `String(x)`, `x ?? null`).
    pub fn eval<T: DeserializeOwned>(&self, expression: &str) -> T {
        let value = self.eval_json(expression);
        serde_json::from_value(value.clone())
            .unwrap_or_else(|e| panic!("eval `{expression}` gave {value}: {e}"))
    }

    /// The value of a JavaScript expression as JSON (`null` for `undefined`).
    pub fn eval_json(&self, expression: &str) -> serde_json::Value {
        let result = self
            .rt
            .block_on(self.page.evaluate(expression))
            .unwrap_or_else(|e| panic!("eval `{expression}`: {e}"));
        result.value().cloned().unwrap_or(serde_json::Value::Null)
    }

    /// Waits until a JavaScript condition is true (polled every 50 ms), else panics.
    pub fn wait_until(&self, condition: &str, timeout_ms: u64) {
        let start = Instant::now();
        let check = format!("!!({condition})");
        loop {
            let ok = self
                .rt
                .block_on(self.page.evaluate(check.as_str()))
                .ok()
                .and_then(|r| r.value().and_then(serde_json::Value::as_bool))
                .unwrap_or(false);
            if ok {
                return;
            }
            if start.elapsed() > Duration::from_millis(timeout_ms) {
                panic!(
                    "waited {timeout_ms} ms for `{condition}`; problems so far: {:?}",
                    self.problems()
                );
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Waits until an element matches `selector`.
    pub fn wait_for(&self, selector: &str, timeout_ms: u64) {
        self.wait_until(
            &format!("document.querySelector({}) !== null", js_string(selector)),
            timeout_ms,
        );
    }

    /// Waits `ms` milliseconds (a timer of the page runs meanwhile).
    pub fn sleep_ms(&self, ms: u64) {
        std::thread::sleep(Duration::from_millis(ms));
    }

    /// How many elements match `selector`.
    pub fn count(&self, selector: &str) -> usize {
        self.eval(&format!(
            "document.querySelectorAll({}).length",
            js_string(selector)
        ))
    }

    /// Whether an element matches `selector`.
    pub fn exists(&self, selector: &str) -> bool {
        self.count(selector) > 0
    }

    /// The trimmed text of the first element matching `selector`.
    pub fn text(&self, selector: &str) -> String {
        self.eval(&format!(
            "(() => {{ const e = document.querySelector({s}); if (!e) throw new Error('no element ' + {s}); return e.textContent.trim().replace(/\\s+/g, ' '); }})()",
            s = js_string(selector)
        ))
    }

    /// An attribute of the first element matching `selector` (`None` when it has none).
    pub fn attr(&self, selector: &str, name: &str) -> Option<String> {
        self.eval(&format!(
            "(() => {{ const e = document.querySelector({s}); if (!e) throw new Error('no element ' + {s}); return e.getAttribute({n}); }})()",
            s = js_string(selector),
            n = js_string(name)
        ))
    }

    /// The outer HTML of the first element matching `selector` (for `aba_contract::assert_fixture`).
    pub fn outer_html(&self, selector: &str) -> String {
        self.eval(&format!(
            "(() => {{ const e = document.querySelector({s}); if (!e) throw new Error('no element ' + {s}); return e.outerHTML; }})()",
            s = js_string(selector)
        ))
    }

    fn element(&self, selector: &str) -> chromiumoxide::element::Element {
        self.rt
            .block_on(self.page.find_element(selector))
            .unwrap_or_else(|e| panic!("no element {selector}: {e}"))
    }

    /// Clicks the middle of the first element matching `selector` (scrolled into view first), as
    /// a mouse does.
    pub fn click(&self, selector: &str) {
        let element = self.element(selector);
        self.rt
            .block_on(element.click())
            .unwrap_or_else(|e| panic!("click {selector}: {e}"));
    }

    /// Puts the focus on the first element matching `selector` (as a script does: no
    /// `:focus-visible` from a key).
    pub fn focus(&self, selector: &str) {
        let element = self.element(selector);
        self.rt
            .block_on(element.focus())
            .unwrap_or_else(|e| panic!("focus {selector}: {e}"));
    }

    /// Presses a key on whatever has the focus: `Tab`, `Shift+Tab`, `Enter`, `Escape`, ` `
    /// (Space), `ArrowLeft`, `Home`, `End`, `a`, `Control+a`. Modifiers: `Shift`, `Control`,
    /// `Alt`, `Meta`.
    pub fn press(&self, chord: &str) {
        let mut parts: Vec<&str> = chord.split('+').collect();
        // `+` itself, or a chord ending in `+`.
        if chord.ends_with('+') {
            parts.retain(|p| !p.is_empty());
            parts.push("+");
        }
        let key = parts.pop().unwrap_or(chord);
        let mut modifiers = 0i64;
        for m in &parts {
            modifiers |= match *m {
                "Alt" => 1,
                "Control" | "Ctrl" => 2,
                "Meta" => 4,
                "Shift" => 8,
                other => panic!("unknown modifier {other} in {chord}"),
            };
        }
        let definition = chromiumoxide::keys::get_key_definition(key)
            .unwrap_or_else(|| panic!("unknown key {key} in {chord}"));
        let text = if modifiers & (1 | 2 | 4) != 0 {
            None
        } else {
            definition
                .text
                .or_else(|| (definition.key.len() == 1).then_some(definition.key))
        };
        let event = |kind: DispatchKeyEventType| {
            let is_down = kind == DispatchKeyEventType::KeyDown;
            let mut b = DispatchKeyEventParams::builder()
                .r#type(kind)
                .key(definition.key)
                .code(definition.code)
                .windows_virtual_key_code(definition.key_code)
                .native_virtual_key_code(definition.key_code)
                .modifiers(modifiers);
            if let (Some(t), true) = (text, is_down) {
                b = b.text(t);
            }
            b.build().expect("a key event")
        };
        let down = if text.is_some() {
            DispatchKeyEventType::KeyDown
        } else {
            DispatchKeyEventType::RawKeyDown
        };
        self.rt
            .block_on(async {
                self.page.execute(event(down)).await?;
                self.page.execute(event(DispatchKeyEventType::KeyUp)).await
            })
            .unwrap_or_else(|e| panic!("press {chord}: {e}"));
    }

    /// Types `text` into whatever has the focus (as an input method does: one input event).
    pub fn type_text(&self, text: &str) {
        self.rt
            .block_on(self.page.execute(InsertTextParams::new(text)))
            .unwrap_or_else(|e| panic!("type {text}: {e}"));
    }

    /// Presses the mouse in the middle of `selector`, moves it by (`dx`, `dy`) in ten steps and
    /// lets go: a drag or a swipe (pointer events of type mouse).
    pub fn drag(&self, selector: &str, dx: f64, dy: f64) {
        let element = self.element(selector);
        self.rt
            .block_on(async {
                element.scroll_into_view().await?;
                let point = element.clickable_point().await?;
                let mouse = |kind: DispatchMouseEventType, x: f64, y: f64| {
                    let buttons = if kind == DispatchMouseEventType::MouseReleased {
                        0
                    } else {
                        1
                    };
                    DispatchMouseEventParams::builder()
                        .r#type(kind)
                        .x(x)
                        .y(y)
                        .button(MouseButton::Left)
                        .buttons(buttons)
                        .click_count(1)
                        .build()
                        .expect("a mouse event")
                };
                self.page
                    .execute(mouse(
                        DispatchMouseEventType::MousePressed,
                        point.x,
                        point.y,
                    ))
                    .await?;
                for step in 1..=10 {
                    let f = f64::from(step) / 10.0;
                    self.page
                        .execute(mouse(
                            DispatchMouseEventType::MouseMoved,
                            point.x + dx * f,
                            point.y + dy * f,
                        ))
                        .await?;
                }
                self.page
                    .execute(mouse(
                        DispatchMouseEventType::MouseReleased,
                        point.x + dx,
                        point.y + dy,
                    ))
                    .await
            })
            .unwrap_or_else(|e| panic!("drag {selector}: {e}"));
    }

    /// The element that has the focus.
    pub fn focused(&self) -> Focused {
        self.eval(FOCUSED_JS)
    }

    /// The whole accessibility tree, ignored nodes left out.
    pub fn ax_tree(&self) -> Vec<AxNode> {
        let tree = self
            .rt
            .block_on(self.page.execute(GetFullAxTreeParams::default()))
            .expect("the accessibility tree");
        tree.result
            .nodes
            .clone()
            .into_iter()
            .map(ax_node)
            .filter(|n| !n.ignored)
            .collect()
    }

    /// The accessibility node of the first element matching `selector`.
    pub fn ax_of(&self, selector: &str) -> AxNode {
        let element = self.element(selector);
        let params = GetPartialAxTreeParams::builder()
            .backend_node_id(element.backend_node_id)
            .fetch_relatives(false)
            .build();
        let tree = self
            .rt
            .block_on(self.page.execute(params))
            .unwrap_or_else(|e| panic!("the accessibility node of {selector}: {e}"));
        tree.result
            .nodes
            .clone()
            .into_iter()
            .next()
            .map(ax_node)
            .unwrap_or_else(|| panic!("no accessibility node for {selector}"))
    }

    /// Panics unless the accessibility tree holds a node with `role` and accessible `name`.
    pub fn assert_ax(&self, role: &str, name: &str) {
        let tree = self.ax_tree();
        if !tree.iter().any(|n| n.role == role && n.name == name) {
            let listed: Vec<String> = tree
                .iter()
                .filter(|n| !n.role.is_empty() && n.role != "generic" && n.role != "none")
                .map(|n| format!("{} \"{}\"", n.role, n.name))
                .collect();
            panic!("no {role} named \"{name}\" in the accessibility tree: {listed:?}");
        }
    }

    /// Console errors, uncaught exceptions and CSP violations since the page was opened.
    pub fn problems(&self) -> Vec<String> {
        let mut list = self
            .problems
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let csp: Vec<String> = self
            .rt
            .block_on(self.page.evaluate("window.__abaCsp || []"))
            .ok()
            .and_then(|r| r.into_value().ok())
            .unwrap_or_default();
        list.extend(csp.into_iter().map(|v| format!("CSP: {v}")));
        list
    }

    fn clear_problems(&self) {
        self.problems
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    /// Panics on any console error, uncaught exception or CSP violation since the page was
    /// opened.
    pub fn assert_clean(&self) {
        let problems = self.problems();
        assert!(
            problems.is_empty(),
            "the page reported problems: {problems:#?}"
        );
    }

    /// Panics when the page is wider than the viewport (`scrollWidth > clientWidth`), naming the
    /// elements that stick out.
    pub fn assert_no_overflow(&self) {
        let report = self.eval_json(OVERFLOW_JS);
        if let Some(text) = report.as_str() {
            panic!("horizontal overflow: {text}");
        }
    }

    /// Writes a screenshot of the whole page to
    /// `<target>/aba-screens/<checkout>/<test>/<name>.png` and returns its path.
    pub fn screenshot(&self, name: &str) -> PathBuf {
        let checkout = repo_root()
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "checkout".into());
        let dir = target_dir()
            .join("aba-screens")
            .join(checkout)
            .join(&self.name);
        std::fs::create_dir_all(&dir).expect("the screenshot folder");
        let file: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let path = dir.join(format!("{file}.png"));
        let png = self
            .rt
            .block_on(
                self.page
                    .screenshot(ScreenshotParams::builder().full_page(true).build()),
            )
            .unwrap_or_else(|e| panic!("screenshot {name}: {e}"));
        std::fs::write(&path, png).expect("the screenshot file");
        path
    }

    /// Opens a gallery page in every view of [`View::all`] (320, 390 and 1280 px, light and
    /// dark); in each: no console error, no CSP violation, no horizontal overflow, and a
    /// screenshot named `<page>-<view>`.
    pub fn check_page(&mut self, path: &str) {
        for view in View::all() {
            self.open(path, view);
            self.assert_clean();
            self.assert_no_overflow();
            let page = path.trim_matches('/').replace('/', "-");
            self.screenshot(&format!("{page}-{}", view.slug()));
        }
    }

    /// The cookies the browser holds for the page: `(name, value)`.
    pub fn cookies(&self) -> Vec<(String, String)> {
        self.rt
            .block_on(self.page.get_cookies())
            .expect("the cookies")
            .into_iter()
            .map(|c| (c.name, c.value))
            .collect()
    }
}

impl Default for Session {
    fn default() -> Self {
        Session::new()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(mut browser) = self.browser.take() {
            self.rt.block_on(async {
                let closing = async {
                    let _ = browser.close().await;
                    let _ = browser.wait().await;
                };
                if tokio::time::timeout(Duration::from_secs(5), closing)
                    .await
                    .is_err()
                {
                    let _ = browser.kill().await;
                }
            });
        }
        give_slot();
    }
}

/// Collects console errors and uncaught exceptions of `page` into `problems`.
async fn listen(page: &Page, problems: Arc<Mutex<Vec<String>>>) {
    page.enable_log().await.expect("the Log domain");
    page.enable_runtime().await.expect("the Runtime domain");
    let mut log = page
        .event_listener::<EventEntryAdded>()
        .await
        .expect("log events");
    let mut console = page
        .event_listener::<EventConsoleApiCalled>()
        .await
        .expect("console events");
    let mut thrown = page
        .event_listener::<EventExceptionThrown>()
        .await
        .expect("exception events");
    let sink = problems.clone();
    tokio::spawn(async move {
        while let Some(event) = log.next().await {
            if event.entry.level == LogEntryLevel::Error {
                let url = event.entry.url.clone().unwrap_or_default();
                sink.lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(format!("console: {} {url}", event.entry.text));
            }
        }
    });
    let sink = problems.clone();
    tokio::spawn(async move {
        while let Some(event) = console.next().await {
            if matches!(
                event.r#type,
                ConsoleApiCalledType::Error | ConsoleApiCalledType::Assert
            ) {
                let text: Vec<String> = event
                    .args
                    .iter()
                    .map(|a| {
                        a.value
                            .as_ref()
                            .map(|v| v.to_string())
                            .or_else(|| a.description.clone())
                            .unwrap_or_default()
                    })
                    .collect();
                sink.lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(format!("console.error: {}", text.join(" ")));
            }
        }
    });
    let sink = problems;
    tokio::spawn(async move {
        while let Some(event) = thrown.next().await {
            let details = &event.exception_details;
            let description = details
                .exception
                .as_ref()
                .and_then(|e| e.description.clone())
                .unwrap_or_default();
            sink.lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(format!("exception: {} {description}", details.text));
        }
    });
}

/// `text` as a JavaScript string literal.
pub fn js_string(text: &str) -> String {
    serde_json::to_string(text).expect("a string is JSON")
}
