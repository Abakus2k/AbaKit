//! AbaKit's browser-test harness. A test opens a [`Session`]: a fresh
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
//! built with trunk when it is missing or older than its sources ([`gallery_dist`]), under a lock
//! that test programs started side by side share, and each program serves a copy of its own
//! (`<target>/aba-dist/`); with `ABA_GALLERY_DIST` set the harness uses that folder as it is (CI
//! builds it in a step before).
//!
//! An app tests its own build with [`Session::app`]: its `dist` is served under the same CSP, and
//! its files win over the server's own routes.
//!
//! Environment: `ABA_CHROME` (the browser; else Chrome's usual place on Windows, else
//! `google-chrome`, `google-chrome-stable`, `chromium` on the PATH), `ABA_BROWSERS` (how many
//! browsers one test binary runs at once, default 2), `ABA_GALLERY_DIST`, `ABA_GALLERY_NO_BUILD`
//! (never run trunk; fail when `dist` is stale), `CARGO_TARGET_DIR` (screenshots go to
//! `<target>/aba-screens/<checkout>/<test>/`).

mod dist;
pub mod layout;
pub mod maud_pages;
pub mod pwa_demo;
pub mod server;
pub mod uilog_demo;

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
    MediaFeature, SetCpuThrottlingRateParams, SetDeviceMetricsOverrideParams,
    SetEmulatedMediaParams,
};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    GestureSourceType, InsertTextParams, MouseButton, SynthesizeTapGestureParams,
};
use chromiumoxide::cdp::browser_protocol::log::{EventEntryAdded, LogEntryLevel};
use chromiumoxide::cdp::browser_protocol::network::{
    EmulateNetworkConditionsByRuleParams, NetworkConditions, OverrideNetworkStateParams,
};
use chromiumoxide::cdp::browser_protocol::page::AddScriptToEvaluateOnNewDocumentParams;
use chromiumoxide::cdp::browser_protocol::target::SetAutoAttachParams;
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

/// The folder `ABA_GALLERY_DIST` names, to be used as it is.
fn given_dist() -> Option<Result<PathBuf, String>> {
    let dist = PathBuf::from(std::env::var_os("ABA_GALLERY_DIST")?);
    Some(if dist.join("index.html").is_file() {
        Ok(dist)
    } else {
        Err(format!(
            "ABA_GALLERY_DIST={} holds no index.html",
            dist.display()
        ))
    })
}

/// Builds the gallery of this checkout with trunk when its `dist` is missing or stale, and runs
/// `then` on the folder while no other test program can build it.
fn built_gallery<T>(then: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
    let root = repo_root();
    let gallery = root.join("crates").join("aba-gallery");
    let dist = gallery.join("dist");
    let command = format!(
        "cd {} && trunk build   (with CARGO_TARGET_DIR={})",
        gallery.display(),
        target_dir().display()
    );
    dist::locked_build(
        &gallery.join(".dist-lock"),
        &dist,
        &gallery.join(".dist-stamp"),
        || {
            gallery_sources(&root)
                .iter()
                .filter_map(|p| newest(p))
                .max()
        },
        || {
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
                Ok(())
            } else {
                Err(format!("trunk build failed ({status}); run: {command}"))
            }
        },
        then,
    )
}

/// The gallery's built `dist` folder, built with trunk first when it is missing or stale (once
/// per test binary; test programs started side by side take turns). `ABA_GALLERY_DIST` names a
/// folder to use as it is.
pub fn gallery_dist() -> PathBuf {
    static DIST: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    DIST.get_or_init(|| {
        given_dist().unwrap_or_else(|| built_gallery(|dist| Ok(dist.to_path_buf())))
    })
    .clone()
    .unwrap_or_else(|error| panic!("{error}"))
}

