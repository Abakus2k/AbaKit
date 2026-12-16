//! An installable app that opens without its server: the manifest, the head tags, a service
//! worker, its register script and an offline page, served by the kit (`aba_kit::pwa`).
//!
//! An app describes itself once as a [`Pwa`], puts [`Pwa::head`] into its [`Shell`](crate::theme::Shell)
//! and merges [`Pwa::router`]:
//!
//! ```
//! use aba_kit::{Language, pwa::{Manifest, Push, Pwa}};
//!
//! let manifest = Manifest::new("Planner", "Planner")
//!     .unwrap()
//!     .description("Plans the day")
//!     .language(Language::English);
//! let pwa = Pwa::new(manifest)
//!     .version("a1b2c3d") // the build's git sha: a new build is a new worker and a new cache
//!     .tailnet(true)      // the offline page says the app is reachable over Tailscale only
//!     .push(
//!         Push::new("/checkin")
//!             .kind("checkin", "Check-in", "Today's check-in is open.")
//!             .fallback("checkin"),
//!     );
//!
//! let head = pwa.head().into_string(); // for Shell { head: PreEscaped(&head), .. }
//! assert!(head.contains(r#"<link rel="manifest" href="/manifest.webmanifest">"#));
//! let router: axum::Router = pwa.router(); // /manifest.webmanifest, /sw.js, /aba/pwa.js, /aba/offline.html
//! ```
//!
//! # What the worker does
//!
//! - It stores a small shell at install: the offline page, the stylesheet and boot script, the
//!   register script, the manifest and the files [`Pwa::shell_files`] names (the app's icons).
//!   A client-side app ([`Pwa::client_shell`]) also stores its `index.html` and the files it
//!   names, as a whole. A server-rendered app does not: **the offline shell is opt-in**, and
//!   without it every page stays the network's (a page of one person's data is never kept).
//! - A navigation goes to the network first. After 3.5 seconds without an answer, on a network
//!   error and on a 502 to 504 the person gets the offline page (a client-side app: its stored
//!   shell, marked with `<meta name="aba-offline">`). A form sent while offline gets the page
//!   with "Not saved" and is not retried.
//! - Never stored: `/api/*`, non-GET requests, pages of a server-rendered app, anything not in
//!   the shell. The cache name carries the version; older caches of the worker go on activate;
//!   `skipWaiting` and `clients.claim` as in the kit's design.
//!
//! # Web Push
//!
//! [`Push`] puts a table of kinds in the worker: a message carries only a kind word, the
//! title and body are written in the worker, so nothing personal travels through the push
//! service. A tap on the notification focuses a window of the app and opens [`Push::new`]'s path.
//! An app that needs more registers its own handler with [`Pwa::push_script`]: a same-origin
//! script that the worker imports and that sets `self.abaPush = (message) => ({ title, body, tag,
//! path })` (return `null` for the kind table) or adds its own listeners. The page side
//! (`AbaPwa.push.enable({ key, url })`, `AbaPwa.push.disable({ url })`) is in `/aba/pwa.js`; the
//! server side (VAPID, encrypting and sending) stays the app's.
//!
//! # Plain files
//!
//! A site that cannot link the crate (a static page, a one-file image) serves the same three
//! files from `assets/pwa/` ([`WORKER_JS`], [`REGISTER_JS`], [`OFFLINE_HTML`]) and edits only
//! the lines between their `aba:settings` markers. The router writes exactly those lines; a test
//! checks that everything else is the same text.
//!
//! The CSP of [`crate::http`] (`default-src 'self'`) already covers the manifest and the worker;
//! a site on `default-src 'none'` adds `manifest-src 'self'; worker-src 'self'; img-src 'self'`.

use std::sync::Arc;

use axum::{
    Router,
    http::header,
    response::{IntoResponse, Response},
    routing::get,
};
use maud::{Markup, html};
use serde::Serialize;

use crate::{Language, language::KitTexts};

/// Where the manifest is served.
pub const MANIFEST_PATH: &str = "/manifest.webmanifest";

/// Where the service worker is served; its scope is `/`.
pub const WORKER_PATH: &str = "/sw.js";

