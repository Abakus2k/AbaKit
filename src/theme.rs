//! The shared look: `aba-theme.css`, the theme boot script, the person's theme and the page
//! shell for maud.
//!
//! - [`router`] serves the stylesheet at [`CSS_PATH`], the boot script at [`BOOT_PATH`] and the
//!   chart script at [`CHART_PATH`], the number script at [`NUMBER_PATH`], the more script at
//!   [`MORE_PATH`], the pager script at [`PAGER_PATH`], the live script at [`LIVE_PATH`], the
//!   usage log's script at [`LOG_JS_PATH`], and
//!   answers [`THEME_PATH`]: `POST` stores the person's theme (the form of the theme picker, with
//!   no script) and `GET` is a theme page every app gets. A Leptos app links the stylesheet and
//!   the boot script from its `index.html`; a maud app gets both from [`Shell::page`].
//! - A theme is a palette times a scheme ([`Palette`], [`Scheme`], [`Look`]); the person's
//!   choice is the `aba_theme` cookie, shared by every app under abaserver.net
//!   ([`ThemeChoice`], docs/themes.md). [`ThemeCookie`] reads it from a request. An app the person
//!   gave a theme of its own ("Override the Aba theme") has a second cookie for its address alone,
//!   which counts there instead ([`StoredTheme`], [`current_own`]).
//! - [`Shell::page`] is the page every maud view is wrapped in: the head and the markup (skip
//!   link, navigation, main) a Leptos client of the same look renders, so a maud app and a
//!   Leptos app look and behave the same. The three texts the shell writes itself
//!   (the `lang` attribute, the skip link and the label of the navigation) are German by
//!   default; [`Shell::page_in`] writes them in another [`Language`]. Both load the boot script,
//!   which applies the person's theme before the first paint; [`Shell::page_themed`] writes the
//!   theme onto `<html>` on the server instead (no script, no flash).
//! - [`with_look`] is a middleware that knows the person's look for the whole request (the
//!   cookie over the app's default): [`current_look`] reads it and [`Shell::page_current`] writes
//!   it, so a page built where no request is at hand (an error or a refusal in `IntoResponse`, a
//!   fallback) shows the person's theme too.
//! - The usage log on server pages (0.13.0, docs/ui-log.md, "On server pages"): [`with_look`] also
//!   keeps whether the device records, and a page of a [`Shell`] then loads the script
//!   [`LOG_JS_PATH`] ([`current_log`]). [`log_asks`] is a second layer for an app that only its own
//!   people can open. Without the device's mark and without that layer a page is as it was.
//!
//! ```
//! use aba_kit::{
//!     Language,
//!     theme::{Look, NavLink, Palette, Shell, ThemeChoice, ThemeCookie},
//! };
//! use maud::{PreEscaped, html};
//!
//! const SHELL: Shell = Shell {
//!     app: "Planner",
//!     nav: &[
//!         NavLink { href: "/", label: "Heute" },
//!         NavLink { href: "/aufgaben", label: "Aufgaben" },
//!     ],
//!     head: PreEscaped(r#"<link rel="manifest" href="/manifest.webmanifest">"#),
//! };
//!
//! let page = SHELL.page("Aufgaben", "/aufgaben/42", html! { h1 { "Aufgaben" } });
//! let page = page.into_string();
//! assert!(page.contains("<title>Aufgaben · Planner</title>"));
//! assert!(page.contains(r#"<html lang="de">"#));
//!
//! // The same shell in English: lang, skip link and navigation label change, nothing else.
//! let page = SHELL.page_in(Language::English, "Tasks", "/aufgaben/42", html! { h1 { "Tasks" } });
//! let page = page.into_string();
//! assert!(page.contains(r#"<html lang="en">"#));
//! assert!(page.contains("Skip to content") && page.contains(r#"aria-label="Main navigation""#));
//!
//! // The person's theme, written by the server: in a handler, `theme: ThemeCookie` is an
//! // extractor; an app whose default palette is ember passes it.
//! const LOOK: Look = Look::palette(Palette::Ember);
//! let theme = ThemeCookie(ThemeChoice::parse("scheme=dark"));
//! let page = SHELL.page_themed(Language::English, theme.look(LOOK), "Tasks", "/", html! {});
//! assert!(page.into_string().contains(r#"<html lang="en" data-palette="ember" data-theme="dark">"#));
//! ```
//!
//! The stylesheet holds the design tokens of every palette (custom properties, light and dark by
//! `prefers-color-scheme`, or as `data-theme` and `data-palette` on `<html>` say), the base
//! rules, the shell and navigation, the generic building blocks (`.card`, `.page-head`, `.btn`,
//! `.input`, `.badge`, `.note`, `.error-box`, `.kv`) and the classes of every widget and flow.
//! It needs nothing from another origin and no inline style, so it works under
//! [`crate::http::CONTENT_SECURITY_POLICY`].
//!
//! A text with one long unbroken word (a path, a web address, a long compound) breaks inside the
//! page instead of making it wider than the phone: the shell's main element has
//! `overflow-wrap: anywhere`, which every heading, paragraph and label inside it inherits, and
//! a `.kv` label and its value go onto two lines when they do not fit on one. The same rule lets a
//! flex row of an app's own that does not wrap squeeze a short label or button apart, so such a
//! row needs `flex-wrap: wrap`, or `flex-shrink: 0` on its label or button (README, "Long words").

use std::cell::Cell;
use std::convert::Infallible;
use std::pin::Pin;
use std::sync::LazyLock;
use std::task::{Context, Poll};

use axum::{
    Form, Router,
    extract::{FromRequestParts, MatchedPath, Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::get,
};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use serde::Deserialize;

use crate::{Language, language::KitTexts, ui::Icon};
use aba_core::nav::{Entry, Place, SETTINGS_PATH, places};
use aba_core::uilog::{Mark, Route, mark as log_mark, mark_lines};

// How much a page shows per screen (0.6.0): `Shell::density` writes `data-density` on `<html>`.
pub use crate::ui::Density;

// The theme's data (aba-core), for a maud app: the palettes, schemes and looks, the cookie's
// rules, `THEME_PATH` (where [`router`] stores the person's theme with `POST`, a form with
// `scheme`, `palette` and `back`, and shows the theme page with `GET`, `?back=`, `?lang=` and
// `?default=<palette>`), and the token table.
pub use aba_core::theme::{
    COOKIE_MAX_AGE, COOKIE_NAME, Look, OWN_COOKIE_NAME, Palette, SHARED_DOMAIN, Scheme,
    StoredTheme, THEME_PATH, ThemeChoice, cookie_domain, own_cookie_header, own_cookie_name,
    set_cookie_headers, wrapping_pill_rules,
};
pub use aba_core::{contrast, tokens};

/// The stylesheet.
pub const CSS: &str = include_str!("../assets/aba-theme.css");

/// Where [`router`] serves [`CSS`].
pub const CSS_PATH: &str = "/aba/aba-theme.css";

/// The boot script: puts the person's theme (the `aba_theme` cookie) on `<html>` before the first
/// paint (an external file, so the CSP needs no inline script). A static app copies it next to
/// the stylesheet. Its optional `data-palette`, `data-scheme` and `data-legacy-key` attributes
/// are in docs/themes.md.
pub const BOOT_JS: &str = include_str!("../assets/aba-boot.js");

/// Where [`router`] serves [`BOOT_JS`].
pub const BOOT_PATH: &str = "/aba/aba-boot.js";

/// The chart script: the read-out (tooltip, crosshair, keys) of the server-rendered charts
/// (docs/charts.md). A page with a chart loads it with `<script src=CHART_PATH defer>`; without
/// it every chart still works. A static app copies it next to the stylesheet.
pub const CHART_JS: &str = include_str!("../assets/aba-chart.js");

/// Where [`router`] serves [`CHART_JS`].
pub const CHART_PATH: &str = "/aba/aba-chart.js";

/// The number script: the arrow keys of the server-rendered number fields that have a step or a
/// range (`Field::number(..).step(..)`). A page with one loads it with
/// `<script src=NUMBER_PATH defer>`; without it the field is a plain text field. A static app
/// copies it next to the stylesheet.
pub const NUMBER_JS: &str = include_str!("../assets/aba-number.js");

/// Where [`router`] serves [`NUMBER_JS`].
pub const NUMBER_PATH: &str = "/aba/aba-number.js";

/// The more script (0.9.0): loads the next page of a list into the page when the end-of-list link
/// of [`ScrollMore`](crate::ui::ScrollMore) nears the window or is pressed. A page with one loads
/// it with `<script src=MORE_PATH defer>`; without it the element is a link to the next page. A
/// static app copies it next to the stylesheet.
pub const MORE_JS: &str = include_str!("../assets/aba-more.js");

/// Where [`router`] serves [`MORE_JS`].
pub const MORE_PATH: &str = "/aba/aba-more.js";

/// The pager script (0.9.0): the arrow keys and a swipe that follow the links of a
/// [`Pager`](crate::ui::Pager). A page with one loads it with `<script src=PAGER_PATH defer>`;
/// without it the pager is two links. A static app copies it next to the stylesheet.
pub const PAGER_JS: &str = include_str!("../assets/aba-pager.js");

/// Where [`router`] serves [`PAGER_JS`].
pub const PAGER_PATH: &str = "/aba/aba-pager.js";

/// The live script (0.13.0): puts the changed [`LivePart`](crate::ui::LivePart)s of a page with a
/// [`LivePage`](crate::ui::LivePage) in again while the page is open. Such a page loads it with
/// `<script src=LIVE_PATH defer>`; without it the page is complete and stands still. A static app
/// copies it next to the stylesheet.
pub const LIVE_JS: &str = include_str!("../assets/aba-live.js");

/// Where [`router`] serves [`LIVE_JS`].
pub const LIVE_PATH: &str = "/aba/aba-live.js";

/// The script of the usage log for server pages (0.13.0): it records what is pressed and what
/// changes on the screen, never a text, and sends the lines to `/aba/log` (the rules of
/// `aba_core::uilog`, the waiting lines as a browser app keeps them; docs/ui-log.md, "On server
/// pages"). A page of a [`Shell`] loads it only while the device records or behind [`log_asks`];
/// an app writes no tag itself.
pub const LOG_JS: &str = include_str!("../assets/aba-log.js");

/// Where [`router`] serves [`LOG_JS`].
pub const LOG_JS_PATH: &str = "/aba/aba-log.js";

/// The version of the stylesheet and the boot script as this build serves them: 16 hex digits
/// that change exactly when one of the two files does. A page of a [`Shell`] links both with it
/// (`/aba/aba-theme.css?v=..`), so a page of a new build never gets the previous build's
/// stylesheet from the service worker that is still in charge. An app with an `index.html` of
/// its own writes it into its two links when it serves the page.
pub fn files_version() -> &'static str {
    static VERSION: LazyLock<String> = LazyLock::new(|| {
        let both = [CSS.as_bytes(), BOOT_JS.as_bytes()].join(&0);
        format!("{:016x}", fnv1a(&both))
    });
    &VERSION
}

/// [`CSS_PATH`] as a page links it.
static CSS_LINK: LazyLock<String> = LazyLock::new(|| format!("{CSS_PATH}?v={}", files_version()));

/// [`BOOT_PATH`] as a page links it.
static BOOT_LINK: LazyLock<String> = LazyLock::new(|| format!("{BOOT_PATH}?v={}", files_version()));

/// Changes with the stylesheet, so a browser revalidates with one cheap request.
static ETAG: LazyLock<String> = LazyLock::new(|| format!("\"{:016x}\"", fnv1a(CSS.as_bytes())));

/// The same for the boot script.
static BOOT_ETAG: LazyLock<String> =
    LazyLock::new(|| format!("\"{:016x}\"", fnv1a(BOOT_JS.as_bytes())));

/// The same for the chart script.
static CHART_ETAG: LazyLock<String> =
    LazyLock::new(|| format!("\"{:016x}\"", fnv1a(CHART_JS.as_bytes())));

/// The same for the number script.
static NUMBER_ETAG: LazyLock<String> =
    LazyLock::new(|| format!("\"{:016x}\"", fnv1a(NUMBER_JS.as_bytes())));

/// The same for the more script.
static MORE_ETAG: LazyLock<String> =
    LazyLock::new(|| format!("\"{:016x}\"", fnv1a(MORE_JS.as_bytes())));

/// The same for the pager script.
static PAGER_ETAG: LazyLock<String> =
    LazyLock::new(|| format!("\"{:016x}\"", fnv1a(PAGER_JS.as_bytes())));

/// The same for the live script.
static LIVE_ETAG: LazyLock<String> =
    LazyLock::new(|| format!("\"{:016x}\"", fnv1a(LIVE_JS.as_bytes())));

/// The same for the usage log's script.
static LOG_ETAG: LazyLock<String> =
    LazyLock::new(|| format!("\"{:016x}\"", fnv1a(LOG_JS.as_bytes())));

/// FNV-1a, 64 bit: a content hash for the ETag (not for anything security related).
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// `GET /aba/aba-theme.css` (the stylesheet), `GET /aba/aba-boot.js` (the boot script) and
/// `GET /aba/aba-chart.js` (the chart script), `GET /aba/aba-number.js` (the number script),
/// `GET /aba/aba-more.js` (the more script), `GET /aba/aba-pager.js` (the pager script),
/// `GET /aba/aba-live.js` (the live script), `GET /aba/aba-log.js` (the usage log's script), each
/// `Cache-Control: no-cache` with an ETag (the browser asks every time and gets a 304 while the
/// file is the same; the first two are kept for a year when they are asked for with
/// [`files_version`]), and [`THEME_PATH`]: `POST` stores the person's theme in the `aba_theme`
/// cookie (or in this app's own one, see [`StoredTheme`]) and answers `303 See Other` back to the
/// form's `back` (a path of this app); `GET` is a page with the theme picker. The POST is a write, so the app's
/// [`reject_cross_site_writes`](crate::http::reject_cross_site_writes) guards it like any other.
pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route(CSS_PATH, get(css))
        .route(BOOT_PATH, get(boot_js))
        .route(CHART_PATH, get(chart_js))
        .route(NUMBER_PATH, get(number_js))
        .route(MORE_PATH, get(more_js))
        .route(PAGER_PATH, get(pager_js))
        .route(LIVE_PATH, get(live_js))
        .route(LOG_JS_PATH, get(log_js))
        .route(THEME_PATH, get(theme_page).post(store_theme))
}

async fn css(uri: Uri, headers: HeaderMap) -> Response {
    let response = revalidated(&headers, ETAG.as_str(), "text/css; charset=utf-8", CSS);
    kept_under_its_version(&uri, response)
}

async fn boot_js(uri: Uri, headers: HeaderMap) -> Response {
    let response = revalidated(
        &headers,
        BOOT_ETAG.as_str(),
        "text/javascript; charset=utf-8",
        BOOT_JS,
    );
    kept_under_its_version(&uri, response)
}

/// Asked for with this build's [`files_version`], the file never changes under that address, so
/// the browser keeps it: a page costs no request for it. Any other version (a page of another
/// build) is revalidated.
fn kept_under_its_version(uri: &Uri, mut response: Response) -> Response {
    if uri.query().and_then(|query| query.strip_prefix("v=")) == Some(files_version()) {
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        );
    }
    response
}

async fn chart_js(headers: HeaderMap) -> Response {
    revalidated(
        &headers,
        CHART_ETAG.as_str(),
        "text/javascript; charset=utf-8",
        CHART_JS,
    )
}