/// The folder the sessions of this test binary serve: a copy of the built gallery of its own, so
/// that a rebuild by another program leaves this run as it is. `ABA_GALLERY_DIST`'s folder is
/// served itself.
fn run_dist() -> PathBuf {
    /// The folder, and the lock that keeps a copy from being removed while this program lives.
    type Run = Result<(PathBuf, Option<std::fs::File>), String>;
    static RUN: OnceLock<Run> = OnceLock::new();
    match RUN.get_or_init(|| match given_dist() {
        Some(given) => given.map(|dist| (dist, None)),
        None => built_gallery(|built| {
            dist::snapshot(built, &target_dir().join("aba-dist"))
                .map(|(copy, held)| (copy, Some(held)))
                .map_err(|e| format!("a copy of the gallery's dist: {e}"))
        }),
    }) {
        Ok((dist, _)) => dist.clone(),
        Err(error) => panic!("{error}"),
    }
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

/// Where [`Session::click`] clicks: `[x, y]`, the middle of the element's first box, or a text that
/// says why it cannot (no element, not shown, covered by another element). `__SEL__` is the
/// selector as a JavaScript string; `__SCROLL__` scrolls the element to the middle of the window
/// first. A hit on the element, on something inside it, on the nearest control it sits in (an
/// icon in a button, a hidden input in its label) or on the control of the label it is part of (a
/// radio card's input covers its text) is a click on it, as a mouse makes it. So is, for a form
/// control, a hit on anything inside its own label that is not another control (0.5.2: a
/// switch's track covers its input, and a click there switches it). Any other element it sits in
/// is no hit: the page, main or a scrolling frame there means that the element is clipped (a
/// frame scrolled away from it) or takes no pointer, and the click would go to that element
/// instead.
const CLICK_POINT_JS: &str = r##"(() => {
  const e = document.querySelector(__SEL__);
  if (!e) return "no element " + __SEL__;
  if (__SCROLL__) e.scrollIntoView({ block: "center", inline: "center" });
  const box = [...e.getClientRects()].find(r => r.width > 0 && r.height > 0);
  if (!box) return "the element " + __SEL__ + " is not shown (no box)";
  const x = box.left + box.width / 2, y = box.top + box.height / 2;
  if (x < 0 || y < 0 || x > innerWidth || y > innerHeight) {
    return "the middle of " + __SEL__ + " is outside the window at (" + Math.round(x) + ", " + Math.round(y) + ")";
  }
  const top = document.elementFromPoint(x, y);
  const label = e.closest("label");
  const control = e.closest("a, button, label, summary, select, [role=button], [role=tab], " +
    "[role=option], [role=switch], [role=checkbox], [role=radio], [role=menuitem], " +
    "[tabindex]:not([tabindex='-1'])");
  // A form control's own label: a hit inside it (a switch's track over the input) clicks the
  // control, unless the hit is on another control in the label (a link in its text).
  const own = label && label.control === e && top && label.contains(top) &&
    (() => { const c = top.closest("a, button, input, select, textarea, summary, label");
             return c === label || c === e; })();
  if (top && (top === e || e.contains(top) || (top !== e && top === control) ||
      (label && label.control === top) || own)) {
    return [x, y];
  }
  const name = (n) => !n ? "nothing" : n.tagName.toLowerCase() + (n.id ? "#" + n.id : "") +
    (typeof n.className === "string" && n.className.trim() ? "." + n.className.trim().split(/\s+/).join(".") : "");
  let path = name(top);
  for (let p = top && top.parentElement, i = 0; p && i < 2; p = p.parentElement, i++) path += " in " + name(p);
  return "covered by " + path + " at (" + Math.round(x) + ", " + Math.round(y) + ")";
})()"##;

/// The `name=value` rows of a maud gallery page's "posted" state.
const POSTED_JS: &str = "[...document.querySelectorAll(\"[data-state='posted'] .row\")]\
    .map(r => r.querySelector('.row-title').textContent + '=' + r.querySelector('.row-value').textContent)";