/// Where the register script is served.
pub const REGISTER_PATH: &str = "/aba/pwa.js";

/// Where the offline page is served.
pub const OFFLINE_PATH: &str = "/aba/offline.html";

/// The worker as a plain file, with its default settings (a site that cannot link the crate
/// copies it).
pub const WORKER_JS: &str = include_str!("../assets/pwa/sw.js");

/// The register script as a plain file.
pub const REGISTER_JS: &str = include_str!("../assets/pwa/pwa.js");

/// The offline page as a plain file.
pub const OFFLINE_HTML: &str = include_str!("../assets/pwa/offline.html");

/// The longest `short_name`: it stands under the icon on a home screen.
pub const SHORT_NAME_MAX: usize = 12;

/// The manifest colours of an app that follows the system scheme: the light `--primary` and
/// `--bg` of the default look.
pub const THEME_COLOR: &str = "#2f6b3a";
/// See [`THEME_COLOR`].
pub const BACKGROUND_COLOR: &str = "#f6f5f0";

/// What is wrong with a [`Manifest`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    /// `name` or `short_name` is empty.
    EmptyName,
    /// `short_name` is longer than [`SHORT_NAME_MAX`] letters (its length is given).
    ShortNameTooLong(usize),
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManifestError::EmptyName => {
                f.write_str("the name and the short name must not be empty")
            }
            ManifestError::ShortNameTooLong(n) => write!(
                f,
                "the short name has {n} letters; at most {SHORT_NAME_MAX} fit under the icon"
            ),
        }
    }
}

impl std::error::Error for ManifestError {}

/// One icon of the manifest.
#[derive(Debug, Clone, Serialize)]
pub struct ManifestIcon<'a> {
    /// The file's path, for example `/icon-192.png`.
    pub src: &'a str,
    /// `any` for the SVG, otherwise `192x192`.
    pub sizes: &'a str,
    /// The MIME type.
    #[serde(rename = "type")]
    pub kind: &'a str,
    /// `any` or `maskable`; never both on one file (one of the two uses would get the wrong art).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<&'a str>,
}

/// The web app manifest with the house defaults: `id`, `start_url` and `scope` `/`, display
/// `standalone`, the colours of the default look and the five-file icon set.
#[derive(Debug, Clone, Serialize)]
pub struct Manifest<'a> {
    /// `/`, set so that a later `start_url` change does not make a second app.
    pub id: &'a str,
    pub name: &'a str,
    /// At most [`SHORT_NAME_MAX`] letters.
    pub short_name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<&'a str>,
    /// `de` or `en`, from the [`Language`].
    pub lang: &'static str,
    pub start_url: &'a str,
    pub scope: &'a str,
    pub display: &'a str,
    pub theme_color: &'a str,
    pub background_color: &'a str,
    /// Only where the app needs one (`portrait`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orientation: Option<&'a str>,
    pub icons: Vec<ManifestIcon<'a>>,
    #[serde(skip)]
    language: Language,
}

impl<'a> Manifest<'a> {
    /// A manifest with the house defaults and German as the language (the kit's default).
    /// `Err` when a name is empty or `short_name` has more than [`SHORT_NAME_MAX`] letters.
    pub fn new(name: &'a str, short_name: &'a str) -> Result<Self, ManifestError> {
        if name.trim().is_empty() || short_name.trim().is_empty() {
            return Err(ManifestError::EmptyName);
        }
        let letters = short_name.chars().count();
        if letters > SHORT_NAME_MAX {
            return Err(ManifestError::ShortNameTooLong(letters));
        }
        let language = Language::default();
        Ok(Manifest {
            id: "/",
            name,
            short_name,
            description: None,
            lang: language.html_lang(),
            start_url: "/",
            scope: "/",
            display: "standalone",
            theme_color: THEME_COLOR,
            background_color: BACKGROUND_COLOR,
            orientation: None,
            icons: house_icons(),
            language,
        })
    }

    /// The same manifest with a description.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// The same manifest in `language` (`lang`, and the words of the offline page).
    pub fn language(mut self, language: Language) -> Self {
        self.lang = language.html_lang();
        self.language = language;
        self
    }