async fn number_js(headers: HeaderMap) -> Response {
    revalidated(
        &headers,
        NUMBER_ETAG.as_str(),
        "text/javascript; charset=utf-8",
        NUMBER_JS,
    )
}

async fn more_js(headers: HeaderMap) -> Response {
    revalidated(
        &headers,
        MORE_ETAG.as_str(),
        "text/javascript; charset=utf-8",
        MORE_JS,
    )
}

async fn live_js(headers: HeaderMap) -> Response {
    revalidated(
        &headers,
        LIVE_ETAG.as_str(),
        "text/javascript; charset=utf-8",
        LIVE_JS,
    )
}

async fn log_js(headers: HeaderMap) -> Response {
    revalidated(
        &headers,
        LOG_ETAG.as_str(),
        "text/javascript; charset=utf-8",
        LOG_JS,
    )
}

async fn pager_js(headers: HeaderMap) -> Response {
    revalidated(
        &headers,
        PAGER_ETAG.as_str(),
        "text/javascript; charset=utf-8",
        PAGER_JS,
    )
}

/// `body` as `content_type` with `etag`, or a 304 when the request's `If-None-Match` names it.
fn revalidated(
    headers: &HeaderMap,
    etag: &'static str,
    content_type: &'static str,
    body: &'static str,
) -> Response {
    let unchanged = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value
                .split(',')
                .map(|tag| tag.trim().trim_start_matches("W/"))
                .any(|tag| tag == etag || tag == "*")
        });
    let caching = [(header::CACHE_CONTROL, "no-cache"), (header::ETAG, etag)];
    if unchanged {
        (StatusCode::NOT_MODIFIED, caching).into_response()
    } else {
        let content_type = [(header::CONTENT_TYPE, content_type)];
        (caching, content_type, body).into_response()
    }
}

/// The person's theme choice that counts in this app, from a request's cookies: the app's own theme
/// when it has one, else the shared `aba_theme` ([`ThemeChoice::NONE`] without either). An extractor
/// that never fails; [`ThemeCookie::look`] gives the look a page shows.
///
/// ```
/// use aba_kit::{Language, theme::{Look, Palette, Shell, ThemeCookie}};
/// use maud::{Markup, html};
///
/// const LOOK: Look = Look::palette(Palette::Ocean);
///
/// async fn settings(theme: ThemeCookie) -> Markup {
///     let shell = Shell { app: "Planner", nav: &[], head: maud::PreEscaped("") };
///     shell.page_themed(Language::German, theme.look(LOOK), "Einstellungen", "/settings", html! {})
/// }
/// # let _: axum::Router = axum::Router::new().route("/settings", axum::routing::get(settings));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ThemeCookie(pub ThemeChoice);

impl ThemeCookie {
    /// The choice in `headers` (every `Cookie` header; HTTP/2 may split them). The `Host` header
    /// says which app's own theme counts.
    pub fn from_headers(headers: &HeaderMap) -> ThemeCookie {
        ThemeCookie::of(stored_theme(headers, &request_host(headers)))
    }

    fn of(stored: StoredTheme) -> ThemeCookie {
        ThemeCookie(stored.choice().unwrap_or_default())
    }

    /// The look of a page in an app whose default is `default` (`Look::default()` for aba and
    /// the system's scheme, `Look::palette(Palette::Ember)` for another palette).
    pub fn look(self, default: impl Into<Look>) -> Look {
        self.0.look(default)
    }
}

impl<S> FromRequestParts<S> for ThemeCookie
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let host = host_of(&parts.headers, &parts.uri);
        Ok(ThemeCookie::of(stored_theme(&parts.headers, &host)))
    }
}

/// Both themes the cookies of a request to `host` hold.
fn stored_theme(headers: &HeaderMap, host: &str) -> StoredTheme {
    let cookies: Vec<&str> = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    StoredTheme::from_cookies(&cookies.join("; "), host)
}

thread_local! {
    /// The look of the request whose future runs on this thread right now ([`LookScope`]).
    static REQUEST_LOOK: Cell<Option<Look>> = const { Cell::new(None) };
    /// Whether the app has a theme of its own in that request's browser.
    static REQUEST_OWN: Cell<Option<bool>> = const { Cell::new(None) };
    /// What the same request means for the usage log.
    static REQUEST_LOG: Cell<Option<PageLog>> = const { Cell::new(None) };
}

/// The usage log's view of a request: the device's mark, the page's route and whether the app may
/// ask ([`log_asks`]).
#[derive(Debug, Clone, Copy)]
struct PageLog {
    mark: Option<Mark>,
    route: Route,
    asks: bool,
}

impl PageLog {
    fn of(request: &Request, asks: bool) -> PageLog {
        let cookies: Vec<&str> = request
            .headers()
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .collect();
        // A fallback has no matched pattern: its route is `/:`, as no part of its address is a
        // fixed word of this app.
        let pattern = request
            .extensions()
            .get::<MatchedPath>()
            .map_or(":", MatchedPath::as_str);
        PageLog {
            mark: log_mark(&cookies.join("; ")),
            route: Route::from_matched(pattern),
            asks,
        }
    }

    fn records(self) -> bool {
        matches!(self.mark, Some(Mark::Itself | Mark::Pressed))
    }

    /// Whether a page gets the script: the device records, or the app may ask and the device has
    /// no mark yet.
    fn tagged(self) -> bool {
        self.records() || (self.asks && self.mark.is_none())
    }
}

/// Middleware: the person's look (the request's theme cookies over the app's `default`) for
/// everything that answers the request, through [`current_look`]. With it every maud page of the
/// app can be [`Shell::page_current`], also one built where no request is at hand: an error or a
/// refusal in `IntoResponse`, an extractor's rejection, the router's fallback.
///
/// ```
/// use aba_kit::{Language, theme::{self, Look, Palette, Shell}};
/// use axum::{Router, middleware, response::{IntoResponse, Response}, routing::get};
/// use maud::{PreEscaped, html};
///
/// const SHELL: Shell = Shell { app: "Planner", nav: &[], head: PreEscaped("") };
/// const LOOK: Look = Look::palette(Palette::Ocean);
///
/// /// A refusal: it has no request, and still shows the person's theme.
/// struct Refused;
///
/// impl IntoResponse for Refused {
///     fn into_response(self) -> Response {
///         let page = SHELL.page_current(Language::English, "Refused", "/", html! { h1 { "Refused" } });
///         (axum::http::StatusCode::FORBIDDEN, page).into_response()
///     }
/// }
///
/// let app: Router = Router::new()
///     .route("/", get(|| async { Refused }))
///     .layer(middleware::from_fn_with_state(LOOK, theme::with_look));
/// ```
///
/// [`current_look`] answers while the request's own future runs (a task-local, kept on each
/// poll, as tokio's `task_local!` does without needing tokio): not in a task the handler spawns,
/// nor in a `Db` closure (which runs on a blocking thread).
///
/// The same layer keeps what the usage log needs (0.13.0, [`current_log`]): whether the device
/// records and the route of the request, from axum's `MatchedPath`. Put it on with `Router::layer`
/// after the routes (a layer added that way sees the path that matched; a fallback has none, its
/// route is `/:`). While the device records, a page of a [`Shell`] carries `data-route` on
/// `<html>` and loads [`LOG_JS_PATH`]; without the mark a page is byte for byte what it was. Such
/// an answer depends on a cookie: an app that caches its pages for several people must vary the
/// cache by cookie.
pub async fn with_look(State(default): State<Look>, request: Request, next: Next) -> Response {
    let stored = stored_theme(
        request.headers(),
        &host_of(request.headers(), request.uri()),
    );
    let look = ThemeCookie::of(stored).look(default);
    let log = PageLog::of(&request, false);
    LookScope::new(
        Some(look),
        Some(stored.is_own()),
        Some(log),
        next.run(request),
    )
    .await
}

/// Answers `request` with [`current_own`] known and nothing else: what
/// [`reject_cross_site_writes`](crate::http::reject_cross_site_writes) puts around an app, so that
/// the picker has its switch in an app without [`with_look`] too.
pub(crate) async fn with_own(request: Request, next: Next) -> Response {
    let host = host_of(request.headers(), request.uri());
    let own = stored_theme(request.headers(), &host).is_own();
    LookScope::new(None, Some(own), None, next.run(request)).await
}

/// Whether this app has a theme of its own in the browser being answered ("Override the Aba
/// theme"): what the switch of [`theme_picker`](crate::ui::theme_picker) shows. Known inside
/// [`with_look`] and inside [`reject_cross_site_writes`](crate::http::reject_cross_site_writes);
/// `None` outside both, and then the picker has no switch. Like [`current_look`] it answers while
/// the request's own future runs.
pub fn current_own() -> Option<bool> {
    REQUEST_OWN.get()
}

/// The route of the page being answered while the device records, inside [`with_look`] (or
/// [`log_asks`]); `None` without the mark (also with `off`) and outside those layers. The route
/// holds no id: `/recipes/:`.
pub fn current_log() -> Option<Route> {
    REQUEST_LOG
        .get()
        .filter(|log| log.records())
        .map(|log| log.route)
}

/// Middleware for an app that **only its own people can open** (behind the sign-on proxy, or on
/// the person's own computer): a device without a mark gets the usage log's script too, which
/// asks the receiver once per tab and records only when it says that this person's device may
/// start by itself (0.13.0, docs/ui-log.md). With the mark `off` no script is written, and the
/// layer renews that cookie on a page it answers, so that "off" does not run out.
///
/// **Do not put it on an address that strangers can open:** every visitor's browser would ask, and
/// one that the receiver takes would record. It works on either side of [`with_look`], and also
/// alone; put it on with `Router::layer`, as [`with_look`].
///
/// ```
/// use aba_kit::theme::{self, Look};
/// use axum::{Router, middleware};
///
/// let app: Router = Router::new()
///     .layer(middleware::from_fn_with_state(Look::default(), theme::with_look))
///     .layer(middleware::from_fn(theme::log_asks));
/// ```
pub async fn log_asks(request: Request, next: Next) -> Response {
    let log = PageLog::of(&request, true);
    let host = host_of(request.headers(), request.uri());
    let secure = came_over_https(request.headers(), &host);
    let mut response = LookScope::new(None, None, Some(log), next.run(request)).await;
    let page = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"));
    if page && log.mark == Some(Mark::Off) {
        for line in mark_lines(Mark::Off, &host, secure) {
            if let Ok(value) = HeaderValue::from_str(&line) {
                response.headers_mut().append(header::SET_COOKIE, value);
            }
        }
    }
    response
}

/// The look of the request being answered: the person's choice over the app's default, inside
/// [`with_look`]; `None` outside it (a unit test, a router without the layer).
pub fn current_look() -> Option<Look> {
    REQUEST_LOOK.get()
}

/// A future that runs `inner` with [`current_look`] answering `look`, [`current_own`] answering
/// `own` and the usage log's view in place (each `None`: as before): on each poll they are set and
/// what was there before is put back afterwards (also when `inner` panics).
struct LookScope<F> {
    look: Option<Look>,
    own: Option<bool>,
    log: Option<PageLog>,
    inner: Pin<Box<F>>,
}

impl<F: Future> LookScope<F> {
    fn new(look: Option<Look>, own: Option<bool>, log: Option<PageLog>, inner: F) -> LookScope<F> {
        LookScope {
            look,
            own,
            log,
            inner: Box::pin(inner),
        }
    }
}

/// Puts the look, the own theme's state and the log's view from before back when dropped.
struct RestoreLook(Option<Look>, Option<bool>, Option<PageLog>);

impl Drop for RestoreLook {
    fn drop(&mut self) {
        REQUEST_LOOK.set(self.0);
        REQUEST_OWN.set(self.1);
        REQUEST_LOG.set(self.2);
    }
}

impl<F: Future> Future for LookScope<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let (look, own, log) = (REQUEST_LOOK.get(), REQUEST_OWN.get(), REQUEST_LOG.get());
        let _restore = RestoreLook(look, own, log);
        REQUEST_LOOK.set(self.look.or(look));
        REQUEST_OWN.set(self.own.or(own));
        if let Some(mut here) = self.log {
            // A layer outside may have said that the app asks: that holds for the whole request.
            here.asks |= log.is_some_and(|before| before.asks);
            REQUEST_LOG.set(Some(here));
        }
        self.inner.as_mut().poll(cx)
    }
}

/// The host the browser asked for (`Host`, without anything else in it); empty when unknown.
pub(crate) fn request_host(headers: &HeaderMap) -> String {
    headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// [`request_host`], or the address of an HTTP/2 request, which may come without a `Host` header.
fn host_of(headers: &HeaderMap, uri: &Uri) -> String {
    let named = request_host(headers);
    match uri.authority() {
        Some(authority) if named.is_empty() => authority.to_string(),
        _ => named,
    }
}

/// Whether the browser's page came over https: the proxy's `X-Forwarded-Proto` or `Forwarded`
/// says so, or the host is under the shared domain (served over https only).
pub(crate) fn came_over_https(headers: &HeaderMap, host: &str) -> bool {
    let forwarded_proto = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .is_some_and(|proto| proto.trim().eq_ignore_ascii_case("https"));
    let forwarded = headers
        .get(header::FORWARDED)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value
                .split([';', ','])
                .any(|part| part.trim().eq_ignore_ascii_case("proto=https"))
        });
    forwarded_proto || forwarded || cookie_domain(host).is_some()
}

/// `back` when it is a path of this app (`/x`, `/x?y=1#z`), else `/`: no other site, no scheme,
/// no `//host`, nothing a header cannot carry.
pub(crate) fn safe_back(back: Option<&str>) -> &str {
    match back {
        Some(path)
            if path.starts_with('/')
                && !path.starts_with("//")
                && !path.starts_with("/\\")
                && path.len() <= 2048
                && path
                    .bytes()
                    .all(|b| (0x21..=0x7e).contains(&b) && b != b'\\') =>
        {
            path
        }
        _ => "/",
    }
}

/// The form of the theme picker (docs/markup-contract.md, "Themes"): the button that was
/// pressed sends `scheme`, `palette` or `own` (`on` or `off`, the switch); `back` is the page to
/// go back to, and `shown` the look that page shows, as the cookie writes it (the page knows the
/// app's default, this handler does not).
#[derive(Debug, Default, Deserialize)]
struct ThemeForm {
    scheme: Option<String>,
    palette: Option<String>,
    own: Option<String>,
    shown: Option<String>,
    back: Option<String>,
}