/// The words of 16 characters or less inside the elements matching `__SEL__` that are broken
/// across two lines: scripts/measure-layout.ps1's probe. A break right after a hyphen (`line-up`,
/// `Wochen-Ende`) or a soft hyphen is where a word may break and is not counted: each part up to
/// and with its hyphen is checked on its own.
const BROKEN_WORDS_JS: &str = r#"(() => {
  const found = [];
  // A hyphen, a soft hyphen, the hyphen U+2010 and the en dash: a word may break after one.
  const HY = "-" + String.fromCharCode(0xad, 0x2010, 0x2013);
  document.querySelectorAll(__SEL__).forEach(scope => {
    const walker = document.createTreeWalker(scope, NodeFilter.SHOW_TEXT);
    for (let node; (node = walker.nextNode());) {
      const words = /\S+/g;
      for (let m; (m = words.exec(node.nodeValue));) {
        if (m[0].length > 16) continue;
        const parts = new RegExp("[^" + HY + "]+[" + HY + "]*|[" + HY + "]+", "g");
        for (let p; (p = parts.exec(m[0]));) {
          const range = document.createRange();
          range.setStart(node, m.index + p.index);
          range.setEnd(node, m.index + p.index + p[0].length);
          const tops = new Set([...range.getClientRects()].filter(q => q.width > 0).map(q => Math.round(q.top)));
          if (tops.size > 1) { found.push(m[0]); break; }
        }
      }
    }
  });
  return found;
})()"#;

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

/// The running test's name (its thread's).
fn test_name() -> String {
    std::thread::current()
        .name()
        .unwrap_or("session")
        .rsplit("::")
        .next()
        .unwrap_or("session")
        .to_string()
}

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
    /// The view whose size is emulated (the last one opened), so a screenshot can put it back.
    view: Option<View>,
    /// How many page loads (`goto` and `reload`) this session has made, named in a panic.
    loads: u32,
    /// How long a page load, and the wait for its load event, may take before it panics.
    load_timeout: Duration,
    _profile: tempfile::TempDir,
}

/// How long a page load may take before the test panics: a load that never finishes
/// fails with the address and the load count instead of hanging the test.
const LOAD_TIMEOUT: Duration = Duration::from_secs(30);

impl Session {
    /// A session named after the running test (its thread's name).
    pub fn new() -> Session {
        Session::named(&test_name())
    }

    /// A session whose screenshots go to `<target>/aba-screens/<checkout>/<name>/`.
    pub fn named(name: &str) -> Session {
        Session::serving(name, run_dist(), server::Precedence::Routes)
    }

    /// A session on an app's own build (0.11.0): `dist` is served under the production CSP with
    /// aba-kit's `/aba/` routes, and a file of `dist` wins over every route of the test server
    /// ([`server::Precedence::Dist`]), so the app's own service worker, manifest and
    /// `/aba/pwa.js` are the ones it built. Named after the running test, as [`Session::new`].
    pub fn app(dist: impl Into<PathBuf>) -> Session {
        let dist = dist.into();
        assert!(
            dist.join("index.html").is_file(),
            "{} holds no index.html: build the app first",
            dist.display()
        );
        Session::serving(&test_name(), dist, server::Precedence::Dist)
    }