    /// The same manifest with the app's own colours (an app with its own palette, or a dark
    /// look by default).
    pub fn colors(mut self, theme_color: &'a str, background_color: &'a str) -> Self {
        self.theme_color = theme_color;
        self.background_color = background_color;
        self
    }

    /// The same manifest with a fixed orientation (`portrait`).
    pub fn orientation(mut self, orientation: &'a str) -> Self {
        self.orientation = Some(orientation);
        self
    }

    /// The same manifest with its own icon list.
    pub fn icons(mut self, icons: Vec<ManifestIcon<'a>>) -> Self {
        self.icons = icons;
        self
    }

    /// The manifest as JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a manifest is plain data")
    }
}

/// The icon set the house standard names: `icon.svg`, `icon-192.png` and `icon-512.png` (purpose
/// `any`), `icon-maskable-512.png` (purpose `maskable`).
pub fn house_icons<'a>() -> Vec<ManifestIcon<'a>> {
    let icon = |src, sizes, kind, purpose| ManifestIcon {
        src,
        sizes,
        kind,
        purpose,
    };
    vec![
        icon("/icon.svg", "any", "image/svg+xml", Some("any")),
        icon("/icon-192.png", "192x192", "image/png", Some("any")),
        icon("/icon-512.png", "512x512", "image/png", Some("any")),
        icon(
            "/icon-maskable-512.png",
            "512x512",
            "image/png",
            Some("maskable"),
        ),
    ]
}

/// The notifications of an app with Web Push: a table from a kind word to the title and body
/// the worker shows, and where a tap leads.
#[derive(Debug, Clone)]
pub struct Push<'a> {
    open: &'a str,
    icon: &'a str,
    tag: &'a str,
    fallback: Option<&'a str>,
    kinds: Vec<(&'a str, &'a str, &'a str)>,
}

impl<'a> Push<'a> {
    /// A push setup whose notifications open `open` (a path of the app, for example `/checkin`).
    pub fn new(open: &'a str) -> Self {
        Push {
            open,
            icon: "/icon-192.png",
            tag: "aba-push",
            fallback: None,
            kinds: Vec::new(),
        }
    }

    /// The words of a message of this `kind`: the notification's title and body.
    pub fn kind(mut self, kind: &'a str, title: &'a str, body: &'a str) -> Self {
        self.kinds.push((kind, title, body));
        self
    }

    /// The kind shown when a message has none, or one the table does not know (a push must
    /// always show something).
    pub fn fallback(mut self, kind: &'a str) -> Self {
        self.fallback = Some(kind);
        self
    }

    /// The notification's icon (default `/icon-192.png`).
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// The notification's tag: a second push with the same tag replaces the first (default
    /// `aba-push`).
    pub fn tag(mut self, tag: &'a str) -> Self {
        self.tag = tag;
        self
    }
}

/// An app's whole installable-app setup: what [`Pwa::head`], [`Pwa::router`] and the worker
/// are written from.
#[derive(Debug, Clone)]
pub struct Pwa<'a> {
    manifest: Manifest<'a>,
    version: &'a str,
    tailnet: bool,
    shell: Vec<&'a str>,
    client_shell: bool,
    nav_timeout_ms: u32,
    push: Option<Push<'a>>,
    push_script: Option<&'a str>,
}

impl<'a> Pwa<'a> {
    /// A setup for a public site (the offline page says "check the connection"), without Web
    /// Push, without an offline shell, version `dev`.
    pub fn new(manifest: Manifest<'a>) -> Self {
        Pwa {
            manifest,
            version: "dev",
            tailnet: false,
            shell: vec![
                "/icon.svg",
                "/icon-192.png",
                "/icon-512.png",
                "/icon-maskable-512.png",
                "/apple-touch-icon.png",
            ],
            client_shell: false,
            nav_timeout_ms: 3500,
            push: None,
            push_script: None,
        }
    }

    /// The build's version (the git sha): the cache name carries it, so a new build is a new
    /// cache and the older ones go.
    pub fn version(mut self, version: &'a str) -> Self {
        self.version = version;
        self
    }