/// `POST /aba/theme`, then back. A pick goes over the choice that counts in this app and is stored
/// where that one is: for every app, or in this app's own theme. The switch gives the app a theme of
/// its own (the look the page shows) or takes it away. For a year.
async fn store_theme(headers: HeaderMap, uri: Uri, Form(form): Form<ThemeForm>) -> Response {
    let picked = ThemeChoice {
        scheme: form.scheme.as_deref().and_then(Scheme::parse),
        palette: form.palette.as_deref().and_then(Palette::parse),
    };
    let host = host_of(&headers, &uri);
    let secure = came_over_https(&headers, &host);
    let stored = stored_theme(&headers, &host);
    let shown = ThemeChoice::parse(form.shown.as_deref().unwrap_or(""));
    // An own theme always holds both parts: what nobody named is the look the page shows.
    let own = |choice: ThemeChoice| {
        let look = shown.merged(choice).look(Look::default());
        vec![own_cookie_header(Some(look), &host, secure)]
    };
    let switch = form.own.as_deref();
    let lines = match (switch, stored.own) {
        (Some("on"), _) => {
            let now = stored.choice().unwrap_or_default().merged(shown);
            own(now.merged(picked))
        }
        (Some("off"), _) => vec![own_cookie_header(None, &host, secure)],
        (_, Some(mine)) => own(mine.merged(picked)),
        (_, None) => {
            let shared = stored.shared.unwrap_or_default();
            set_cookie_headers(shared.merged(picked), &host, secure)
        }
    };
    let mut back = safe_back(form.back.as_deref()).to_string();
    if matches!(switch, Some("on" | "off")) {
        // The page comes back at the switch, with the focus on it, not at its top.
        back.truncate(back.find('#').unwrap_or(back.len()));
        back.push('#');
        back.push_str(crate::ui::OWN_SWITCH_ID);
    }
    let mut response = (
        StatusCode::SEE_OTHER,
        [
            (header::LOCATION, back),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
    )
        .into_response();
    for line in lines {
        if let Ok(value) = HeaderValue::from_str(&line) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

/// The query of the theme page.
#[derive(Debug, Default, Deserialize)]
struct ThemePageQuery {
    back: Option<String>,
    lang: Option<String>,
    /// The app's default palette (what shows while the person picked none).
    default: Option<String>,
}

/// The first language of `Accept-Language` the kit speaks.
fn accepted_language(headers: &HeaderMap) -> Option<Language> {
    headers
        .get(header::ACCEPT_LANGUAGE)?
        .to_str()
        .ok()?
        .split(',')
        .filter_map(|tag| Language::parse(tag.split(';').next().unwrap_or("")))
        .next()
}

/// `GET /aba/theme`: the theme page, in the person's theme, rendered by the server. Its picker
/// comes back to the page itself (to pick the other part); its link goes `back`.
async fn theme_page(headers: HeaderMap, uri: Uri, Query(query): Query<ThemePageQuery>) -> Response {
    let here = safe_back(uri.path_and_query().map(|pq| pq.as_str()));
    let language = query
        .lang
        .as_deref()
        .and_then(Language::parse)
        .or_else(|| accepted_language(&headers))
        .unwrap_or_default();
    let default = query
        .default
        .as_deref()
        .and_then(Palette::parse)
        .unwrap_or_default();
    let back = safe_back(query.back.as_deref());
    let stored = stored_theme(&headers, &host_of(&headers, &uri));
    let look = ThemeCookie::of(stored).look(default);
    let texts = aba_core::texts(language).themes;
    let page = html! {
        (DOCTYPE)
        html lang=(language.html_lang()) data-palette=(look.palette.name())
            data-theme=[look.scheme.attribute()] {
            head {
                (themed_head(look, texts.theme))
                (NO_ICON)
            }
            body {
                main id="main" class="main" tabindex="-1" {
                    div class="page" {
                        h1 { (texts.theme) }
                        (crate::ui::theme_picker_with(language, here, look, Some(stored.is_own())))
                        p { a class="btn" href=(back) { (texts.back) } }
                    }
                }
            }
        }
    };
    ([(header::CACHE_CONTROL, "no-store")], page).into_response()
}

/// The head of a page whose look the server knows: no boot script, the browser's colour scheme
/// and bar colour as the look says.
pub(crate) fn themed_head(look: Look, title: &str) -> Markup {
    let color_scheme = look.scheme.attribute().unwrap_or("light dark");
    html! {
        meta charset="utf-8";
        meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
        meta name="color-scheme" content=(color_scheme);
        @for (color, media) in tokens::theme_color_metas(look) {
            meta name="theme-color" content=(color) media=[media];
        }
        title { (title) }
        link rel="stylesheet" href=(*CSS_LINK);
    }
}

/// The icon of a page whose app names none: an empty one, so the browser does not ask for
/// `/favicon.ico` (no route of a maud app: Chrome logs the 404 as a console error).
const NO_ICON: PreEscaped<&str> = PreEscaped(r#"<link rel="icon" href="data:,">"#);

/// Whether `head` (the app's own head elements) has a `<link>` whose `rel` names `icon`
/// (`icon`, `shortcut icon`, `alternate icon`).
fn names_an_icon(head: &str) -> bool {
    let lower = head.to_ascii_lowercase();
    lower.match_indices("rel=").any(|(at, _)| {
        let value = &lower[at + 4..];
        let value = match value.chars().next() {
            Some(quote @ ('"' | '\'')) => value[1..].split(quote).next().unwrap_or(""),
            _ => value
                .split(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
                .next()
                .unwrap_or(""),
        };
        value.split_ascii_whitespace().any(|token| token == "icon")
    })
}

/// One entry of the navigation: the bottom tab bar on phones, the side navigation on wide
/// screens (same markup, the stylesheet decides).
#[derive(Debug, Clone, Copy)]
pub struct NavLink<'a> {
    /// Where it leads, for example `/aufgaben`. Also decides when the entry is the current one:
    /// on this path and below it (`/` only on `/` itself).
    pub href: &'a str,
    /// The text of the tab.
    pub label: &'a str,
}

/// What every page of an app has in common. Usually one `const` per app.
#[derive(Debug, Clone, Copy)]
pub struct Shell<'a> {
    /// The app's name: the brand in the navigation and the end of every page title.
    pub app: &'a str,
    /// The navigation entries, at least one.
    pub nav: &'a [NavLink<'a>],
    /// More elements for `<head>`, written as they are: the app's manifest, icons and its own
    /// stylesheet. `PreEscaped("")` for none. Without a `<link rel="icon">` here the page gets
    /// an empty icon (`data:,`), so the browser does not ask for `/favicon.ico`.
    pub head: PreEscaped<&'a str>,
}

/// Whether the tab `href` is the current one for `path`.
fn nav_active(href: &str, path: &str) -> bool {
    if href == "/" {
        return path == "/";
    }
    path.strip_prefix(href)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// One entry of a navigation with sections, icons and a "More" tab ([`Shell::menu`], 0.6.0): the
/// builder methods are `const`, so a menu is a `const` as the shell is. The Leptos twin is
/// `aba_ui::NavLink`.
///
/// Icons (0.13.0) are written as the Leptos frame draws them, so a server app shows the same
/// sign and word: `NavItem::new("/", "Today").icon(Icon::Calendar)`. As soon as one entry has one,
/// the More tab gets three dots. The settings entry is [`NavItem::settings`]; it is drawn last,
/// with a line above it in the side navigation, and is the last tab or the last line behind More.
/// [`DenseShell::five_places`] keeps a phone's bar to five places.
///
/// ```
/// use aba_kit::{Language, theme::{Density, NavItem, Shell}, ui::Icon};
/// use maud::{PreEscaped, html};
///
/// const MENU: &[NavItem] = &[
///     NavItem::new("/", "Today").icon(Icon::Calendar),
///     NavItem::new("/lists", "Lists").icon(Icon::Check).heading("Planning"),
///     NavItem::new("/archive", "Archive").icon(Icon::Clock).separator().in_more(),
///     NavItem::settings(Language::English),
/// ];
/// assert!(MENU[2].more);
///
/// // `.menu(..)` keeps the normal density; `.five_places()` and `.brand_icon(..)` follow it.
/// let shell = Shell { app: "Planner", nav: &[], head: PreEscaped("") }
///     .menu(MENU)
///     .five_places()
///     .brand_icon(Icon::Book);
/// let page = shell.page_in(Language::English, "Today", "/", html! {}).into_string();
/// assert!(page.contains(r#"href="/settings""#) && !page.contains("data-density"));
///
/// // A shell without a menu gets a brand icon by naming its density.
/// let plain = Shell { app: "Planner", nav: &[], head: PreEscaped("") }
///     .density(Density::Comfortable)
///     .brand_icon(Icon::Book);
/// # let _ = plain;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct NavItem<'a> {
    /// Where it leads, for example `/aufgaben`.
    pub href: &'a str,
    /// The text of the tab.
    pub label: &'a str,
    /// A section heading before this entry, in the side navigation only.
    pub heading: Option<&'a str>,
    /// A line before this entry, in the side navigation only.
    pub separator: bool,
    /// The entry sits behind the "More" tab on a phone; a wide screen lists it like the others.
    pub more: bool,
    /// Paths below which the entry is the current one as well (a sub-page marks its parent tab).
    pub under: &'a [&'a str],
    /// The entry's own rule for being the current one, given the request's path; it replaces the
    /// prefix rule and `under` for this entry (a nav that keeps its query).
    pub current: Option<fn(&str) -> bool>,
    /// The sign above the text on a phone, before it on a wide screen ([`NavItem::icon`], 0.13.0).
    pub icon: Option<Icon>,
    /// The settings entry ([`NavItem::settings`], 0.13.0): the shell draws it last and writes
    /// the word of the page's language.
    pub settings: bool,
}

impl<'a> NavItem<'a> {
    /// A plain entry, as [`NavLink`] is.
    pub const fn new(href: &'a str, label: &'a str) -> Self {
        NavItem {
            href,
            label,
            heading: None,
            separator: false,
            more: false,
            under: &[],
            current: None,
            icon: None,
            settings: false,
        }
    }

    /// The entry for the app's settings (0.13.0): the word "Settings" or "Einstellungen", the
    /// gear, `/settings`, current also below it. It is drawn last wherever it stands in the list;
    /// of two the first counts. `label` holds the word in `language` for whatever reads the
    /// field; a page writes the word of its own language, as it does for the More tab.
    pub const fn settings(language: Language) -> Self {
        let label = match language {
            Language::German => aba_core::texts::existing::DE.nav_settings,
            Language::English => aba_core::texts::existing::EN.nav_settings,
        };
        let mut item = NavItem::new(SETTINGS_PATH, label).icon(Icon::Gear);
        item.settings = true;
        item
    }

    /// The same entry with a sign (0.13.0).
    pub const fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The same entry with a section heading before it.
    pub const fn heading(mut self, heading: &'a str) -> Self {
        self.heading = Some(heading);
        self
    }

    /// The same entry with a line before it.
    pub const fn separator(mut self) -> Self {
        self.separator = true;
        self
    }

    /// The same entry behind the "More" tab on a phone. Put these entries last.
    pub const fn in_more(mut self) -> Self {
        self.more = true;
        self
    }

    /// The same entry, also the current one on these paths and below them.
    pub const fn current_under(mut self, paths: &'a [&'a str]) -> Self {
        self.under = paths;
        self
    }

    /// The same entry with its own rule for being the current one.
    pub const fn current_when(mut self, rule: fn(&str) -> bool) -> Self {
        self.current = Some(rule);
        self
    }

    /// Whether the entry is the current one for `path`.
    fn is_current(&self, path: &str) -> bool {
        if let Some(own) = self.current {
            return own(path);
        }
        nav_active(self.href, path) || self.under.iter().any(|under| nav_active(under, path))
    }
}

impl<'a> From<NavLink<'a>> for NavItem<'a> {
    fn from(link: NavLink<'a>) -> Self {
        NavItem::new(link.href, link.label)
    }
}

/// One entry's link: `a.nav-link` with its sign and word, `aria-current="page"` while it is the
/// current entry. The settings entry says the word of the page's language.
fn nav_anchor(item: &NavItem, path: &str, language: Language) -> Markup {
    let label = if item.settings {
        aba_core::texts(language).existing.nav_settings
    } else {
        item.label
    };
    html! {
        a class="nav-link" href=(item.href)
            aria-current=[item.is_current(path).then_some("page")] {
            @if let Some(icon) = item.icon {
                (crate::ui::icon(icon))
            }
            span class="nav-label" { (label) }
        }
    }
}