    fn serving(name: &str, dist: PathBuf, precedence: server::Precedence) -> Session {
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
            let addr = server::start_with(dist, 0, precedence)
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
                // A test of sounds is not heard in the room.
                .arg("--mute-audio")
                // The shared domain is this test server too: two apps on two host names, and no
                // test ever asks the real one.
                .arg(("host-resolver-rules", "MAP *.abaserver.net 127.0.0.1"))
                .arg("--disable-gpu");
            if std::env::var_os("CI").is_some() && cfg!(target_os = "linux") {
                config = config.no_sandbox();
            }
            let config = config.build().expect("a browser config");
            let (browser, mut handler) = Browser::launch(config).await.expect("Chrome starts");
            tokio::spawn(async move { while handler.next().await.is_some() {} });
            let page = browser.new_page("about:blank").await.expect("a page");
            // chromiumoxide attaches to every target the page starts with "wait for the
            // debugger" on; a service worker is then never resumed, so its registration stays
            // pending for ever. The page's own targets start at once instead (0.5.1).
            let attach = SetAutoAttachParams::builder()
                .auto_attach(true)
                .wait_for_debugger_on_start(false)
                .flatten(true)
                .build()
                .expect("auto-attach settings");
            page.execute(attach).await.expect("auto-attach settings");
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
            view: None,
            loads: 0,
            load_timeout: LOAD_TIMEOUT,
            _profile: profile,
        }
    }

    /// `http://127.0.0.1:<port><path>`.
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    /// Starts the test server once more on a port of its own, as a second app on this computer, and
    /// answers its address (`http://127.0.0.1:<port>`) for [`Session::open_url`]. It runs as long as
    /// the session.
    pub fn second_app(&self) -> String {
        let addr = self
            .rt
            .block_on(server::start(run_dist(), 0))
            .expect("the second test server starts");
        format!("http://{addr}")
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
        self.goto(&url);
    }

    /// Opens any address exactly as given (a deployed copy of an app: `https://...`), with the
    /// view's width, height and colour scheme emulated (no query added: the page reads its own
    /// settings), and waits for its load event. The problems are cleared as for [`Session::open`]
    /// (0.5.1).
    pub fn open_url(&mut self, url: &str, view: View) {
        self.emulate(view);
        self.goto(url);
    }

    /// How long a page load may take before it panics (30 s by default).
    pub fn set_load_timeout(&mut self, timeout: Duration) {
        self.load_timeout = timeout;
    }

    /// How many page loads this session has made (`open*` and `reload`). Chrome keeps 50 history
    /// entries per tab; a long test keeps a session under that (docs/conventions.md section 10).
    pub fn loads(&self) -> u32 {
        self.loads
    }

    fn goto(&mut self, url: &str) {
        self.loads += 1;
        let (limit, loads) = (self.load_timeout, self.loads);
        let opened = self
            .rt
            .block_on(async { tokio::time::timeout(limit, self.page.goto(url)).await });
        match opened {
            Err(_) => panic!(
                "open {url}: no answer within {limit:?} (page load {loads} of this session); \
                 the load never finished"
            ),
            Ok(Err(e)) => panic!("open {url}: {e} (page load {loads} of this session)"),
            Ok(Ok(_)) => {}
        }
        self.wait_loaded_page(url);
    }

    /// Waits for the load event of the page just opened, within the load timeout; a page that
    /// stays loading panics with its address and the load count.
    fn wait_loaded_page(&self, url: &str) {
        let limit = u64::try_from(self.load_timeout.as_millis()).unwrap_or(u64::MAX);
        if !self.poll_until("document.readyState === 'complete'", limit) {
            panic!(
                "open {url}: the load event did not come within {:?} (page load {} of this session); \
                 problems so far: {:?}",
                self.load_timeout,
                self.loads,
                self.problems()
            );
        }
    }

    fn navigate(&mut self, path: &str, view: View) {
        self.emulate(view);
        self.open_raw(path);
    }

    /// The view's viewport and colour scheme, and the problems cleared, before a page opens.
    fn emulate(&mut self, view: View) {
        self.clear_problems();
        self.set_size(view);
        self.view = Some(view);
        self.media.0 = if view.scheme == "dark" {
            "dark"
        } else {
            "light"
        }
        .to_string();
        self.set_media();
    }

    /// The view's width and height as the page's viewport (a phone's below 900 px).
    fn set_size(&self, view: View) {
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
    }

    /// Takes the page offline (`true`: every request of the page fails as without a network, a
    /// service worker's answers still come) or back online, as DevTools' "Offline" does (0.5.1).
    pub fn offline(&mut self, on: bool) {
        // The requests (every one: an empty pattern) and `navigator.onLine` with its events.
        let requests = EmulateNetworkConditionsByRuleParams::new(
            on,
            vec![NetworkConditions::new("", 0.0, -1.0, -1.0)],
        );
        let state = OverrideNetworkStateParams::new(on, 0.0, -1.0, -1.0);
        let rules = self.rt.block_on(async {
            self.page.execute(requests).await?;
            self.page.execute(state).await
        });
        if let Err(error) = rules {
            // A Chrome older than the two commands has only the one they replace.
            #[allow(deprecated)]
            let old =
                chromiumoxide::cdp::browser_protocol::network::EmulateNetworkConditionsParams::new(
                    on, 0.0, -1.0, -1.0,
                );
            self.rt
                .block_on(self.page.execute(old))
                .unwrap_or_else(|e| panic!("offline({on}): {error}; the older command: {e}"));
        }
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

    /// Slows the page's processor down by `rate` (4 to 6 is about a phone); 1 is the full speed.
    pub fn slow_down(&self, rate: f64) {
        self.rt
            .block_on(self.page.execute(SetCpuThrottlingRateParams::new(rate)))
            .unwrap_or_else(|e| panic!("slow_down({rate}): {e}"));
    }

    /// Reloads the page and waits for its load event.
    pub fn reload(&mut self) {
        self.clear_problems();
        self.loads += 1;
        let (limit, loads) = (self.load_timeout, self.loads);
        match self
            .rt
            .block_on(async { tokio::time::timeout(limit, self.page.reload()).await })
        {
            Err(_) => {
                panic!("reload: no answer within {limit:?} (page load {loads} of this session)")
            }
            Ok(Err(e)) => panic!("reload: {e} (page load {loads} of this session)"),
            Ok(Ok(_)) => {}
        }
        self.wait_loaded_page("(reload)");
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
        if !self.poll_until(condition, timeout_ms) {
            panic!(
                "waited {timeout_ms} ms for `{condition}`; problems so far: {:?}",
                self.problems()
            );
        }
    }

    /// Polls a JavaScript condition every 50 ms; false when `timeout_ms` passed first.
    fn poll_until(&self, condition: &str, timeout_ms: u64) -> bool {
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
                return true;
            }
            if start.elapsed() > Duration::from_millis(timeout_ms) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Waits until a JavaScript condition is true on a page that is parsed to the end
    /// (`document.readyState` is `complete`). After a click that loads a new page (a form post, a
    /// link) a server's answer can show its first part while a later part is still being parsed:
    /// a wait for one element of it, then a read of a later one, races the parser (seen on the
    /// Linux CI). Use this, not [`Session::wait_until`], for what a new page shows (0.5.1).
    pub fn wait_loaded(&self, condition: &str, timeout_ms: u64) {
        self.wait_until(
            &format!("document.readyState === 'complete' && !!({condition})"),
            timeout_ms,
        );
    }

    /// The `name=value` rows of the "posted" state a maud gallery page answers a form with (in
    /// page order; empty when the page shows none).
    pub fn posted(&self) -> Vec<String> {
        self.eval(POSTED_JS)
    }

    /// Waits until the page is the answer to a post that sent exactly `rows` (`name=value`), parsed
    /// to the end ([`Session::wait_loaded`]). The page before may be an answer too, so this waits
    /// for the new one.
    pub fn wait_posted(&self, rows: &[&str]) {
        let want = serde_json::to_string(rows).expect("rows as JSON");
        self.wait_loaded(
            &format!(
                "document.querySelector(\"[data-state='posted']\") !== null && JSON.stringify({POSTED_JS}) === {}",
                js_string(&want)
            ),
            5_000,
        );
    }

    /// The words of 16 characters or less inside the elements matching `selector` that are broken
    /// across two lines (scripts/measure-layout.ps1's probe; a break right after a hyphen is
    /// allowed). Empty when every word is whole (0.5.1).
    pub fn broken_words(&self, selector: &str) -> Vec<String> {
        self.eval(&BROKEN_WORDS_JS.replace("__SEL__", &js_string(selector)))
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

    /// Clicks the middle of the first element matching `selector`, as a mouse does. Only when the
    /// element is the topmost one there: when it is outside the window or something else covers
    /// it (on a phone the fixed tab bar covers the bottom of the page), it is scrolled to the
    /// middle of the window first, and if it is still covered the click is refused with a panic
    /// that names the covering element, instead of landing on whatever is on top (0.5.1).
    pub fn click(&self, selector: &str) {
        let point = |scroll: bool| {
            let js = CLICK_POINT_JS
                .replace("__SEL__", &js_string(selector))
                .replace("__SCROLL__", if scroll { "true" } else { "false" });
            self.eval_json(&js)
        };
        let mut at = point(false);
        if !at.is_array() {
            at = point(true);
        }
        let xy = match at.as_array() {
            Some(xy) if xy.len() == 2 => (
                xy[0].as_f64().unwrap_or_default(),
                xy[1].as_f64().unwrap_or_default(),
            ),
            _ => panic!(
                "click {selector}: {}",
                at.as_str().map_or_else(|| at.to_string(), str::to_string)
            ),
        };
        self.mouse_click(xy.0, xy.1)
            .unwrap_or_else(|e| panic!("click {selector}: {e}"));
    }

    /// A left click at (`x`, `y`) in the window: the mouse moves there, is pressed and let go.
    fn mouse_click(&self, x: f64, y: f64) -> Result<(), chromiumoxide::error::CdpError> {
        let mouse = |kind: DispatchMouseEventType| {
            let moved = kind == DispatchMouseEventType::MouseMoved;
            let pressed = kind == DispatchMouseEventType::MousePressed;
            let mut b = DispatchMouseEventParams::builder().r#type(kind).x(x).y(y);
            if !moved {
                b = b
                    .button(MouseButton::Left)
                    .buttons(i64::from(pressed))
                    .click_count(1);
            }
            b.build().expect("a mouse event")
        };
        self.rt.block_on(async {
            self.page
                .execute(mouse(DispatchMouseEventType::MouseMoved))
                .await?;
            self.page
                .execute(mouse(DispatchMouseEventType::MousePressed))
                .await?;
            self.page
                .execute(mouse(DispatchMouseEventType::MouseReleased))
                .await?;
            Ok(())
        })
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

    /// The middle of the first element at `selector` in the window, after it was scrolled to the
    /// middle of the window.
    pub fn middle(&self, selector: &str) -> (f64, f64) {
        let at: Vec<f64> = self.eval(&format!(
            "(() => {{ const t = document.querySelector({}); t.scrollIntoView({{ block: 'center' }}); \
             const r = t.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }})()",
            js_string(selector)
        ));
        (at[0], at[1])
    }

    /// Moves the mouse to the middle of `selector` (a hover; no button pressed). Note that
    /// [`Session::screenshot`] clears the pointer's hover: take a shot of a hover-shown tip after
    /// showing it by focus instead.
    pub fn hover(&self, selector: &str) {
        let (x, y) = self.middle(selector);
        self.move_mouse(x, y);
    }

    /// Moves the mouse to the point (`x`, `y`) of the window (no button pressed).
    pub fn move_mouse(&self, x: f64, y: f64) {
        let event = DispatchMouseEventParams::builder()
            .r#type(DispatchMouseEventType::MouseMoved)
            .x(x)
            .y(y)
            .build()
            .expect("a mouse event");
        self.rt
            .block_on(self.page.execute(event))
            .unwrap_or_else(|e| panic!("move the mouse to {x},{y}: {e}"));
    }

    /// A finger's tap on the middle of `selector`: a synthesized touch gesture (`touchstart`,
    /// `pointerdown`, `pointerup`, `touchend` of pointer type touch). chromiumoxide 0.9.1 cannot
    /// send a `TouchEnd`, so the browser makes the gesture itself; headless Chrome follows it with
    /// no `click`, so a control that acts on `click` is tapped with [`Session::touch_click`].
    pub fn tap(&self, selector: &str) {
        let (x, y) = self.middle(selector);
        let gesture = SynthesizeTapGestureParams::builder()
            .x(x)
            .y(y)
            .gesture_source_type(GestureSourceType::Touch)
            .build()
            .expect("a tap");
        self.rt
            .block_on(self.page.execute(gesture))
            .unwrap_or_else(|e| panic!("tap {selector}: {e}"));
    }

    /// A tap on `selector` as a page that acts on `click` sees it: the `pointerdown` and the
    /// `pointerup` of pointer type touch in the middle of the element, then its `click` (what a
    /// phone sends; headless Chrome's own tap gesture sends none, see [`Session::tap`]).
    pub fn touch_click(&self, selector: &str) {
        let (x, y) = self.middle(selector);
        let _: bool = self.eval(&format!(
            "(() => {{ const t = document.querySelector({sel}); \
             for (const type of ['pointerdown', 'pointerup']) {{ \
             t.dispatchEvent(new PointerEvent(type, {{ bubbles: true, pointerType: 'touch', isPrimary: true, clientX: {x}, clientY: {y} }})); }} \
             t.click(); return true; }})()",
            sel = js_string(selector)
        ));
    }

    /// A touch swipe on `selector`: a `pointerdown` of type touch 20 px inside its start edge,
    /// `ms` milliseconds later a `pointerup` (`dx`, `dy`) px away. Pointer events, dispatched by a
    /// script (a swipe of the same speed as a hand is the page's `ms` rule to judge).
    pub fn swipe(&self, selector: &str, dx: f64, dy: f64, ms: u64) {
        self.swipe_as(selector, dx, dy, ms, "touch");
    }

    /// [`Session::swipe`] with another pointer type (`touch`, `pen` or `mouse`).
    pub fn swipe_as(&self, selector: &str, dx: f64, dy: f64, ms: u64, pointer_type: &str) {
        let target = format!("document.querySelector({})", js_string(selector));
        self.eval_json(&format!(
            "(() => {{ const t = {target}; const r = t.getBoundingClientRect(); \
             window.__swipe = {{ t, x: r.left + 20, y: r.top + r.height / 2 }}; \
             t.dispatchEvent(new PointerEvent('pointerdown', {{ bubbles: true, pointerType: {kind}, isPrimary: true, clientX: window.__swipe.x, clientY: window.__swipe.y }})); }})()",
            kind = js_string(pointer_type)
        ));
        self.sleep_ms(ms);
        self.eval_json(&format!(
            "(() => {{ const w = window.__swipe; w.t.dispatchEvent(new PointerEvent('pointerup', {{ bubbles: true, pointerType: {kind}, isPrimary: true, clientX: w.x + ({dx}), clientY: w.y + ({dy}) }})); }})()",
            kind = js_string(pointer_type)
        ));
        self.sleep_ms(60);
    }

    /// Sends one command of the DevTools protocol as it is, for what the typed ones cannot say.
    fn send_raw(&self, method: &'static str, params: serde_json::Value) {
        let command = RawCommand { method, params };
        self.rt
            .block_on(self.page.execute(command))
            .unwrap_or_else(|e| panic!("{method}: {e}"));
    }

    /// The fingers on the screen now: real touch input, which the browser turns into pointer
    /// events, scrolling, `contextmenu` and clicks as on a phone. More points than before put
    /// fingers down, the same number moves them, none lifts them all.
    pub fn touch(&self, before: usize, points: &[(f64, f64)]) {
        let kind = match points.len() {
            0 => "touchEnd",
            n if n > before => "touchStart",
            _ => "touchMove",
        };
        let points: Vec<_> = points
            .iter()
            .enumerate()
            .map(|(id, (x, y))| serde_json::json!({ "x": x, "y": y, "id": id }))
            .collect();
        self.send_raw(
            "Input.dispatchTouchEvent",
            serde_json::json!({ "type": kind, "touchPoints": points }),
        );
    }

    /// Holds `key` down (`Enter` or ` `), with the repeats a real keyboard sends, for `ms`
    /// milliseconds and lets it go.
    pub fn hold_key(&self, key: &str, ms: u64) {
        let definition = chromiumoxide::keys::get_key_definition(key)
            .unwrap_or_else(|| panic!("unknown key {key}"));
        let event = |kind: &str, repeat: bool| {
            let mut params = serde_json::json!({
                "type": kind, "key": definition.key, "code": definition.code,
                "windowsVirtualKeyCode": definition.key_code, "autoRepeat": repeat,
            });
            if kind == "keyDown" {
                params["text"] = definition.text.unwrap_or(definition.key).into();
            }
            self.send_raw("Input.dispatchKeyEvent", params);
        };
        let start = std::time::Instant::now();
        event("keyDown", false);
        while start.elapsed() < Duration::from_millis(ms) {
            self.sleep_ms(50);
            event("keyDown", true);
        }
        event("keyUp", false);
    }

    /// Presses a mouse button (`left` or `right`) at a point, or lets it go.
    pub fn mouse_button(&self, button: &str, (x, y): (f64, f64), down: bool) {
        self.send_raw(
            "Input.dispatchMouseEvent",
            serde_json::json!({
                "type": if down { "mousePressed" } else { "mouseReleased" },
                "x": x, "y": y, "button": button, "clickCount": 1,
            }),
        );
    }

    /// Adds a script that runs in every page of this session before the page's own code (a stub, a
    /// probe of the first frame). It stays for the pages opened after it.
    pub fn add_init_script(&self, script: &str) {
        self.rt
            .block_on(
                self.page
                    .execute(AddScriptToEvaluateOnNewDocumentParams::new(script)),
            )
            .unwrap_or_else(|e| panic!("init script: {e}"));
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

    /// [`Session::assert_clean`], except for the problems that contain one of `allowed` (a test
    /// bed without the app's backend: `"/api/"`). An allowed text that matched nothing is fine
    /// (0.5.1).
    pub fn assert_clean_except(&self, allowed: &[&str]) {
        let problems: Vec<String> = self
            .problems()
            .into_iter()
            .filter(|p| !allowed.iter().any(|a| p.contains(a)))
            .collect();
        assert!(
            problems.is_empty(),
            "the page reported problems (other than {allowed:?}): {problems:#?}"
        );
    }

    /// [`Session::assert_clean`], except for a failed load of one of `paths` (0.5.2): only the
    /// browser's own "Failed to load resource" console line whose address names one of them is
    /// skipped (a test bed without the app's backend: `&["/api/savefile"]`). A CSP violation, an
    /// exception or a console error that names the same path still fails, which
    /// [`Session::assert_clean_except`] lets through.
    pub fn assert_clean_except_loads(&self, paths: &[&str]) {
        let problems: Vec<String> = self
            .problems()
            .into_iter()
            .filter(|p| !is_failed_load_of(p, paths))
            .collect();
        assert!(
            problems.is_empty(),
            "the page reported problems (other than a failed load of {paths:?}): {problems:#?}"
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
    /// `<target>/aba-screens/<checkout>/<test>/<name>.png` and returns its path. The page keeps
    /// its view afterwards (0.5.2): chromiumoxide's whole-page capture ends by clearing the
    /// emulated size, so later checks ran at the headless window's size (1264 px wide after a
    /// shot of a 320 px view); the view's size is put back right after the shot.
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
        if let Some(view) = self.view {
            self.set_size(view);
        }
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

/// Whether `problem` is the browser's "Failed to load resource" line for an address whose path
/// is one of `paths` (its query and fragment aside), or lies under one that ends in `/`.
fn is_failed_load_of(problem: &str, paths: &[&str]) -> bool {
    let Some(rest) = problem.strip_prefix("console: Failed to load resource") else {
        return false;
    };
    let url = rest.rsplit(' ').next().unwrap_or_default();
    let path = match url.split_once("://") {
        Some((_, after)) => after.find('/').map_or("/", |at| &after[at..]),
        None => url,
    };
    let path = path.split(['?', '#']).next().unwrap_or(path);
    paths
        .iter()
        .any(|p| path == *p || (p.ends_with('/') && path.starts_with(p)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_failed_load_of_a_named_path_is_skipped() {
        let load = "console: Failed to load resource: the server responded with a status of 404 \
                    (Not Found) http://127.0.0.1:4000/api/savefile";
        assert!(is_failed_load_of(load, &["/api/savefile"]));
        assert!(is_failed_load_of(
            &format!("{load}?v=2"),
            &["/x", "/api/savefile"]
        ));
        assert!(is_failed_load_of(load, &["/api/"]));
        // Another path, a longer one, or no prefix of a folder.
        assert!(!is_failed_load_of(load, &["/api/save"]));
        assert!(!is_failed_load_of(load, &["/api/savefile/more"]));
        // Any other problem that names the path is no failed load.
        for other in [
            "CSP: connect-src blocked http://127.0.0.1:4000/api/savefile at :0",
            "console.error: could not read /api/savefile",
            "exception: Uncaught TypeError /api/savefile",
        ] {
            assert!(!is_failed_load_of(other, &["/api/savefile"]), "{other}");
        }
    }
}

/// A command of the DevTools protocol written by hand ([`Session::touch`]): chromiumoxide 0.9.1
/// cannot send a touch event without a point, which is what lifts the fingers.
#[derive(Debug, Clone, serde::Serialize)]
struct RawCommand {
    #[serde(skip)]
    method: &'static str,
    #[serde(flatten)]
    params: serde_json::Value,
}

impl chromiumoxide::types::Method for RawCommand {
    fn identifier(&self) -> chromiumoxide::types::MethodId {
        self.method.into()
    }
}

impl chromiumoxide::types::Command for RawCommand {
    type Response = serde_json::Value;
}