    /// Whether the app is reachable only over Tailscale: the offline page then says so.
    pub fn tailnet(mut self, tailnet: bool) -> Self {
        self.tailnet = tailnet;
        self
    }

    /// The files the worker stores at install (default: the five icon files). A file that is
    /// not served is skipped.
    pub fn shell_files(mut self, files: &[&'a str]) -> Self {
        self.shell = files.to_vec();
        self
    }

    /// A client-side app (Leptos with trunk, a one-file site): the worker also stores its
    /// `index.html` and the files it names, as a whole, and answers an offline navigation with
    /// it. Not for a server-rendered app.
    pub fn client_shell(mut self) -> Self {
        self.client_shell = true;
        self
    }

    /// After how many milliseconds without an answer a navigation gives up (default 3500: a
    /// tailnet address can hang on a mobile network instead of failing).
    pub fn navigation_timeout_ms(mut self, ms: u32) -> Self {
        self.nav_timeout_ms = ms;
        self
    }

    /// The app has Web Push: the worker shows the notifications of `push`.
    pub fn push(mut self, push: Push<'a>) -> Self {
        self.push = Some(push);
        self
    }

    /// The app's own push handler: a same-origin script (served by the app) that the worker
    /// imports. It sets `self.abaPush = (message) => ({ title, body, tag, path })` (`null` for the
    /// table of [`Push`]) or adds listeners of its own.
    pub fn push_script(mut self, path: &'a str) -> Self {
        self.push_script = Some(path);
        self
    }

    /// The head tags: the manifest link, the SVG icon, the apple-touch-icon, the iOS title and
    /// the register script. For `Shell.head`; the shell writes the viewport and the two
    /// `theme-color` metas itself.
    pub fn head(&self) -> Markup {
        html! {
            link rel="manifest" href=(MANIFEST_PATH);
            link rel="icon" type="image/svg+xml" href="/icon.svg";
            link rel="apple-touch-icon" href="/apple-touch-icon.png";
            meta name="apple-mobile-web-app-title" content=(self.manifest.short_name);
            script src=(REGISTER_PATH) defer {}
        }
    }

    /// The manifest as JSON.
    pub fn manifest_json(&self) -> String {
        self.manifest.to_json()
    }

    /// The service worker: [`WORKER_JS`] with the settings written.
    pub fn worker_js(&self) -> String {
        let push = self.push.as_ref().map(|push| {
            let kinds: serde_json::Map<String, serde_json::Value> = push
                .kinds
                .iter()
                .map(|(kind, title, body)| {
                    (
                        (*kind).to_string(),
                        serde_json::json!({ "title": title, "body": body }),
                    )
                })
                .collect();
            serde_json::json!({ "fallback": push.fallback, "kinds": kinds })
        });
        let (open, icon, tag) = match &self.push {
            Some(push) => (push.open, push.icon, push.tag),
            None => ("/", "/icon-192.png", "aba-push"),
        };
        let config = serde_json::json!({
            "version": self.version,
            "app": self.manifest.short_name,
            "shell": self.shell,
            "clientShell": self.client_shell,
            "navTimeoutMs": self.nav_timeout_ms,
            "open": open,
            "icon": icon,
            "tag": tag,
            "push": push,
            "pushScript": self.push_script,
        });
        fill_blocks(WORKER_JS, &[format!("const CONFIG = {config};")])
    }

    /// The register script: [`REGISTER_JS`].
    pub fn register_js(&self) -> String {
        fill_blocks(
            REGISTER_JS,
            &[format!("  const SW_PATH = '{WORKER_PATH}';")],
        )
    }

    /// The offline page in the manifest's language, with the tailnet or the public wording.
    pub fn offline_html(&self) -> String {
        let lang = self.manifest.language;
        let texts = aba_core::texts(lang).maud;
        let wording = if self.tailnet {
            aba_core::fill(texts.offline_tailnet, &[("app", self.manifest.short_name)])
        } else {
            texts.offline_public.to_string()
        };
        // The opening tag only: the page's elements follow it. The language is `de` or `en`.
        let head = format!(r#"<html lang="{}">"#, lang.html_lang());
        let body = html! {
            title { (texts.offline_title) }
            main class="page" {
                div class="empty" {
                    h1 class="empty-title" { (texts.offline_title) }
                    p class="empty-text" { (wording) }
                    p class="empty-text" data-not-saved hidden { (texts.not_saved) }
                    a class="btn primary" href="" { (texts.reload) }
                }
            }
        };
        fill_blocks(OFFLINE_HTML, &[head, body.into_string()])
    }

    /// The four routes: [`MANIFEST_PATH`] (`application/manifest+json`), [`WORKER_PATH`] and
    /// [`REGISTER_PATH`] (`text/javascript`), [`OFFLINE_PATH`] (`text/html`), each with
    /// `Cache-Control: no-cache`. They are reads; merge the router like the theme's.
    pub fn router<S>(&self) -> Router<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        let served = |path: &'static str, content_type: &'static str, body: String| {
            let body: Arc<str> = body.into();
            (
                path,
                get(move || {
                    let body = Arc::clone(&body);
                    async move { answer(content_type, body.to_string()) }
                }),
            )
        };
        let routes = [
            served(
                MANIFEST_PATH,
                "application/manifest+json",
                self.manifest_json(),
            ),
            served(
                WORKER_PATH,
                "text/javascript; charset=utf-8",
                self.worker_js(),
            ),
            served(
                REGISTER_PATH,
                "text/javascript; charset=utf-8",
                self.register_js(),
            ),
            served(
                OFFLINE_PATH,
                "text/html; charset=utf-8",
                self.offline_html(),
            ),
        ];
        routes
            .into_iter()
            .fold(Router::new(), |router, (path, handler)| {
                router.route(path, handler)
            })
    }
}

/// The two headers of every answer: the type, and `no-cache` so the browser asks every time
/// (a worker that changed must reach the phone on its next online open).
fn answer(content_type: &'static str, body: String) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}

/// The marker lines of a plain file: the lines between a begin and an end marker are the
/// settings an app edits; the router writes them.
const BEGIN: &str = "aba:settings:begin";
const END: &str = "aba:settings:end";

/// `template` with the lines between each pair of markers replaced, in order, by `settings` (the
/// marker lines stay). Panics when the template has fewer pairs than `settings` (the plain files
/// are the crate's own, a test pins their shape).
fn fill_blocks(template: &str, settings: &[String]) -> String {
    let mut out = String::with_capacity(template.len() + 512);
    let mut next = settings.iter();
    let mut inside = false;
    for line in template.lines() {
        if inside {
            if line.contains(END) {
                inside = false;
                out.push_str(line);
                out.push('\n');
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
        if line.contains(BEGIN) {
            inside = true;
            let block = next.next().expect("a plain file has a block per setting");
            out.push_str(block);
            out.push('\n');
        }
    }
    assert!(
        next.next().is_none(),
        "a plain file has a block per setting"
    );
    out
}

/// `text` without the lines between the markers (and without the line ends' kind), for the
/// comparison of a served file with its plain file.
#[cfg(test)]
fn strip_blocks(text: &str) -> Vec<String> {
    let mut kept = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if inside {
            inside = !line.contains(END);
            if !inside {
                kept.push(line.to_string());
            }
        } else {
            kept.push(line.to_string());
            inside = line.contains(BEGIN);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use maud::PreEscaped;
    use tower::ServiceExt;

    use super::*;
    use crate::test_util::{body_string, header_of};
    use crate::theme;

    fn pwa(language: Language, tailnet: bool) -> Pwa<'static> {
        let manifest = Manifest::new("Planner Pro", "Planner")
            .unwrap()
            .description("Plans the day")
            .language(language);
        Pwa::new(manifest).version("a1b2c3d").tailnet(tailnet)
    }

    async fn get_path(router: Router, path: &str) -> Response {
        router
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[test]
    fn the_manifest_has_the_house_defaults() {
        let json: serde_json::Value =
            serde_json::from_str(&pwa(Language::English, false).manifest_json()).unwrap();
        assert_eq!(json["id"], "/");
        assert_eq!(json["start_url"], "/");
        assert_eq!(json["scope"], "/");
        assert_eq!(json["display"], "standalone");
        assert_eq!(json["theme_color"], "#2f6b3a");
        assert_eq!(json["background_color"], "#f6f5f0");
        assert_eq!(json["name"], "Planner Pro");
        assert_eq!(json["short_name"], "Planner");
        assert_eq!(json["description"], "Plans the day");
        assert_eq!(json["lang"], "en");
        assert!(json.get("orientation").is_none());
        let icons = json["icons"].as_array().unwrap();
        let srcs: Vec<&str> = icons.iter().map(|i| i["src"].as_str().unwrap()).collect();
        assert_eq!(
            srcs,
            [
                "/icon.svg",
                "/icon-192.png",
                "/icon-512.png",
                "/icon-maskable-512.png"
            ]
        );
        assert_eq!(icons[0]["sizes"], "any");
        assert_eq!(icons[0]["type"], "image/svg+xml");
        assert_eq!(icons[3]["purpose"], "maskable");
        for icon in icons {
            // Never one file for two uses.
            assert_ne!(icon["purpose"], "any maskable");
        }
    }

    #[test]
    fn the_manifest_lang_follows_the_language_and_the_colours_can_change() {
        let manifest = Manifest::new("App", "App")
            .unwrap()
            .colors("#141713", "#141713")
            .orientation("portrait");
        let json: serde_json::Value = serde_json::from_str(&manifest.to_json()).unwrap();
        assert_eq!(json["lang"], "de");
        assert_eq!(json["theme_color"], "#141713");
        assert_eq!(json["orientation"], "portrait");
        assert!(json.get("description").is_none());
    }

    #[test]
    fn the_short_name_is_checked() {
        assert!(Manifest::new("Twelve Letter", "twelveletter").is_ok());
        assert_eq!(
            Manifest::new("Thirteen Name", "thirteenlette").unwrap_err(),
            ManifestError::ShortNameTooLong(13)
        );
        // Letters, not bytes: twelve umlauts are twelve letters.
        assert!(Manifest::new("Umlaute", "äöüäöüäöüäöü").is_ok());
        assert_eq!(
            Manifest::new("", "x").unwrap_err(),
            ManifestError::EmptyName
        );
        assert_eq!(
            Manifest::new("x", " ").unwrap_err(),
            ManifestError::EmptyName
        );
        assert!(
            ManifestError::ShortNameTooLong(13)
                .to_string()
                .contains("13")
        );
    }

    #[test]
    fn the_head_has_the_tags_and_not_what_the_shell_writes() {
        let head = pwa(Language::English, false).head().into_string();
        assert!(head.contains(r#"<link rel="manifest" href="/manifest.webmanifest">"#));
        assert!(head.contains(r#"<link rel="icon" type="image/svg+xml" href="/icon.svg">"#));
        assert!(head.contains(r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png">"#));
        assert!(head.contains(r#"<meta name="apple-mobile-web-app-title" content="Planner">"#));
        assert!(head.contains(r#"<script src="/aba/pwa.js" defer></script>"#));
        assert!(!head.contains("viewport"));
        assert!(!head.contains("theme-color"));
        assert!(!head.contains("style="));
    }

    #[tokio::test]
    async fn the_head_goes_through_the_shell_with_one_viewport_and_one_icon() {
        let pwa = pwa(Language::English, false);
        let head = pwa.head().into_string();
        let shell = theme::Shell {
            app: "Planner",
            nav: &[theme::NavLink {
                href: "/",
                label: "Today",
            }],
            head: PreEscaped(&head),
        };
        let page = shell
            .page_in(Language::English, "Today", "/", html! {})
            .into_string();
        assert_eq!(page.matches(r#"name="viewport""#).count(), 1);
        assert!(page.contains(r#"rel="manifest""#));
        // The page names an icon, so the shell does not write the empty one.
        assert!(!page.contains("data:,"));
    }

    #[tokio::test]
    async fn the_routes_serve_the_right_types_and_never_cache() {
        let router: Router = pwa(Language::English, true).router();
        for (path, content_type) in [
            (MANIFEST_PATH, "application/manifest+json"),
            (WORKER_PATH, "text/javascript; charset=utf-8"),
            (REGISTER_PATH, "text/javascript; charset=utf-8"),
            (OFFLINE_PATH, "text/html; charset=utf-8"),
        ] {
            let response = get_path(router.clone(), path).await;
            assert_eq!(response.status(), 200, "{path}");
            assert_eq!(header_of(&response, "content-type"), content_type, "{path}");
            assert_eq!(header_of(&response, "cache-control"), "no-cache", "{path}");
        }
        let response = get_path(router.clone(), MANIFEST_PATH).await;
        let json: serde_json::Value = serde_json::from_str(&body_string(response).await).unwrap();
        assert_eq!(json["short_name"], "Planner");
        let response = get_path(router, "/aba/other.js").await;
        assert_eq!(response.status(), 404);
    }

    #[tokio::test]
    async fn the_offline_page_is_in_both_languages_and_both_wordings() {
        let cases = [
            (
                Language::English,
                true,
                "Planner runs on abaserver and is reachable only over Tailscale. Turn Tailscale on, then reload.",
                "Offline",
                "Reload",
                "Not saved.",
                "en",
            ),
            (
                Language::English,
                false,
                "Check the connection, then reload.",
                "Offline",
                "Reload",
                "Not saved.",
                "en",
            ),
            (
                Language::German,
                true,
                "Planner läuft auf abaserver und ist nur über Tailscale erreichbar.",
                "Offline",
                "Neu laden",
                "Nicht gespeichert.",
                "de",
            ),
            (
                Language::German,
                false,
                "Verbindung prüfen, dann die Seite neu laden.",
                "Offline",
                "Neu laden",
                "Nicht gespeichert.",
                "de",
            ),
        ];
        for (language, tailnet, wording, title, reload, unsaved, lang) in cases {
            let router: Router = pwa(language, tailnet).router();
            let page = body_string(get_path(router, OFFLINE_PATH).await).await;
            assert!(page.contains(wording), "{page}");
            assert!(page.contains(&format!("<title>{title}</title>")), "{page}");
            assert!(page.contains(&format!(r#"<html lang="{lang}">"#)), "{page}");
            assert!(page.contains(&format!(r#"href="">{reload}</a>"#)), "{page}");
            // The line a form sent offline adds: there, but hidden until the worker shows it.
            assert!(
                page.contains(&format!("data-not-saved hidden>{unsaved}")),
                "{page}"
            );
            // The reload link needs no script; the page loads the theme the way every page does.
            assert!(page.contains(r#"href="/aba/aba-theme.css""#));
            assert!(page.contains(r#"src="/aba/aba-boot.js""#));
            assert!(!page.contains("onclick"), "{page}");
            assert!(!page.contains("style="), "{page}");
        }
    }

    #[test]
    fn the_app_name_in_the_offline_page_is_escaped() {
        let manifest = Manifest::new("Evil", "<b>x</b>").unwrap();
        let page = Pwa::new(manifest).tailnet(true).offline_html();
        assert!(!page.contains("<b>x</b>"));
        assert!(page.contains("&lt;b&gt;x&lt;/b&gt;"));
    }

    /// The router's files and the plain files are the same text apart from the settings lines.
    #[test]
    fn the_served_files_are_the_plain_files_apart_from_the_settings() {
        let pwa = pwa(Language::English, true)
            .client_shell()
            .push(Push::new("/checkin").kind("checkin", "Check-in", "Open."))
            .push_script("/push-handler.js");
        for (plain, served) in [
            (WORKER_JS, pwa.worker_js()),
            (REGISTER_JS, pwa.register_js()),
            (OFFLINE_HTML, pwa.offline_html()),
        ] {
            assert_eq!(strip_blocks(plain), strip_blocks(&served));
            assert!(
                plain.matches(BEGIN).count() >= 1
                    && plain.matches(BEGIN).count() == plain.matches(END).count()
            );
            assert_eq!(served.matches(BEGIN).count(), plain.matches(BEGIN).count());
            // The register script's default settings are what the router writes for /sw.js.
            if plain != REGISTER_JS {
                assert_ne!(plain, served, "the settings are written");
            }
        }
        // The code is most of the file: the settings are a few lines.
        assert!(strip_blocks(WORKER_JS).len() > 150);
    }

    #[test]
    fn the_plain_workers_settings_are_valid_and_the_written_ones_say_what_was_asked() {
        // The plain file's default settings parse as the JSON they are.
        let block: String = WORKER_JS
            .lines()
            .skip_while(|line| !line.contains(BEGIN))
            .skip(1)
            .take_while(|line| !line.contains(END))
            .collect();
        let defaults: serde_json::Value = serde_json::from_str(
            block
                .trim()
                .trim_start_matches("const CONFIG =")
                .trim()
                .trim_end_matches(';'),
        )
        .unwrap();
        assert_eq!(defaults["clientShell"], false);
        assert_eq!(defaults["push"], serde_json::Value::Null);
        assert_eq!(defaults["navTimeoutMs"], 3500);

        let worker = pwa(Language::English, true)
            .push(
                Push::new("/checkin")
                    .kind("checkin", "Check-in", "Today's check-in is open.")
                    .kind("test", "Test", "It works.")
                    .fallback("checkin")
                    .tag("daily"),
            )
            .worker_js();
        let line = worker
            .lines()
            .find(|line| line.starts_with("const CONFIG = "))
            .unwrap();
        let config: serde_json::Value = serde_json::from_str(
            line.trim_start_matches("const CONFIG = ")
                .trim_end_matches(';'),
        )
        .unwrap();
        assert_eq!(config["version"], "a1b2c3d");
        assert_eq!(config["app"], "Planner");
        assert_eq!(config["clientShell"], false);
        assert_eq!(config["open"], "/checkin");
        assert_eq!(config["tag"], "daily");
        assert_eq!(config["push"]["fallback"], "checkin");
        assert_eq!(config["push"]["kinds"]["test"]["body"], "It works.");
        assert_eq!(config["pushScript"], serde_json::Value::Null);
        let shell: Vec<&str> = config["shell"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(shell.contains(&"/icon-192.png"));
        assert!(shell.contains(&"/apple-touch-icon.png"));
    }

    #[test]
    fn a_word_of_the_app_cannot_break_out_of_the_settings() {
        let manifest = Manifest::new("Quote", "Quote").unwrap();
        let worker = Pwa::new(manifest)
            .push(Push::new("/x").kind("k", "He said \"hi\"\n// not a comment", "a</script>b"))
            .worker_js();
        let line = worker
            .lines()
            .find(|line| line.starts_with("const CONFIG = "))
            .unwrap();
        let config: serde_json::Value = serde_json::from_str(
            line.trim_start_matches("const CONFIG = ")
                .trim_end_matches(';'),
        )
        .unwrap();
        assert_eq!(
            config["push"]["kinds"]["k"]["title"],
            "He said \"hi\"\n// not a comment"
        );
    }

    #[test]
    fn the_worker_keeps_the_rules_of_the_design() {
        for needed in [
            "self.skipWaiting()",
            "self.clients.claim()",
            "CACHE_PREFIX + CONFIG.version",
            "caches.delete(name)",
            "navTimeoutMs",
            "status >= 502 && response.status <= 504",
            "data-not-saved hidden",
            "aba-offline",
            "'notificationclick'",
            "userVisibleOnly",
        ] {
            assert!(
                WORKER_JS.contains(needed) || REGISTER_JS.contains(needed),
                "{needed}"
            );
        }
        // Nothing a CSP of 'self' forbids, and no dynamic markup.
        for file in [WORKER_JS, REGISTER_JS] {
            for forbidden in ["innerHTML", "eval(", "document.write", "new Function"] {
                assert!(!file.contains(forbidden), "{forbidden}");
            }
        }
        // Never stored: the API, and no runtime caching of pages (only the shell lists).
        assert!(WORKER_JS.contains("/^\\/(api|aba)(\\/|$)/"));
        assert!(!WORKER_JS.contains("cache.put(request"));
    }
}