/// The navigation's list (docs/markup-contract.md, section 1, Shell). An entry behind "More"
/// is listed in place for the side navigation (`li.nav-extra`) and again in the list of the last
/// tab, `li.nav-more > details > summary.nav-link + ul.nav-more-list` (a phone's bar); the
/// stylesheet shows one of the two. Where each entry goes is decided by `aba_core::nav`.
fn nav_list(items: &[NavItem], path: &str, language: Language, five: bool) -> Markup {
    let entries: Vec<Entry> = items
        .iter()
        .map(|item| Entry {
            more: item.more,
            settings: item.settings,
        })
        .collect();
    let drawn: Vec<(&NavItem, Place)> = places(&entries, five)
        .into_iter()
        .map(|place| (&items[place.index], place))
        .collect();
    let more: Vec<&NavItem> = drawn
        .iter()
        .filter(|(_, place)| place.more)
        .map(|(item, _)| *item)
        .collect();
    let with_icons = drawn.iter().any(|(item, _)| item.icon.is_some());
    html! {
        ul class="nav-list" {
            @for (item, place) in &drawn {
                @if item.separator || place.line {
                    li class="nav-sep" role="separator" aria-hidden="true" {}
                }
                @if let Some(heading) = item.heading {
                    li class="nav-section" { span class="nav-heading" { (heading) } }
                }
                li class=[place.more.then_some("nav-extra")] { (nav_anchor(item, path, language)) }
            }
            @if !more.is_empty() {
                li class="nav-more" {
                    details class="nav-more-menu" {
                        summary class="nav-link"
                            aria-current=[more.iter().any(|item| item.is_current(path)).then_some("true")] {
                            @if with_icons {
                                (crate::ui::icon(Icon::DotsHorizontal))
                            }
                            span class="nav-label" { (aba_core::texts(language).existing.nav_more) }
                        }
                        ul class="nav-more-list" {
                            @for item in more {
                                li { (nav_anchor(item, path, language)) }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl<'a> Shell<'a> {
    /// The whole HTML page: `content` inside the shell, titled `<title> · <app>`. `path` is the
    /// path of the request; it marks the current navigation entry. The three texts the shell
    /// writes itself are German; [`Shell::page_in`] changes that. The boot script puts the
    /// person's theme on `<html>` before the first paint.
    pub fn page(&self, title: &str, path: &str, content: Markup) -> Markup {
        self.page_in(Language::default(), title, path, content)
    }

    /// [`Shell::page`] with the three texts the shell writes itself in `language`: the `lang`
    /// attribute of `<html>`, the skip link and the `aria-label` of the navigation. The app's
    /// own texts (`app`, the labels, `content`) are written as they are given.
    pub fn page_in(&self, language: Language, title: &str, path: &str, content: Markup) -> Markup {
        self.document(Variant::PLAIN, language, None, title, path, content)
    }

    /// The same shell in the data apps' `density` ([`Density::Compact`] writes
    /// `data-density="compact"` on `<html>`: smaller text, tighter rows and chips, a narrower
    /// side navigation; the compact density keeps 44 px targets on a touch screen). Its pages
    /// are written with the same four methods as the shell's own ([`DenseShell`]), so an app's
    /// `const SHELL: DenseShell = Shell { .. }.density(Density::Compact);` is the only change.
    pub const fn density(self, density: Density) -> DenseShell<'a> {
        DenseShell {
            shell: self,
            density,
            menu: None,
            brand: None,
            five_places: false,
        }
    }

    /// The same shell with a navigation of [`NavItem`]s in place of `nav`: section headings and
    /// lines in the side navigation, entries behind a "More" tab on a phone, an entry that is also
    /// the current one below other paths or by its own rule (0.6.0). `nav` is not drawn then
    /// (give `&[]`). Its pages are written with the same four methods as the shell's own
    /// ([`DenseShell`], in the comfortable density; [`DenseShell::density`] changes that): an app's
    /// `const SHELL: DenseShell = Shell { .. }.menu(MENU);` is the only change.
    pub const fn menu(self, menu: &'a [NavItem<'a>]) -> DenseShell<'a> {
        DenseShell {
            shell: self,
            density: Density::Comfortable,
            menu: Some(menu),
            brand: None,
            five_places: false,
        }
    }

    /// [`Shell::page_in`] in `look`, written by the server: `data-palette` and `data-theme` on
    /// `<html>`, the browser's colour scheme and bar colour, and no boot script, so the page
    /// shows the person's theme from its first paint without a script. The look is the
    /// request's [`ThemeCookie`] over the app's default ([`ThemeCookie::look`]).
    pub fn page_themed(
        &self,
        language: Language,
        look: Look,
        title: &str,
        path: &str,
        content: Markup,
    ) -> Markup {
        self.document(Variant::PLAIN, language, Some(look), title, path, content)
    }

    /// [`Shell::page_in`] in the look of the request being answered ([`current_look`]): inside
    /// [`with_look`] the person's theme, written by the server as [`Shell::page_themed`] writes
    /// it; outside it [`Shell::page_in`], whose boot script puts the person's theme on in the
    /// browser. For every page of an app with the layer, above all one built where no request is
    /// at hand (an error or a refusal in `IntoResponse`).
    pub fn page_current(
        &self,
        language: Language,
        title: &str,
        path: &str,
        content: Markup,
    ) -> Markup {
        self.document(
            Variant::PLAIN,
            language,
            current_look(),
            title,
            path,
            content,
        )
    }

    fn document(
        &self,
        variant: Variant<'_, '_>,
        language: Language,
        look: Option<Look>,
        title: &str,
        path: &str,
        content: Markup,
    ) -> Markup {
        let Variant {
            density,
            menu,
            brand,
            five_places,
        } = variant;
        let full_title = format!("{title} · {}", self.app);
        // The usage log's script and the page's route, only while the device records or the app
        // may ask (`log_asks`).
        let log = REQUEST_LOG.get().filter(|log| log.tagged());
        let items: Vec<NavItem> = match menu {
            Some(menu) => menu.to_vec(),
            None => self.nav.iter().copied().map(NavItem::from).collect(),
        };
        let head = match look {
            Some(look) => themed_head(look, &full_title),
            None => html! {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                meta name="color-scheme" content="light dark";
                @for (color, media) in tokens::theme_color_metas(Look::default()) {
                    meta name="theme-color" content=(color) media=[media];
                }
                title { (full_title) }
                script src=(*BOOT_LINK) {}
                link rel="stylesheet" href=(*CSS_LINK);
            },
        };
        html! {
            (DOCTYPE)
            html lang=(language.html_lang()) data-palette=[look.map(|l| l.palette.name())]
                data-theme=[look.and_then(|l| l.scheme.attribute())]
                data-density=[density.attribute()]
                data-route=[log.as_ref().map(|log| log.route.as_str())] {
                head {
                    (head)
                    (self.head)
                    @if !names_an_icon(self.head.0) {
                        (NO_ICON)
                    }
                    @if let Some(log) = log {
                        script src=(LOG_JS_PATH) defer data-kit=(env!("CARGO_PKG_VERSION"))
                            data-asks[log.asks] {}
                    }
                }
                body {
                    a class="skip-link" href="#main" { (language.skip_link()) }
                    div class="shell" {
                        nav class="nav" aria-label=(language.nav_label()) {
                            a class="brand" href="/" {
                                @if let Some(icon) = brand {
                                    (crate::ui::icon(icon))
                                }
                                span { (self.app) }
                            }
                            (nav_list(&items, path, language, five_places))
                        }
                        main id="main" class="main" tabindex="-1" {
                            div class="page" { (content) }
                        }
                    }
                }
            }
        }
    }
}

/// What a page of a [`Shell`] has besides the shell: the density and the navigation menu.
#[derive(Clone, Copy)]
struct Variant<'s, 'a> {
    density: Density,
    menu: Option<&'s [NavItem<'a>]>,
    brand: Option<Icon>,
    five_places: bool,
}

impl Variant<'_, '_> {
    /// The comfortable density and the shell's own `nav`.
    const PLAIN: Self = Variant {
        density: Density::Comfortable,
        menu: None,
        brand: None,
        five_places: false,
    };
}

/// A [`Shell`] in a [`Density`] ([`Shell::density`]) and/or with a navigation of [`NavItem`]s
/// ([`Shell::menu`]): the same four page methods, with `data-density` on `<html>`. A `const`, as the
/// shell is.
#[derive(Debug, Clone, Copy)]
pub struct DenseShell<'a> {
    shell: Shell<'a>,
    density: Density,
    menu: Option<&'a [NavItem<'a>]>,
    brand: Option<Icon>,
    five_places: bool,
}

impl<'a> DenseShell<'a> {
    fn variant(&self) -> Variant<'_, 'a> {
        Variant {
            density: self.density,
            menu: self.menu,
            brand: self.brand,
            five_places: self.five_places,
        }
    }

    /// The app's sign before its name in the side navigation (0.13.0), as `AppFrame`'s
    /// `brand_icon`. A shell without a menu gets one with
    /// `.density(Density::Comfortable).brand_icon(..)`, which keeps the normal density.
    pub const fn brand_icon(mut self, icon: Icon) -> Self {
        self.brand = Some(icon);
        self
    }

    /// At most five places in a phone's bar (0.13.0): with more than five entries the first
    /// four stay and every other one goes behind "More", the settings entry as its last line; an
    /// entry marked [`NavItem::in_more`] stays behind More. A wide screen lists all of them. The
    /// Leptos twin is `aba_ui::five_places`. It is a call, not a default, so no app loses a tab
    /// unasked.
    pub const fn five_places(mut self) -> Self {
        self.five_places = true;
        self
    }

    /// The same shell in `density` ([`Shell::density`]); keeps its [`Shell::menu`].
    pub const fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The same shell with `menu` in place of its navigation ([`Shell::menu`]); keeps its density.
    pub const fn menu(mut self, menu: &'a [NavItem<'a>]) -> Self {
        self.menu = Some(menu);
        self
    }

    /// [`Shell::page`] in this shell's density.
    pub fn page(&self, title: &str, path: &str, content: Markup) -> Markup {
        self.page_in(Language::default(), title, path, content)
    }

    /// [`Shell::page_in`] in this shell's density.
    pub fn page_in(&self, language: Language, title: &str, path: &str, content: Markup) -> Markup {
        self.shell
            .document(self.variant(), language, None, title, path, content)
    }

    /// [`Shell::page_themed`] in this shell's density.
    pub fn page_themed(
        &self,
        language: Language,
        look: Look,
        title: &str,
        path: &str,
        content: Markup,
    ) -> Markup {
        self.shell
            .document(self.variant(), language, Some(look), title, path, content)
    }

    /// [`Shell::page_current`] in this shell's density.
    pub fn page_current(
        &self,
        language: Language,
        title: &str,
        path: &str,
        content: Markup,
    ) -> Markup {
        self.shell.document(
            self.variant(),
            language,
            current_look(),
            title,
            path,
            content,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use axum::{body::Body, http::Request, middleware};
    use tower::ServiceExt;

    use super::*;
    use crate::test_util::{body_string, header_of};

    const SHELL: Shell = Shell {
        app: "Planner",
        nav: &[
            NavLink {
                href: "/",
                label: "Heute",
            },
            NavLink {
                href: "/aufgaben",
                label: "Aufgaben",
            },
        ],
        head: PreEscaped(r#"<link rel="manifest" href="/manifest.webmanifest">"#),
    };

    /// The custom properties the token table declares, and the three that are the same in every
    /// palette.
    fn declared() -> BTreeSet<&'static str> {
        let mut names: BTreeSet<&str> = tokens::ABA_LIGHT.entries().iter().map(|e| e.0).collect();
        names.extend(["--radius", "--pill-radius", "--nav-h", "--safe-b"]);
        names
    }

    /// The custom properties a rule of the stylesheet sets itself (a declaration `--name: ..;`,
    /// not a `var(--name)` read): local helpers such as the dock's placement (`--dock-bottom`,
    /// `--dock-lift`, 0.7.0), set by `.dock`, `.fab` and `:root:has(.discard-bar)` and read in the
    /// same rules. A partial needs no list for them: setting one in a rule declares it.
    fn set_in_rules() -> BTreeSet<&'static str> {
        let mut names = BTreeSet::new();
        for (at, _) in CSS.match_indices("--") {
            let before = CSS[..at].chars().next_back();
            if !matches!(before, Some(c) if c.is_whitespace() || c == '{' || c == ';') {
                continue;
            }
            let rest = &CSS[at..];
            let end = rest[2..]
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .map_or(rest.len(), |n| n + 2);
            if rest[end..].trim_start().starts_with(':') && end > 2 {
                names.insert(&rest[..end]);
            }
        }
        names
    }

    /// Tokens an app sets itself (on `:root`) that the stylesheet reads with a fallback and never
    /// declares, so the app's value wins wherever the app sets it. `--discard-h` (0.5.2) is set
    /// on `<html>` at run time by aba-ui's DiscardBar (its height, for the scroll padding).
    /// `--sticky-top` (0.6.0) is the height of an app's own sticky header: the sticky FilterBar
    /// and the sticky day headings sit under it (0 without it). `--filter-bar-h` (0.6.0) is the
    /// height of a sticky FilterBar on a page that also has sticky DayGroups (0 without it).
    const SET_BY_THE_APP: [&str; 15] = [
        "--toasts-top",
        // 0.9.0: the side anchors of the toast stack, 0 without them.
        "--toasts-left",
        "--toasts-right",
        "--discard-h",
        "--sticky-top",
        "--filter-bar-h",
        // The chart script (and the Leptos chart) set the tooltip place through the CSSOM.
        "--tip-x",
        "--tip-y",
        // The action menu's sideways shift into the viewport, written through the CSSOM (0.9.0).
        "--menu-x",
        // The time a HoldButton is held, written through the CSSOM (0.10.0).
        "--hold-time",
        // How far its bar is while the hold waits in a gap (0.11.0).
        "--hold-part",
        // The height of the strip over the pages, written on <html> by aba-ui's Shell (0.10.0).
        "--strip-h",
        // The place and the width of the notices over everything (0.12.0).
        "--over-top",
        "--over-bottom",
        "--over-width",
    ];

    #[test]
    fn every_token_the_stylesheet_uses_is_declared() {
        let tokens = declared();
        assert!(tokens.contains("--primary") && tokens.contains("--bg"));
        let mut used: BTreeSet<&str> = CSS
            .split("var(")
            .skip(1)
            .filter_map(|rest| rest.split([')', ',']).next())
            .map(str::trim)
            .collect();
        assert!(used.len() > 10, "{used:?}");
        // An app's own token: used only with a fallback, never declared.
        for name in SET_BY_THE_APP {
            assert!(used.remove(name), "{name} is not used");
            assert_eq!(
                CSS.matches(&format!("var({name})")).count(),
                0,
                "{name} without a fallback"
            );
            // The one place without a strip above it: `main` of a full-screen frame scrolls below it.
            let css = CSS.replace("  --strip-h: 0px;", "");
            assert!(!css.contains(&format!("  {name}:")), "{name} is declared");
        }
        let local = set_in_rules();
        assert!(local.contains("--dock-bottom"), "{local:?}");
        let missing: Vec<_> = used
            .difference(&tokens)
            .filter(|name| !local.contains(*name))
            .collect();
        assert!(missing.is_empty(), "used but not declared: {missing:?}");
        // Every declared token is used by a rule of the kit (the status tokens by its own ok and
        // info badges and notices among them), except those listed as only for an app's rules.
        let unused: Vec<_> = tokens
            .difference(&used)
            .filter(|name| !aba_core::tokens::FOR_THE_APP.contains(*name))
            .collect();
        assert!(unused.is_empty(), "declared but never used: {unused:?}");
        for name in aba_core::tokens::FOR_THE_APP {
            assert!(tokens.contains(name), "{name} is not in the table");
        }
        // Every one is declared in the stylesheet, as the table generates it.
        for name in &tokens {
            assert!(CSS.contains(&format!("  {name}: ")), "{name}");
        }
    }

    /// The pieces of the stylesheet that never hold text, so a full pill is right for them: the
    /// tab bar's icon pill, the switch track, the progress and meter bars (and their value parts)
    /// and the round month step (an icon).
    const NEVER_TEXT: [&str; 5] = [
        ".nav-link .icon",
        ".toggle-track",
        ".progress",
        ".meter",
        ".month-step",
    ];

    #[test]
    fn no_rule_that_can_hold_wrapping_text_has_a_999px_radius() {
        let found = wrapping_pill_rules(CSS, &NEVER_TEXT);
        assert!(
            found.is_empty(),
            "use var(--pill-radius) (or white-space: nowrap): {found:?}"
        );
        // The check sees the old rules: a chip with the literal is found.
        let old = CSS.replacen(
            "border-radius: var(--pill-radius);",
            "border-radius: 999px;",
            1,
        );
        assert_eq!(wrapping_pill_rules(&old, &NEVER_TEXT).len(), 1);
        // The pieces that never hold text keep their literal on purpose.
        assert!(CSS.contains("border-radius: 999px;"));
    }

    #[test]
    fn the_boot_scripts_bar_colours_are_the_token_tables() {
        // aba-boot.js writes the theme-color metas after a change at run time from its own table.
        for palette in aba_core::theme::Palette::ALL {
            let line = format!(
                "{}: [\"{}\", \"{}\"]",
                palette.name(),
                tokens::theme_color(palette, false),
                tokens::theme_color(palette, true)
            );
            assert!(BOOT_JS.contains(&line), "aba-boot.js lacks {line}");
        }
    }

    #[test]
    fn the_stylesheet_holds_the_generated_tokens() {
        let generated = tokens::generated_css().expect("the table generates the tokens");
        assert!(CSS.contains(generated.trim_end()), "run `cargo xtask css`");
        assert!(tokens::contrast_failures().is_empty());
    }

    #[test]
    fn the_stylesheet_needs_nothing_from_outside() {
        for forbidden in ["url(", "@import", "@font-face", "http:", "https:", "//"] {
            assert!(!CSS.contains(forbidden), "{forbidden}");
        }
        // The page's theme-color metas are the light primary and the dark background.
        assert!(CSS.contains("--primary: #2f6b3a;"));
        assert!(CSS.contains("--bg: #141713;"));
    }

    /// The body of the top-level rule `selector { ... }` (one that starts a line).
    fn rule(selector: &str) -> &'static str {
        let start = CSS
            .find(&format!("\n{selector} {{"))
            .unwrap_or_else(|| panic!("no rule for {selector}"));
        let rest = &CSS[start..];
        &rest[..rest.find('}').expect("an unclosed rule")]
    }

    #[test]
    fn a_long_word_breaks_inside_the_page() {
        // Everything in <main> inherits the break rule, so no text can widen the page ...
        assert!(rule(".main").contains("overflow-wrap: anywhere;"));
        // ... and a label next to a long value is not squeezed apart by it: the pair wraps onto
        // two lines, and the value may shrink below its longest word.
        assert!(rule(".kv > div").contains("flex-wrap: wrap;"));
        assert!(rule(".kv dd").contains("min-width: 0;"));
        // The navigation is outside <main>: its labels are not affected.
        assert!(!rule(".nav-link").contains("overflow-wrap"));
    }

    #[test]
    fn controls_drawn_by_colour_alone_have_forced_colors_rules() {
        let start = CSS
            .find("@media (forced-colors: active)")
            .expect("forced-colors rules");
        let forced = &CSS[start..];
        for selector in [
            ":focus-visible",
            ".check-line.toggle input:checked + .toggle-track",
            ".theme-own-switch[aria-checked=\"true\"] > .toggle-track",
            ".toggle-track::after",
            ".segmented-options button[aria-pressed=\"true\"]",
            ".swatch[aria-pressed=\"true\"]",
            ".tab-dot.on",
            ".chip:has(.chip-input:checked)",
            ".chip:has(:focus-visible)",
            ".progress::-webkit-progress-value",
            ".progress.neutral::-webkit-progress-value",
            ".progress.warn::-webkit-progress-value",
            ".meter::-webkit-meter-optimum-value",
            ".radio-group.inline .radio-card:has(input:checked)",
            ".row[aria-current]",
            ".spinner",
        ] {
            assert!(forced.contains(selector), "{selector}");
        }
        // System colours, which a forced-colors page keeps.
        assert!(forced.contains("Highlight;") && forced.contains("CanvasText;"));
    }

    async fn get_css(if_none_match: Option<&str>) -> Response {
        let mut request = Request::builder().uri(CSS_PATH);
        if let Some(tag) = if_none_match {
            request = request.header("if-none-match", tag);
        }
        router::<()>()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn the_stylesheet_is_served_and_revalidated() {
        let response = get_css(None).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            header_of(&response, "content-type"),
            "text/css; charset=utf-8"
        );
        assert_eq!(header_of(&response, "cache-control"), "no-cache");
        let etag = header_of(&response, "etag").to_owned();
        assert!(
            etag.starts_with('"') && etag.ends_with('"') && etag.len() == 18,
            "{etag}"
        );
        assert_eq!(body_string(response).await, CSS);

        for tag in [etag.clone(), format!("W/{etag}"), format!("\"x\", {etag}")] {
            let response = get_css(Some(&tag)).await;
            assert_eq!(response.status(), StatusCode::NOT_MODIFIED, "{tag}");
            assert_eq!(header_of(&response, "etag"), etag);
            assert_eq!(body_string(response).await, "");
        }
        let response = get_css(Some("\"another-version\"")).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    /// A page links the two files by their version. Under that address the browser may keep
    /// them; a page of another build gets today's file and asks again.
    #[tokio::test]
    async fn a_file_asked_for_by_its_version_is_kept() {
        let version = files_version();
        assert!(version.len() == 16 && version.bytes().all(|b| b.is_ascii_hexdigit()));
        for (path, body) in [(CSS_PATH, CSS), (BOOT_PATH, BOOT_JS)] {
            for (query, caching) in [
                (
                    format!("?v={version}"),
                    "public, max-age=31536000, immutable",
                ),
                ("?v=0123456789abcdef".to_owned(), "no-cache"),
                ("?v=".to_owned(), "no-cache"),
                (String::new(), "no-cache"),
            ] {
                let request = Request::builder()
                    .uri(format!("{path}{query}"))
                    .body(Body::empty())
                    .unwrap();
                let response = router::<()>().oneshot(request).await.unwrap();
                assert_eq!(response.status(), StatusCode::OK);
                assert_eq!(
                    header_of(&response, "cache-control"),
                    caching,
                    "{path}{query}"
                );
                assert_eq!(body_string(response).await, body, "{path}{query}");
            }
        }
    }

    #[tokio::test]
    async fn the_boot_script_is_served_as_javascript() {
        let response = router::<()>()
            .oneshot(
                Request::builder()
                    .uri(BOOT_PATH)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        // nosniff (security_headers) refuses a script served as anything else.
        assert_eq!(
            header_of(&response, "content-type"),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(header_of(&response, "cache-control"), "no-cache");
        assert_eq!(body_string(response).await, BOOT_JS);
    }

    #[tokio::test]
    async fn the_chart_script_is_served_as_javascript() {
        let response = router::<()>()
            .oneshot(
                Request::builder()
                    .uri(CHART_PATH)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            header_of(&response, "content-type"),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(header_of(&response, "cache-control"), "no-cache");
        let etag = header_of(&response, "etag").to_owned();
        assert_eq!(body_string(response).await, CHART_JS);
        let again = router::<()>()
            .oneshot(
                Request::builder()
                    .uri(CHART_PATH)
                    .header(header::IF_NONE_MATCH, &etag)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(again.status(), StatusCode::NOT_MODIFIED);
        // It never writes HTML, never runs a string as code and never sets a style attribute
        // or the whole inline style (the CSP); setAttribute only ever gets a literal name.
        for forbidden in [
            "innerHTML",
            "outerHTML",
            "insertAdjacentHTML",
            "document.write",
            "eval(",
            "new Function",
            ".cssText",
            "setAttribute(\"style\"",
            "setAttribute('style'",
            "setAttribute(`",
        ] {
            assert!(!CHART_JS.contains(forbidden), "{forbidden}");
        }
        for (k, _) in CHART_JS.match_indices("setAttribute(") {
            let quote = CHART_JS[k + "setAttribute(".len()..].chars().next();
            assert!(
                matches!(quote, Some('"' | '\'')),
                "setAttribute with a name that is not a literal"
            );
        }
    }

    #[tokio::test]
    async fn the_number_script_is_served_as_javascript_and_is_csp_clean() {
        let get = |etag: Option<String>| async move {
            let mut request = Request::builder().uri(NUMBER_PATH);
            if let Some(etag) = etag {
                request = request.header(header::IF_NONE_MATCH, etag);
            }
            router::<()>()
                .oneshot(request.body(Body::empty()).unwrap())
                .await
                .unwrap()
        };
        let response = get(None).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            header_of(&response, "content-type"),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(header_of(&response, "cache-control"), "no-cache");
        let etag = header_of(&response, "etag").to_owned();
        assert_eq!(body_string(response).await, NUMBER_JS);
        assert_eq!(
            get(Some(etag)).await.status(),
            StatusCode::NOT_MODIFIED,
            "revalidates with its ETag"
        );
        // It never writes HTML, never runs a string as code and never touches a style (the CSP).
        for forbidden in [
            "innerHTML",
            "outerHTML",
            "insertAdjacentHTML",
            "document.write",
            "eval(",
            "new Function",
            ".cssText",
            "setAttribute(",
            ".style",
        ] {
            assert!(!NUMBER_JS.contains(forbidden), "{forbidden}");
        }
    }

    #[tokio::test]
    async fn the_more_and_pager_scripts_are_served_as_javascript_and_are_csp_clean() {
        for (path, script) in [
            (MORE_PATH, MORE_JS),
            (PAGER_PATH, PAGER_JS),
            (LIVE_PATH, LIVE_JS),
            (LOG_JS_PATH, LOG_JS),
        ] {
            let get = |etag: Option<String>| async move {
                let mut request = Request::builder().uri(path);
                if let Some(etag) = etag {
                    request = request.header(header::IF_NONE_MATCH, etag);
                }
                router::<()>()
                    .oneshot(request.body(Body::empty()).unwrap())
                    .await
                    .unwrap()
            };
            let response = get(None).await;
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert_eq!(
                header_of(&response, "content-type"),
                "text/javascript; charset=utf-8"
            );
            assert_eq!(header_of(&response, "cache-control"), "no-cache");
            let etag = header_of(&response, "etag").to_owned();
            assert_eq!(body_string(response).await, script);
            assert_eq!(
                get(Some(etag)).await.status(),
                StatusCode::NOT_MODIFIED,
                "{path} revalidates with its ETag"
            );
            // Neither writes HTML, runs a string as code or touches a style (the CSP).
            for forbidden in [
                "innerHTML",
                "outerHTML",
                "insertAdjacentHTML",
                "document.write",
                "eval(",
                "new Function",
                ".cssText",
                "setAttribute(\"style\"",
                "setAttribute('style'",
                ".style",
            ] {
                // The live script reads a part's HTML to compare it; no script writes any.
                let found = if path == LIVE_PATH && forbidden == "innerHTML" {
                    ["innerHTML =", "innerHTML=", "innerHTML +="]
                        .iter()
                        .any(|write| script.contains(write))
                } else {
                    script.contains(forbidden)
                };
                assert!(!found, "{path}: {forbidden}");
            }
        }
    }

    #[test]
    fn the_boot_script_knows_what_the_rust_side_knows() {
        // aba-boot.js repeats aba_core::theme's rules in JavaScript; these must agree.
        assert!(BOOT_JS.contains(&format!("var NAME = \"{COOKIE_NAME}\";")));
        // How it builds the own cookie's name from this and the port, and every line it writes, is
        // compared in a browser with aba_core (aba-browser-tests, tests/theme_own.rs).
        assert!(BOOT_JS.contains(&format!("var OWN = \"{OWN_COOKIE_NAME}\";")));
        assert!(BOOT_JS.contains(&format!("var MAX_AGE = {COOKIE_MAX_AGE};")));
        assert!(BOOT_JS.contains(&format!("var SHARED = \"{SHARED_DOMAIN}\";")));
        let schemes: Vec<String> = Scheme::ALL
            .iter()
            .map(|s| format!("\"{}\"", s.as_str()))
            .collect();
        assert!(BOOT_JS.contains(&format!("var SCHEMES = [{}];", schemes.join(", "))));
        let palettes: Vec<String> = Palette::ALL
            .iter()
            .map(|p| format!("\"{}\"", p.name()))
            .collect();
        assert!(BOOT_JS.contains(&format!("var PALETTES = [{}];", palettes.join(", "))));
        // It reads its own tag's data attributes, and it never writes HTML.
        assert!(BOOT_JS.contains("document.currentScript"));
        assert!(!BOOT_JS.contains("innerHTML") && !BOOT_JS.contains("document.write"));
    }

    #[test]
    fn the_etag_follows_the_content() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_ne!(fnv1a(b"--bg: #fff"), fnv1a(b"--bg: #000"));
    }

    /// No inline script or style: what the Content-Security-Policy refuses.
    #[track_caller]
    fn assert_no_inline_code(page: &str) {
        for forbidden in ["<script>", "<style", "style=", "onclick", "javascript:"] {
            assert!(!page.contains(forbidden), "{forbidden}");
        }
        let boot = format!(" src=\"/aba/aba-boot.js?v={}\"></script>", files_version());
        for script in page.split("<script").skip(1) {
            assert!(script.starts_with(&boot), "{script}");
        }
    }

    #[test]
    fn the_page_is_the_shell_around_the_content() {
        let page = SHELL
            .page("Aufgaben", "/aufgaben", html! { h1 { "Aufgaben" } })
            .into_string();
        assert!(
            page.starts_with("<!DOCTYPE html><html lang=\"de\"><head>"),
            "{page}"
        );
        for part in [
            r#"<meta charset="utf-8">"#,
            r#"<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">"#,
            r#"<meta name="color-scheme" content="light dark">"#,
            r##"<meta name="theme-color" content="#2f6b3a" media="(prefers-color-scheme: light)">"##,
            r##"<meta name="theme-color" content="#141713" media="(prefers-color-scheme: dark)">"##,
            // The boot script before the stylesheet: the theme is on <html> before the first
            // paint, and the script does not wait for the stylesheet. Both with their version.
            &format!(
                r#"<title>Aufgaben · Planner</title><script src="/aba/aba-boot.js?v={0}"></script><link rel="stylesheet" href="/aba/aba-theme.css?v={0}">"#,
                files_version()
            ),
            // The app names no icon: an empty one, so the browser asks for no /favicon.ico.
            r#"<link rel="manifest" href="/manifest.webmanifest"><link rel="icon" href="data:,"></head>"#,
            r##"<body><a class="skip-link" href="#main">Zum Inhalt springen</a>"##,
            r#"<nav class="nav" aria-label="Hauptnavigation"><a class="brand" href="/"><span>Planner</span></a>"#,
            r#"<li><a class="nav-link" href="/"><span class="nav-label">Heute</span></a></li>"#,
            r#"<a class="nav-link" href="/aufgaben" aria-current="page"><span class="nav-label">Aufgaben</span></a>"#,
            r#"<main id="main" class="main" tabindex="-1"><div class="page"><h1>Aufgaben</h1></div></main>"#,
        ] {
            assert!(page.contains(part), "missing {part}\nin {page}");
        }
        assert!(page.ends_with("</div></body></html>"), "{page}");
        assert_no_inline_code(&page);
    }

    #[test]
    fn the_compact_density_is_one_attribute_on_html_and_nothing_else() {
        let content = || html! { h1 { "Heute" } };
        let plain = SHELL.page("Heute", "/", content()).into_string();
        assert!(!plain.contains("data-density"), "{plain}");

        let compact = SHELL.density(Density::Compact);
        let dense = compact.page("Heute", "/", content()).into_string();
        assert!(
            dense.starts_with("<!DOCTYPE html><html lang=\"de\" data-density=\"compact\"><head>"),
            "{dense}"
        );
        // The comfortable density is the plain shell, and only the attribute differs.
        let same = SHELL
            .density(Density::Comfortable)
            .page("Heute", "/", content())
            .into_string();
        assert_eq!(plain, same);
        assert_eq!(dense.replace(" data-density=\"compact\"", ""), plain);

        // Every page method of the shell is there, with the look written by the server too.
        let themed = compact
            .page_themed(
                Language::English,
                Look::new(Scheme::Dark, Palette::Ocean),
                "Today",
                "/",
                content(),
            )
            .into_string();
        assert!(
            themed.contains("data-density=\"compact\"") && themed.contains("data-theme=\"dark\""),
            "{themed}"
        );
        assert!(
            compact
                .page_in(Language::English, "Today", "/", content())
                .into_string()
                .contains("data-density=\"compact\"")
        );
        assert!(
            compact
                .page_current(Language::English, "Today", "/", content())
                .into_string()
                .contains("data-density=\"compact\"")
        );
        assert_no_inline_code(&dense);
    }

    #[test]
    fn the_shell_speaks_the_language_it_is_given() {
        let content = || html! { h1 { "Aufgaben" } };
        let german = SHELL.page("Aufgaben", "/aufgaben", content()).into_string();
        let english = SHELL
            .page_in(Language::English, "Aufgaben", "/aufgaben", content())
            .into_string();

        // Without a language the page is what it always was: German.
        let explicit = SHELL
            .page_in(Language::German, "Aufgaben", "/aufgaben", content())
            .into_string();
        assert_eq!(german, explicit);
        assert!(german.starts_with("<!DOCTYPE html><html lang=\"de\"><head>"));

        assert!(
            english.starts_with("<!DOCTYPE html><html lang=\"en\"><head>"),
            "{english}"
        );
        assert!(english.contains(r##"<a class="skip-link" href="#main">Skip to content</a>"##));
        assert!(english.contains(
            r#"<nav class="nav" aria-label="Main navigation"><a class="brand" href="/">"#
        ));
        for german_text in ["Zum Inhalt springen", "Hauptnavigation", "lang=\"de\""] {
            assert!(!english.contains(german_text), "{german_text}");
        }

        // Exactly those three places differ: the German page with them swapped is the English one.
        let swapped = german
            .replace("lang=\"de\"", "lang=\"en\"")
            .replace("Zum Inhalt springen", "Skip to content")
            .replace("Hauptnavigation", "Main navigation");
        assert_eq!(swapped, english);

        // The English shell is as free of inline script and style as the German one.
        assert_no_inline_code(&english);
    }

    #[test]
    fn a_themed_page_carries_the_look_and_needs_no_script() {
        let content = || html! { h1 { "Aufgaben" } };
        let look = Look::new(Scheme::Dark, Palette::Ember);
        let page = SHELL
            .page_themed(Language::German, look, "Aufgaben", "/aufgaben", content())
            .into_string();
        assert!(
            page.starts_with(
                r#"<!DOCTYPE html><html lang="de" data-palette="ember" data-theme="dark"><head>"#
            ),
            "{page}"
        );
        for part in [
            r#"<meta name="color-scheme" content="dark">"#,
            // The bar follows the picked scheme, not the system's.
            r##"<meta name="theme-color" content="#0b0f14">"##,
            &format!(
                r#"<title>Aufgaben · Planner</title><link rel="stylesheet" href="/aba/aba-theme.css?v={}">"#,
                files_version()
            ),
        ] {
            assert!(page.contains(part), "missing {part}\nin {page}");
        }
        assert!(!page.contains("<script") && !page.contains("media=\"(prefers"));
        assert_no_inline_code(&page);
        // The system's scheme: no data-theme, both bar colours by media query.
        let page = SHELL
            .page_themed(
                Language::English,
                Look::palette(Palette::Ocean),
                "Tasks",
                "/",
                content(),
            )
            .into_string();
        assert!(page.starts_with(r#"<!DOCTYPE html><html lang="en" data-palette="ocean"><head>"#));
        assert!(page.contains(r#"<meta name="color-scheme" content="light dark">"#));
        assert!(page.contains(
            r##"<meta name="theme-color" content="#1d5fa8" media="(prefers-color-scheme: light)">"##
        ));
        // The body is the same as page_in's: only the head and <html> differ.
        let body = |page: &str| page[page.find("<body>").unwrap()..].to_string();
        let plain = SHELL
            .page_in(Language::English, "Tasks", "/", content())
            .into_string();
        assert_eq!(body(&page), body(&plain));
    }

    #[test]
    fn a_page_gets_an_empty_icon_unless_the_app_names_one() {
        let content = || html! { h1 { "Aufgaben" } };
        let empty = r#"<link rel="icon" href="data:,">"#;
        // No icon in the app's head: the empty one, in both kinds of page.
        let page = SHELL.page("Aufgaben", "/aufgaben", content()).into_string();
        assert_eq!(page.matches(empty).count(), 1, "{page}");
        let themed = SHELL
            .page_themed(Language::English, Look::default(), "Tasks", "/", content())
            .into_string();
        assert_eq!(themed.matches(empty).count(), 1, "{themed}");
        // The app's own icon, in any spelling of rel: no second one.
        for head in [
            r#"<link rel="icon" href="/icon.svg" type="image/svg+xml">"#,
            r#"<link rel="shortcut icon" href="/favicon.png">"#,
            r#"<link href="/i.png" REL='Icon'>"#,
            r#"<link rel=icon href="/i.png">"#,
        ] {
            let shell = Shell {
                head: PreEscaped(head),
                ..SHELL
            };
            let page = shell.page("Aufgaben", "/aufgaben", content()).into_string();
            assert!(!page.contains(empty), "{head}: {page}");
            assert!(page.contains(head), "{page}");
        }
        // An apple-touch-icon or a manifest is no page icon.
        assert!(!names_an_icon(
            r#"<link rel="apple-touch-icon" href="/a.png"><link rel="manifest" href="/m">"#
        ));
        assert!(names_an_icon(
            r#"<link rel="alternate icon" href="/i.ico">"#
        ));
    }

    #[test]
    fn the_apps_own_texts_are_not_translated() {
        // A title or a label that happens to be a German shell text stays as the app wrote it.
        let shell = Shell {
            app: "Hauptnavigation",
            nav: &[NavLink {
                href: "/",
                label: "Zum Inhalt springen",
            }],
            head: PreEscaped(""),
        };
        let page = shell
            .page_in(
                Language::English,
                "Zum Inhalt springen",
                "/",
                html! { p { "Hauptnavigation" } },
            )
            .into_string();
        assert!(page.contains("<title>Zum Inhalt springen · Hauptnavigation</title>"));
        assert!(page.contains(r#"<span class="nav-label">Zum Inhalt springen</span>"#));
        assert!(page.contains("<p>Hauptnavigation</p>"));
        assert!(
            page.contains(">Skip to content</a>")
                && page.contains(r#"aria-label="Main navigation""#)
        );
    }

    #[test]
    fn texts_are_escaped_and_only_the_head_extra_is_raw() {
        let shell = Shell {
            app: "A&B",
            nav: &[NavLink {
                href: "/a\"b",
                label: "<i>x</i>",
            }],
            head: PreEscaped(""),
        };
        let page = shell
            .page("<b>Titel</b>", "/", html! { p { "1 < 2" } })
            .into_string();
        assert!(page.contains("<title>&lt;b&gt;Titel&lt;/b&gt; · A&amp;B</title>"));
        assert!(page.contains(r#"href="/a&quot;b""#));
        assert!(page.contains("&lt;i&gt;x&lt;/i&gt;"));
        assert!(page.contains("<p>1 &lt; 2</p>"));
        assert!(!page.contains("<b>") && !page.contains("<i>"));
    }

    #[test]
    fn one_navigation_entry_is_current() {
        assert!(nav_active("/", "/"));
        assert!(!nav_active("/", "/aufgaben"));
        assert!(nav_active("/aufgaben", "/aufgaben"));
        assert!(nav_active("/aufgaben", "/aufgaben/42"));
        assert!(!nav_active("/aufgaben", "/aufgabenliste"));
        assert!(!nav_active("/aufgaben", "/"));

        let current = |path: &str| {
            SHELL
                .page("x", path, html! {})
                .into_string()
                .matches("aria-current=\"page\"")
                .count()
        };
        assert_eq!(current("/"), 1);
        assert_eq!(current("/aufgaben/42"), 1);
        assert_eq!(current("/anderswo"), 0);
    }

    #[test]
    fn every_class_of_the_shell_is_styled() {
        let page = SHELL.page("x", "/", html! {}).into_string();
        let classes: BTreeSet<&str> = page
            .split("class=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .flat_map(str::split_whitespace)
            .collect();
        assert!(
            classes.contains("shell") && classes.contains("nav-link"),
            "{classes:?}"
        );
        for class in classes {
            // The label needs no rule of its own; everything else has one.
            if class != "nav-label" {
                assert!(
                    CSS.contains(&format!(".{class} {{")) || CSS.contains(&format!(".{class},")),
                    "{class}"
                );
            }
        }
    }

    #[test]
    fn the_picker_form_is_the_contracts() {
        let look = Look::new(Scheme::Dark, Palette::Ember);
        for (own, fixture) in [
            (Some(false), "themes/theme-picker"),
            (Some(true), "themes/theme-picker-own"),
            (None, "themes/theme-picker-plain"),
        ] {
            let html = crate::ui::theme_picker_with(Language::English, "/settings", look, own)
                .into_string();
            aba_contract::assert_fixture(fixture, &html);
            aba_contract::assert_csp_clean(&html);
            aba_contract::assert_styled(&html, CSS, &[]);
        }
    }

    /// Posts `body` to an app at `host` whose browser holds `cookies`; the way back and the cookie
    /// lines of the answer.
    async fn post_at(host: &str, cookies: &str, body: &str) -> (String, Vec<String>) {
        let response = post_theme(body, &[("host", host), ("cookie", cookies)]).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        (
            header_of(&response, "location").to_string(),
            set_cookies(&response),
        )
    }

    const YEAR: &str = "Path=/; Max-Age=31536000; SameSite=Lax";
    const GONE: &str = "Path=/; Max-Age=0; SameSite=Lax";

    #[tokio::test]
    async fn the_switch_and_the_picks_store_where_they_belong() {
        let here = "127.0.0.1:8329";
        let mine = "aba_theme=scheme=light; aba_theme_app_8329=scheme=dark&palette=plum";
        for (what, host, cookies, body, to, lines) in [
            (
                "on starts as the look the page shows, also the app's default",
                here,
                "aba_theme=scheme=dark",
                "back=/settings&own=on&shown=scheme%3Ddark%26palette%3Dember",
                "/settings#theme-own",
                vec![format!(
                    "aba_theme_app_8329=scheme=dark&palette=ember; {YEAR}"
                )],
            ),
            (
                "on without a look: both parts all the same",
                here,
                "aba_theme=scheme=dark",
                "back=/&own=on",
                "/#theme-own",
                vec![format!(
                    "aba_theme_app_8329=scheme=dark&palette=aba; {YEAR}"
                )],
            ),
            (
                "a pick changes the own theme only",
                here,
                mine,
                "back=/settings&palette=ocean&shown=scheme%3Ddark%26palette%3Dplum",
                "/settings",
                vec![format!(
                    "aba_theme_app_8329=scheme=dark&palette=ocean; {YEAR}"
                )],
            ),
            (
                "a part the own theme does not name is the one the page shows",
                here,
                "aba_theme=palette=ocean; aba_theme_app_8329=scheme=dark&palette=neon",
                "back=/&scheme=light&shown=scheme%3Ddark%26palette%3Dember",
                "/",
                vec![format!(
                    "aba_theme_app_8329=scheme=light&palette=ember; {YEAR}"
                )],
            ),
            (
                "off takes the own one away and leaves the shared one",
                here,
                mine,
                "back=/settings?tab=2%23old&own=off&shown=scheme%3Ddark%26palette%3Dplum",
                "/settings?tab=2#theme-own",
                vec![format!("aba_theme_app_8329=; {GONE}")],
            ),
            (
                "the app on the next port picks for all",
                "127.0.0.1:8330",
                mine,
                "back=/&palette=ocean&shown=scheme%3Dlight%26palette%3Daba",
                "/",
                vec![format!("aba_theme=scheme=light&palette=ocean; {YEAR}")],
            ),
            (
                "under the shared domain: no Domain on the own one",
                "app.abaserver.net",
                "aba_theme=palette=plum",
                "back=/&own=on&shown=scheme%3Dsystem%26palette%3Dplum",
                "/#theme-own",
                vec![format!(
                    "aba_theme_app=scheme=system&palette=plum; {YEAR}; Secure"
                )],
            ),
            (
                "and off there",
                "app.abaserver.net",
                "aba_theme=palette=plum; aba_theme_app=scheme=dark&palette=aba",
                "back=/&own=off",
                "/#theme-own",
                vec![format!("aba_theme_app=; {GONE}; Secure")],
            ),
            (
                "a word the switch does not know is no switch",
                here,
                "aba_theme=scheme=dark",
                "back=/&own=maybe",
                "/",
                vec![format!("aba_theme=scheme=dark; {YEAR}")],
            ),
        ] {
            let got = post_at(host, cookies, body).await;
            assert_eq!(got, (to.to_string(), lines), "{what}");
        }
    }

    #[tokio::test]
    async fn the_switch_of_another_site_is_refused() {
        for own in ["on", "off"] {
            let request = Request::builder()
                .method("POST")
                .uri(THEME_PATH)
                .header("content-type", "application/x-www-form-urlencoded")
                .header("host", "app.abaserver.net")
                .header("origin", "https://evil.example")
                .header("sec-fetch-site", "cross-site")
                .body(Body::from(format!("back=/&own={own}")))
                .unwrap();
            let response = app().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
            assert!(set_cookies(&response).is_empty());
        }
    }

    #[tokio::test]
    async fn the_server_writes_the_own_look_and_the_picker_knows_it() {
        async fn page(theme: ThemeCookie) -> Markup {
            let look = theme.look(Palette::Ember);
            let picker = crate::ui::theme_section(Language::English, "/", look);
            SHELL.page_themed(Language::English, look, "Settings", "/", picker)
        }
        async fn current() -> Markup {
            let look = current_look().unwrap();
            let picker = crate::ui::theme_section(Language::English, "/", look);
            SHELL.page_current(Language::English, "Settings", "/", picker)
        }
        // An app that has only the guard (its pages ask ThemeCookie), and one with `with_look`.
        let guarded = || {
            Router::new()
                .route("/", get(page))
                .layer(middleware::from_fn(crate::http::reject_cross_site_writes))
        };
        let layered = || {
            Router::new()
                .route("/", get(current))
                .layer(middleware::from_fn_with_state(
                    Look::palette(Palette::Ember),
                    with_look,
                ))
        };
        let cookies = "aba_theme=scheme=light; aba_theme_app_8329=scheme=dark&palette=plum";
        for (host, uri, look, checked) in [
            (
                Some("127.0.0.1:8329"),
                "/",
                r#"data-palette="plum" data-theme="dark""#,
                true,
            ),
            (
                Some("127.0.0.1:8330"),
                "/",
                r#"data-palette="ember" data-theme="light""#,
                false,
            ),
            (
                None,
                "/",
                r#"data-palette="ember" data-theme="light""#,
                false,
            ),
            // HTTP/2: the address instead of a Host header.
            (
                None,
                "http://127.0.0.1:8329/",
                r#"data-palette="plum" data-theme="dark""#,
                true,
            ),
        ] {
            for app in [guarded(), layered()] {
                let mut request = Request::builder().uri(uri).header("cookie", cookies);
                if let Some(host) = host {
                    request = request.header("host", host);
                }
                let request = request.body(Body::empty()).unwrap();
                let html = body_string(app.oneshot(request).await.unwrap()).await;
                assert!(
                    html.contains(&format!(r#"<html lang="en" {look}>"#)),
                    "{host:?} {uri}: {html}"
                );
                assert!(
                    html.contains(&format!(r#"role="switch" aria-checked="{checked}""#)),
                    "{host:?} {uri}: {html}"
                );
            }
        }
        // The state belongs to its own request; the guard alone tells nobody a look or a log.
        assert_eq!(current_own(), None);
        async fn known() -> String {
            format!(
                "{:?} {:?} {:?}",
                current_own(),
                current_look(),
                current_log()
            )
        }
        let app = Router::new()
            .route("/", get(known))
            .layer(middleware::from_fn(crate::http::reject_cross_site_writes));
        let request = Request::builder()
            .uri("/")
            .header("cookie", "aba_uilog=itself")
            .body(Body::empty())
            .unwrap();
        let said = body_string(app.oneshot(request).await.unwrap()).await;
        assert_eq!(said, "Some(false) None None");
    }

    #[tokio::test]
    async fn the_theme_page_has_the_switch() {
        for (host, checked, palette) in [
            ("127.0.0.1:8329", "true", "plum"),
            ("127.0.0.1", "false", "aba"),
        ] {
            let page = get_theme_page(
                "/aba/theme?lang=en",
                &[
                    ("host", host),
                    ("cookie", "aba_theme_app_8329=scheme=dark&palette=plum"),
                ],
            )
            .await;
            assert!(page.contains(&format!(r#"data-palette="{palette}""#)));
            let switch = format!(r#"role="switch" aria-checked="{checked}""#);
            assert!(page.contains(&switch), "{host}: {page}");
        }
    }

    #[test]
    fn only_a_path_of_this_app_is_a_way_back() {
        for good in ["/", "/settings", "/a/b?c=1&d=2#e", "/%C3%BCber"] {
            assert_eq!(safe_back(Some(good)), good);
        }
        for bad in [
            None,
            Some(""),
            Some("settings"),
            Some("//evil.example/x"),
            Some("/\\evil.example"),
            Some("https://evil.example/"),
            Some("/a b"),
            Some("/über"),
            Some("/a\r\nSet-Cookie: x=1"),
        ] {
            assert_eq!(safe_back(bad), "/", "{bad:?}");
        }
    }

    /// The theme router behind the app's two layers, as an app has it.
    fn app() -> Router {
        router()
            .layer(middleware::from_fn(crate::http::reject_cross_site_writes))
            .layer(middleware::from_fn(crate::http::security_headers))
    }

    async fn post_theme(body: &str, headers: &[(&str, &str)]) -> Response {
        let mut request = Request::builder()
            .method("POST")
            .uri(THEME_PATH)
            .header("content-type", "application/x-www-form-urlencoded")
            .header("sec-fetch-site", "same-origin");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        app()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap()
    }

    fn set_cookies(response: &Response) -> Vec<String> {
        response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|v| v.to_str().unwrap().to_string())
            .collect()
    }

    #[tokio::test]
    async fn a_posted_choice_is_stored_and_the_page_comes_back() {
        let response = post_theme(
            "back=%2Fsettings%3Ftab%3D2&palette=ocean",
            &[("host", "127.0.0.1:8080")],
        )
        .await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(header_of(&response, "location"), "/settings?tab=2");
        assert_eq!(header_of(&response, "cache-control"), "no-store");
        // A local run: a host-only cookie, no Secure.
        assert_eq!(
            set_cookies(&response),
            ["aba_theme=palette=ocean; Path=/; Max-Age=31536000; SameSite=Lax"]
        );

        // The other part is kept from the cookie the browser sent.
        let response = post_theme(
            "back=/&scheme=dark",
            &[
                ("host", "127.0.0.1:8080"),
                ("cookie", "a=1; aba_theme=palette=ocean; b=2"),
            ],
        )
        .await;
        assert_eq!(
            set_cookies(&response),
            ["aba_theme=scheme=dark&palette=ocean; Path=/; Max-Age=31536000; SameSite=Lax"]
        );

        // A word the kit does not know changes nothing; a foreign way back goes home.
        let response = post_theme(
            "back=https%3A%2F%2Fevil.example%2F&palette=neon",
            &[("host", "127.0.0.1"), ("cookie", "aba_theme=scheme=light")],
        )
        .await;
        assert_eq!(header_of(&response, "location"), "/");
        assert_eq!(
            set_cookies(&response),
            ["aba_theme=scheme=light; Path=/; Max-Age=31536000; SameSite=Lax"]
        );
    }

    #[tokio::test]
    async fn under_the_shared_domain_the_cookie_is_for_every_app() {
        let response = post_theme(
            "back=/&scheme=light&palette=plum",
            &[("host", "app.abaserver.net")],
        )
        .await;
        assert_eq!(
            set_cookies(&response),
            [
                "aba_theme=; Path=/; Max-Age=0; SameSite=Lax; Secure",
                "aba_theme=scheme=light&palette=plum; Path=/; Max-Age=31536000; SameSite=Lax; Secure; Domain=abaserver.net",
            ]
        );
        // https behind a proxy on another host: Secure, host-only.
        let response = post_theme(
            "back=/&scheme=light",
            &[("host", "app.example"), ("x-forwarded-proto", "https")],
        )
        .await;
        assert_eq!(
            set_cookies(&response),
            ["aba_theme=scheme=light; Path=/; Max-Age=31536000; SameSite=Lax; Secure"]
        );
        assert!(came_over_https(
            &HeaderMap::from_iter([(
                header::FORWARDED,
                "for=1.2.3.4;proto=https".parse().unwrap()
            )]),
            "app.example"
        ));
        assert!(!came_over_https(&HeaderMap::new(), "127.0.0.1"));
    }

    #[tokio::test]
    async fn a_post_from_another_site_is_refused_and_stores_nothing() {
        let request = Request::builder()
            .method("POST")
            .uri(THEME_PATH)
            .header("content-type", "application/x-www-form-urlencoded")
            .header("host", "app.abaserver.net")
            .header("origin", "https://evil.example")
            .header("sec-fetch-site", "cross-site")
            .body(Body::from("back=/&scheme=dark"))
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(set_cookies(&response).is_empty());
    }

    #[tokio::test]
    async fn the_cookie_is_read_from_every_cookie_header() {
        let mut headers = HeaderMap::new();
        headers.append(header::COOKIE, "a=1".parse().unwrap());
        headers.append(
            header::COOKIE,
            "aba_theme=scheme=dark&palette=plum".parse().unwrap(),
        );
        let theme = ThemeCookie::from_headers(&headers);
        assert_eq!(theme.0, ThemeChoice::new(Scheme::Dark, Palette::Plum));
        assert_eq!(
            ThemeCookie::from_headers(&HeaderMap::new()).look(Palette::Ember),
            Look::palette(Palette::Ember)
        );
        // As an extractor.
        let (mut parts, ()) = Request::builder()
            .header("cookie", "aba_theme=palette=ocean")
            .body(())
            .unwrap()
            .into_parts();
        let theme = ThemeCookie::from_request_parts(&mut parts, &())
            .await
            .unwrap();
        assert_eq!(
            theme.look(Scheme::Dark),
            Look::new(Scheme::Dark, Palette::Ocean)
        );
    }

    /// A refusal built in `IntoResponse`, which has no request: its page is `page_current`.
    struct Refused;

    impl IntoResponse for Refused {
        fn into_response(self) -> Response {
            let content = html! { h1 { "Kein Zugriff" } };
            let page = SHELL.page_current(Language::German, "Kein Zugriff", "/", content);
            (StatusCode::FORBIDDEN, page).into_response()
        }
    }

    /// An app whose default is ember, its pages refusals; with or without the look layer.
    fn refusing_app(layer: bool) -> Router {
        let app = Router::new()
            .route("/geheim", get(|| async { Refused }))
            .fallback(|| async { Refused });
        if layer {
            app.layer(middleware::from_fn_with_state(
                Look::palette(Palette::Ember),
                with_look,
            ))
        } else {
            app
        }
    }

    async fn refusal(layer: bool, uri: &str, cookie: Option<&str>) -> String {
        let mut request = Request::builder().uri(uri);
        if let Some(cookie) = cookie {
            request = request.header("cookie", cookie);
        }
        let response = refusing_app(layer)
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        body_string(response).await
    }

    #[tokio::test]
    async fn a_page_built_in_into_response_carries_the_persons_look() {
        let cookie = Some("a=1; aba_theme=scheme=dark&palette=plum");
        for uri in ["/geheim", "/anderswo"] {
            let page = refusal(true, uri, cookie).await;
            assert!(
                page.starts_with(
                    r#"<!DOCTYPE html><html lang="de" data-palette="plum" data-theme="dark"><head>"#
                ),
                "{uri}: {page}"
            );
            // Written by the server: no boot script, the bar in the picked scheme.
            assert!(!page.contains("<script"), "{page}");
            assert!(page.contains(r#"<meta name="color-scheme" content="dark">"#));
            assert_no_inline_code(&page);
        }
        // No cookie: the app's default, the system's scheme.
        let page = refusal(true, "/geheim", None).await;
        assert!(
            page.starts_with(r#"<!DOCTYPE html><html lang="de" data-palette="ember"><head>"#),
            "{page}"
        );
        // A choice of one part only: the other from the app's default.
        let page = refusal(true, "/geheim", Some("aba_theme=scheme=light")).await;
        assert!(page.starts_with(
            r#"<!DOCTYPE html><html lang="de" data-palette="ember" data-theme="light"><head>"#
        ));
    }

    #[tokio::test]
    async fn without_the_layer_a_page_is_the_default_one_with_the_boot_script() {
        let page = refusal(false, "/geheim", Some("aba_theme=scheme=dark&palette=plum")).await;
        // page_in's page: no look written by the server; the boot script applies the cookie in
        // the browser.
        let plain = SHELL
            .page_in(
                Language::German,
                "Kein Zugriff",
                "/",
                html! { h1 { "Kein Zugriff" } },
            )
            .into_string();
        assert_eq!(page, plain);
        assert!(page.starts_with(r#"<!DOCTYPE html><html lang="de"><head>"#));
        assert!(page.contains(r#"<script src="/aba/aba-boot.js?v="#));
        assert_eq!(current_look(), None);
    }

    #[tokio::test]
    async fn the_look_belongs_to_its_own_request_and_is_put_back() {
        assert_eq!(current_look(), None);
        let ember = Look::palette(Palette::Ember);
        let plum = Look::new(Scheme::Dark, Palette::Plum);
        // The log's view travels with it: here each look has a route of its own.
        let scope = |look: Look| {
            let path = if look == ember { "/ember" } else { "/plum" };
            let log = PageLog {
                mark: Some(Mark::Pressed),
                route: Route::from_matched(path),
                asks: false,
            };
            (Some(look), Some(look == ember), Some(log))
        };
        let now = || (current_look(), current_own(), current_log());
        // Two requests on one thread, each giving the other a turn halfway: each sees its own.
        let seen = |look: Look| {
            let (look, own, log) = scope(look);
            LookScope::new(look, own, log, async move {
                let before = now();
                tokio::task::yield_now().await;
                (before, now())
            })
        };
        let (a, b) = tokio::join!(seen(ember), seen(plum));
        let of_ember = (Some(ember), Some(true), Some(Route::from_matched("/ember")));
        let of_plum = (Some(plum), Some(false), Some(Route::from_matched("/plum")));
        assert_eq!(a, (of_ember, of_ember));
        assert_eq!(b, (of_plum, of_plum));
        assert_eq!(now(), (None, None, None), "put back after the request");
        // A scope inside a scope, and the outer one again after it.
        let (look, own, log) = scope(ember);
        let nested = LookScope::new(look, own, log, async move {
            let (look, own, log) = scope(plum);
            let inner = LookScope::new(look, own, log, async move { now() }).await;
            (inner, now())
        })
        .await;
        assert_eq!(nested, (of_plum, of_ember));
        // A panic in the request leaves neither behind on the thread.
        let panicked = std::panic::catch_unwind(|| {
            let (look, own, log) = scope(plum);
            let mut scope =
                std::pin::pin!(LookScope::new(look, own, log, async { panic!("boom") }));
            let waker = std::task::Waker::noop();
            let _ = scope.as_mut().poll(&mut Context::from_waker(waker));
        });
        assert!(panicked.is_err());
        assert_eq!(now(), (None, None, None));
    }

    async fn get_theme_page(uri: &str, headers: &[(&str, &str)]) -> String {
        let mut request = Request::builder().uri(uri);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = app()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(header_of(&response, "cache-control"), "no-store");
        body_string(response).await
    }

    #[tokio::test]
    async fn the_theme_page_shows_the_picker_in_the_persons_theme() {
        let page = get_theme_page(
            "/aba/theme?back=/settings&lang=en",
            &[("cookie", "aba_theme=scheme=dark&palette=ember")],
        )
        .await;
        assert!(
            page.starts_with(
                r#"<!DOCTYPE html><html lang="en" data-palette="ember" data-theme="dark"><head>"#
            ),
            "{page}"
        );
        assert!(page.contains("<title>Theme</title>"));
        // An empty icon: no request for /favicon.ico, which is no route of a maud app.
        assert!(
            page.contains(r#"<link rel="icon" href="data:,"></head>"#),
            "{page}"
        );
        assert!(page.contains(r#"<a class="btn" href="/settings">Back</a>"#));
        // The picker comes back to the page itself (to pick the other part); otherwise it is
        // the contract's form.
        let here =
            r#"<input type="hidden" name="back" value="/aba/theme?back=/settings&amp;lang=en">"#;
        assert!(page.contains(here), "{page}");
        let form = &page[page.find("<form").unwrap()..page.find("</form>").unwrap() + 7];
        let form = form.replace(
            here,
            r#"<input type="hidden" name="back" value="/settings">"#,
        );
        aba_contract::assert_fixture("themes/theme-picker", &form);
        assert_no_inline_code(&page);
        assert!(!page.contains("<script"));

        // German from Accept-Language; the app's default palette while none is picked.
        let page = get_theme_page(
            "/aba/theme?default=plum&back=//evil.example",
            &[("accept-language", "fr-FR, de-DE;q=0.9, en;q=0.8")],
        )
        .await;
        assert!(page.starts_with(r#"<!DOCTYPE html><html lang="de" data-palette="plum"><head>"#));
        assert!(page.contains("<h1>Darstellung</h1>"));
        assert!(page.contains(r#"<a class="btn" href="/">Zurück</a>"#));
        assert!(page.contains(
            r#"value="plum" data-palette="plum" aria-pressed="true"><span class="swatch-colors" aria-hidden="true"></span><span>Pflaume</span>"#
        ));
        let classes = aba_contract::classes(&page);
        for class in &classes {
            assert!(aba_contract::styled(CSS, class), "{class}");
        }
    }

    /// The `<nav>` element of a page.
    fn nav_of(page: &str) -> &str {
        let start = page.find("<nav").expect("a nav");
        let end = page.find("</nav>").expect("the nav's end") + "</nav>".len();
        &page[start..end]
    }

    /// The navigation of a menu at `path`, in English.
    fn menu_nav(menu: &'static [NavItem<'static>], path: &str) -> String {
        let shell = Shell {
            app: "Planner",
            nav: &[],
            head: PreEscaped(""),
        }
        .menu(menu);
        let page = shell
            .page_in(Language::English, "T", path, html! { "x" })
            .into_string();
        nav_of(&page).to_string()
    }

    fn check_nav(fixture: &str, nav: &str) {
        aba_contract::assert_fixture(fixture, nav);
        aba_contract::assert_csp_clean(nav);
        aba_contract::assert_styled(nav, CSS, &[]);
    }

    #[test]
    fn the_navigation_takes_sections_a_more_tab_and_an_own_rule() {
        const SECTIONS: &[NavItem] = &[
            NavItem::new("/", "Today"),
            NavItem::new("/lists", "Lists").heading("Planning"),
            NavItem::new("/notes", "Notes"),
            NavItem::new("/settings", "Settings").separator(),
        ];
        check_nav("existing/shell-nav-sections", &menu_nav(SECTIONS, "/notes"));

        const MORE: &[NavItem] = &[
            NavItem::new("/", "Today"),
            NavItem::new("/bots", "Bots"),
            NavItem::new("/sectors", "Sectors")
                .heading("Explore")
                .in_more(),
            NavItem::new("/stocks", "Stocks").in_more(),
            NavItem::new("/how", "How it works").in_more(),
        ];
        check_nav("existing/shell-nav-more", &menu_nav(MORE, "/stocks/7"));
        // Another current entry: the More tab is not current, only the list holds a mark.
        let other = menu_nav(MORE, "/bots");
        assert!(other.contains(r#"<summary class="nav-link">"#), "{other}");
        assert_eq!(other.matches("aria-current").count(), 1, "{other}");
        // The tab's own text follows the language; no entry behind it, no tab.
        let german = Shell {
            app: "Planner",
            nav: &[],
            head: PreEscaped(""),
        }
        .menu(MORE)
        .page("T", "/", html! { "x" })
        .into_string();
        assert!(
            german.contains(r#"<span class="nav-label">Mehr</span>"#),
            "{german}"
        );
        let plain = menu_nav(SECTIONS, "/");
        assert!(
            !plain.contains("nav-more") && !plain.contains("nav-extra"),
            "{plain}"
        );

        fn view_a(path: &str) -> bool {
            path == "/stonks?view=a"
        }
        fn view_b(path: &str) -> bool {
            path == "/stonks?view=b"
        }
        const CURRENT: &[NavItem] = &[
            NavItem::new("/tasks", "Tasks").current_under(&["/archive"]),
            NavItem::new("/stonks?view=a", "View A").current_when(view_a),
            NavItem::new("/stonks?view=b", "View B").current_when(view_b),
        ];
        check_nav(
            "existing/shell-nav-current",
            &menu_nav(CURRENT, "/stonks?view=b"),
        );
        for path in ["/tasks", "/tasks/4", "/archive", "/archive/3"] {
            let nav = menu_nav(CURRENT, path);
            assert!(
                nav.contains(r#"<a class="nav-link" href="/tasks" aria-current="page">"#),
                "{path}: {nav}"
            );
            assert_eq!(nav.matches("aria-current").count(), 1, "{path}");
        }
        assert!(!menu_nav(CURRENT, "/archived").contains("aria-current"));
    }

    #[test]
    fn settings_five_places_and_icons_are_the_fixtures() {
        fn nav(shell: DenseShell, path: &str) -> String {
            let page = shell
                .page_in(Language::English, "T", path, html! { "x" })
                .into_string();
            nav_of(&page).to_string()
        }
        const SHELL: Shell = Shell {
            app: "Planner",
            nav: &[],
            head: PreEscaped(""),
        };
        const SETTINGS: &[NavItem] = &[
            NavItem::new("/", "Today"),
            NavItem::settings(Language::English),
            NavItem::new("/lists", "Lists").heading("Planning"),
            NavItem::new("/notes", "Notes"),
        ];
        check_nav(
            "existing/shell-nav-settings",
            &nav(SHELL.menu(SETTINGS), "/settings/theme"),
        );
        const FIVE: &[NavItem] = &[
            NavItem::new("/", "Today"),
            NavItem::new("/lists", "Lists"),
            NavItem::new("/archive", "Archive").in_more(),
            NavItem::new("/recipes", "Recipes"),
            NavItem::new("/shop", "Shop"),
            NavItem::new("/stock", "Stock"),
            NavItem::settings(Language::English),
        ];
        check_nav(
            "existing/shell-nav-five",
            &nav(SHELL.menu(FIVE).five_places(), "/stock"),
        );
        // Without the call the app's list stays as it wrote it, the settings entry behind More
        // because Archive is.
        let open = nav(SHELL.menu(FIVE), "/stock");
        assert_eq!(open.matches("class=\"nav-extra\"").count(), 2, "{open}");
        const ICONS: &[NavItem] = &[
            NavItem::new("/", "Today").icon(Icon::Calendar),
            NavItem::new("/tasks", "Tasks").icon(Icon::Check),
            NavItem::new("/notes", "Notes").icon(Icon::Book).in_more(),
            NavItem::settings(Language::English),
        ];
        check_nav(
            "existing/shell-nav-icons",
            &nav(SHELL.menu(ICONS).brand_icon(Icon::Pot), "/tasks"),
        );
    }

    #[test]
    fn a_shell_without_a_menu_draws_its_nav_as_before_and_a_menu_keeps_the_density() {
        let page = SHELL
            .page("Heute", "/aufgaben", html! { "x" })
            .into_string();
        let nav = nav_of(&page);
        assert!(nav.contains(
            r#"<li><a class="nav-link" href="/aufgaben" aria-current="page"><span class="nav-label">Aufgaben</span></a></li>"#
        ));
        assert!(!nav.contains("nav-more") && !nav.contains("nav-extra"));
        let dense = Shell {
            app: "Planner",
            nav: &[],
            head: PreEscaped(""),
        }
        .menu(&[NavItem::new("/", "Today")])
        .density(Density::Compact)
        .page("T", "/", html! { "x" })
        .into_string();
        assert!(dense.contains(r#"data-density="compact""#), "{dense}");
        assert!(
            dense.contains(r#"href="/""#) && dense.contains("Today"),
            "{dense}"
        );
    }

    // ---- the usage log on server pages (0.13.0) --------------------------------------------

    /// The pairs `["word","selectors"]` of a table of aba-log.js, one per selector.
    fn script_table(name: &str) -> Vec<(String, String)> {
        let start = LOG_JS
            .find(&format!("var {name} = [["))
            .unwrap_or_else(|| panic!("no table {name}"));
        let body = &LOG_JS[start..];
        let body = &body[body.find('[').unwrap() + 1..body.find("]];").unwrap() + 1];
        let mut found = Vec::new();
        for pair in body.split("],[") {
            let texts: Vec<&str> = pair.split('"').skip(1).step_by(2).collect();
            let [word, selectors] = texts[..] else {
                panic!("{name}: {pair}");
            };
            for selector in selectors.split(',') {
                found.push((selector.to_string(), word.to_string()));
            }
        }
        found
    }

    #[test]
    fn the_log_scripts_tables_are_the_rust_ones() {
        use aba_core::uilog::{BLOCKS, KINDS, LAYS, SIDE_FROM, VARIANTS, ZONES};
        fn pairs<T: Copy>(
            table: &[(&str, T)],
            word: fn(T) -> &'static str,
        ) -> Vec<(String, String)> {
            table
                .iter()
                .map(|(selector, w)| (selector.to_string(), word(*w).to_string()))
                .collect()
        }
        assert_eq!(script_table("ZONES"), pairs(ZONES, |w| w.word()));
        assert_eq!(script_table("BLOCKS"), pairs(BLOCKS, |w| w.word()));
        assert_eq!(script_table("KINDS"), pairs(KINDS, |w| w.word()));
        assert_eq!(script_table("VARIANTS"), pairs(VARIANTS, |w| w.word()));
        assert_eq!(script_table("LAYS"), pairs(LAYS, |w| w.word()));
        assert!(LOG_JS.contains(&format!("var SIDE_FROM = {SIDE_FROM};")));
    }

    #[test]
    fn the_log_script_does_not_grow_unnoticed_and_runs_no_text_as_code() {
        let code: usize = LOG_JS
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with("//"))
            .map(|line| line.len() + 1)
            .sum();
        assert!(
            code <= 36_500,
            "{code} bytes without comments and indentation"
        );
        // A strict policy allows no WebAssembly; the script needs none.
        assert!(!LOG_JS.contains("WebAssembly"));
    }

    #[test]
    fn the_log_scripts_words_keys_and_limits_are_the_rust_ones() {
        use aba_core::uilog as log;
        for wanted in [
            format!("LOG = \"{}\"", log::LOG_PATH),
            format!("WAITING = \"{}\"", log::WAITING_PREFIX),
            format!("DAY = \"{}\"", log::DAY_KEY),
            format!("PRESS = \"{}\"", log::PRESS_KEY),
            format!("{}=(itself|on|off)", log::MARK_COOKIE),
            format!("i < {} && i < {}", "e.a.length", log::SEND_LINES),
            format!("bytes > {}", log::SEND_BYTES),
            format!("total <= {}", log::WAITING_BYTES),
            format!("count >= {}e4", log::DAY_LINES / 10_000),
            format!("s.n >= {}", log::SESSION_LINES),
        ] {
            assert!(LOG_JS.contains(&wanted), "{wanted}");
        }
        assert_eq!(format!("{}/state", log::LOG_PATH), log::STATE_PATH);
        // The same three words of the mark, and no other.
        let marks: Vec<&str> = log::Mark::ALL.iter().map(|m| m.word()).collect();
        assert_eq!(marks, ["itself", "on", "off"]);
    }

    const LOG_LOOK: Look = Look::palette(Palette::Ocean);

    /// A page with no generated ids, so that two renders can be compared byte for byte.
    fn log_page() -> Markup {
        SHELL.page_current(
            Language::English,
            "Tasks",
            "/aufgaben",
            html! { h1 { "Tasks" } },
        )
    }

    struct LogRefused;

    impl IntoResponse for LogRefused {
        fn into_response(self) -> Response {
            (StatusCode::FORBIDDEN, log_page()).into_response()
        }
    }

    /// An app with a page, a page under `{id}`, a refusal, a nested router, a fallback and a
    /// JSON answer; `with` puts the two layers on, the second one outside or inside the first.
    fn log_app(asks: Option<bool>) -> Router {
        let nested: Router = Router::new().route("/step/{n}", get(|| async { log_page() }));
        let app: Router = Router::new()
            .route("/aufgaben", get(|| async { log_page() }))
            .route("/aufgaben/{id}", get(|| async { log_page() }))
            .route("/refused", get(|| async { LogRefused }))
            .route("/seen", get(|| async { format!("{:?}", current_log()) }))
            .nest("/week/{day}", nested)
            .fallback(|| async { (StatusCode::NOT_FOUND, log_page()) });
        match asks {
            None => app.layer(middleware::from_fn_with_state(LOG_LOOK, with_look)),
            // `log_asks` outside `with_look`.
            Some(true) => app
                .layer(middleware::from_fn_with_state(LOG_LOOK, with_look))
                .layer(middleware::from_fn(log_asks)),
            // Inside it.
            Some(false) => app
                .layer(middleware::from_fn(log_asks))
                .layer(middleware::from_fn_with_state(LOG_LOOK, with_look)),
        }
    }

    async fn log_get(app: Router, uri: &str, cookie: Option<&str>) -> (Vec<String>, String) {
        let mut request = Request::builder()
            .uri(uri)
            .header("host", "box.example.net");
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let response = app
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let cookies = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap().to_owned())
            .collect();
        (cookies, body_string(response).await)
    }

    /// The attribute and the tag of a page on `route`.
    fn log_parts(route: &str, asks: bool) -> (String, String) {
        let asks = if asks { " data-asks" } else { "" };
        (
            format!(" data-route=\"{route}\""),
            format!(
                "<script src=\"/aba/aba-log.js\" defer data-kit=\"{}\"{asks}></script>",
                env!("CARGO_PKG_VERSION")
            ),
        )
    }

    /// `page` has exactly the attribute and the tag more than `plain`.
    #[track_caller]
    fn with_log(plain: &str, page: &str, route: &str, asks: bool) {
        let (attribute, tag) = log_parts(route, asks);
        assert_eq!(page.matches(&attribute).count(), 1, "{page}");
        assert_eq!(page.matches(&tag).count(), 1, "{page}");
        assert_eq!(page.replace(&attribute, "").replace(&tag, ""), plain);
    }

    #[tokio::test]
    async fn only_a_device_that_records_gets_the_script_and_the_route_and_nothing_else_changes() {
        let pages = [
            ("/aufgaben", "/aufgaben"),
            ("/aufgaben/42", "/aufgaben/:"),
            ("/refused", "/refused"),
            ("/week/12/step/3", "/week/:/step/:"),
            ("/nowhere/at/all", "/:"),
        ];
        for (uri, route) in pages {
            let (_, plain) = log_get(log_app(None), uri, None).await;
            assert!(
                !plain.contains("aba-log") && !plain.contains("data-route"),
                "{plain}"
            );
            // No mark, "off" and a value that is none: the page as it was, and no cookie.
            for cookie in ["aba_uilog=off", "aba_uilog=yes", "aba_uilog_id=1", "a=b"] {
                let (cookies, page) = log_get(log_app(None), uri, Some(cookie)).await;
                assert_eq!(page, plain, "{uri} {cookie}");
                assert!(cookies.is_empty(), "{cookies:?}");
            }
            for cookie in ["aba_uilog=on", "aba_uilog=itself", "a=b; aba_uilog=on"] {
                let (cookies, page) = log_get(log_app(None), uri, Some(cookie)).await;
                with_log(&plain, &page, route, false);
                assert!(cookies.is_empty(), "{cookies:?}");
            }
        }
        // Without the layers no page changes, whatever the cookie.
        let app = Router::new().route("/aufgaben", get(|| async { log_page() }));
        let (_, page) = log_get(app, "/aufgaben", Some("aba_uilog=on")).await;
        assert!(
            !page.contains("aba-log") && !page.contains("data-route"),
            "{page}"
        );
    }

    #[tokio::test]
    async fn an_app_that_asks_writes_the_script_without_a_mark_and_renews_an_off() {
        let off = vec!["aba_uilog=off; Path=/; Max-Age=31536000; SameSite=Lax".to_string()];
        for outside in [true, false] {
            for (uri, route) in [
                ("/aufgaben/42", "/aufgaben/:"),
                ("/refused", "/refused"),
                ("/nowhere", "/:"),
                ("/week/12/step/3", "/week/:/step/:"),
            ] {
                let (_, plain) = log_get(log_app(None), uri, None).await;
                for cookie in [None, Some("aba_uilog=on"), Some("aba_uilog=itself")] {
                    let (cookies, page) = log_get(log_app(Some(outside)), uri, cookie).await;
                    with_log(&plain, &page, route, true);
                    assert!(cookies.is_empty(), "{cookies:?}");
                }
                let (cookies, page) =
                    log_get(log_app(Some(outside)), uri, Some("aba_uilog=off")).await;
                assert_eq!(page, plain, "{outside} {uri}");
                assert_eq!(cookies, off, "{outside} {uri}");
            }
            // An answer that is no page gets no cookie.
            let (cookies, _) =
                log_get(log_app(Some(outside)), "/seen", Some("aba_uilog=off")).await;
            assert!(cookies.is_empty(), "{cookies:?}");
        }
        // Alone, without `with_look`: the page's own look, with the script and the route.
        let app = Router::new()
            .route("/r/{id}", get(|| async { log_page() }))
            .layer(middleware::from_fn(log_asks));
        let (_, page) = log_get(app, "/r/9", None).await;
        let (attribute, tag) = log_parts("/r/:", true);
        assert!(page.contains(&attribute) && page.contains(&tag), "{page}");
    }

    #[tokio::test]
    async fn current_log_is_the_route_while_the_device_records() {
        for (cookie, seen) in [
            (None, "None"),
            (Some("aba_uilog=off"), "None"),
            (Some("aba_uilog=on"), "Some(Route(/seen))"),
            (Some("aba_uilog=itself"), "Some(Route(/seen))"),
        ] {
            for app in [log_app(None), log_app(Some(true)), log_app(Some(false))] {
                assert_eq!(log_get(app, "/seen", cookie).await.1, seen, "{cookie:?}");
            }
        }
        assert_eq!(current_log(), None);
    }

    #[tokio::test]
    async fn the_log_section_stands_without_the_page_only_while_the_device_records() {
        use crate::ui::ui_log_section;
        let app = || {
            Router::new()
                .route(
                    "/s",
                    get(|| async { ui_log_section(Language::English, false) }),
                )
                .route(
                    "/p",
                    get(|| async { ui_log_section(Language::English, true) }),
                )
                .layer(middleware::from_fn_with_state(LOG_LOOK, with_look))
        };
        for cookie in [None, Some("aba_uilog=off"), Some("aba_uilog=yes")] {
            assert_eq!(log_get(app(), "/s", cookie).await.1, "", "{cookie:?}");
            assert!(log_get(app(), "/p", cookie).await.1.contains("/aba/log"));
        }
        // The part it shares with aba-ui's section where the switch is at another address.
        let fixture = aba_contract::fixture("flows/usage-log-elsewhere");
        let sentence = "another app on this device.</p>";
        let until = fixture.find(sentence).expect("the sentence") + sentence.len();
        let pattern = format!("{}</section>", &fixture[..until]);
        for cookie in ["aba_uilog=on", "aba_uilog=itself"] {
            let (_, part) = log_get(app(), "/s", Some(cookie)).await;
            aba_contract::assert_matches(&pattern, &part);
        }
    }
}
