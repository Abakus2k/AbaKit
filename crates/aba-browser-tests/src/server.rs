//! The test server: the gallery's `dist` folder, aba-kit's `/aba/` routes and
//! the maud twins' pages, behind aba-kit's production layers (the CSP and the other security
//! headers on every answer, the cross-site write guard), on 127.0.0.1 with a free port.
//!
//! | Path | What |
//! |---|---|
//! | `/aba/...` | `aba_kit::theme::router()`: the stylesheet, the boot script, and the theme page (`/aba/theme`) |
//! | `/maud...` | `maud_pages::router()`: the maud twins' gallery |
//! | `/look/refused` | a refusal built in `IntoResponse` with `Shell::page_current`: the person's look from the `theme::with_look` layer (0.5.0) |
//! | `/__harness/csp-violation` | a page that breaks the CSP on purpose: the harness's own check |
//! | `/__harness/covered` | the click check's page: a free link, a covered one, one in a frame scrolled away from it, one under a fixed bar (0.5.1) |
//! | `/__harness/sw`, `/__harness/sw.js` | a page that registers a service worker, which answers `/__harness/sw-page` itself (0.5.1) |
//! | `/tiles/{z}/{x}/{y}`, `/tiles/holes/{z}/{x}/{y}` | drawn map tiles that name themselves; every second one of the latter is missing (0.10.0) |
//! | `/tiles/flaky/{fails}/{z}/{x}/{y}` | drawn map tiles that answer their first `fails` requests with nothing (0.11.0) |
//! | `/pwa-demo`, `/sw.js`, `/manifest.webmanifest`, `/aba/pwa.js`, `/aba/offline.html` | an app on `aba_kit::pwa` (src/pwa_demo.rs, tests/pwa_worker.rs) |
//! | `/__harness/boot-under-test.js` | the boot script as a function of its `document`, `location` and `window`, for tests/theme_own.rs (the CSP allows no `eval`) |
//! | `/__harness/slow` | a page sent in two parts 800 ms apart (0.5.1) |
//! | `/__harness/hyphens` | prose whose hyphenated words break after their hyphens (0.5.1) |
//! | `/aba/log...`, `/__harness/uilog/...` | the receiver of the usage log for the app `demo` and its switches for tests (src/uilog_demo.rs, 0.13.0) |
//!
//! Every answer passes `aba_kit::theme::with_look` (the kit's default look under the person's
//! `aba_theme` cookie), as an app with maud pages has it.
//! | `/favicon.ico` | 204 (no icon, and no 404 in the console) |
//! | a file of `dist` | the file |
//! | any other path without a dot | `dist/index.html` (the gallery's client routes) |
//! | any other path with a dot | 404 |
//!
//! With [`Precedence::Dist`] ([`start_with`], `Session::app`, 0.11.0) a file of `dist` is served
//! before any of these routes: an app's own `/sw.js`, `/manifest.webmanifest` and `/aba/pwa.js`
//! are then the ones it built, and the routes answer only the paths its `dist` does not have.

use std::net::SocketAddr;
use std::path::{Path as FilePath, PathBuf};

use aba_kit::Lang;
use aba_kit::theme::{Look, NavLink, Shell};
use aba_kit::ui::{MessageKind, MessagePage};
use axum::{
    Router,
    extract::{Path, Request, State},
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use futures_util::StreamExt;
use maud::{PreEscaped, Render};
use tower_http::services::ServeFile;

use crate::maud_pages;

/// The shell of the refusal page.
const LOOK_SHELL: Shell = Shell {
    app: "AbaKit maud gallery",
    nav: &[NavLink {
        href: "/maud",
        label: "Pages",
    }],
    head: PreEscaped(""),
};

/// A refusal as an app answers one from `IntoResponse`: no request at hand, and still in the
/// person's look (`Shell::page_current` reads the look the `with_look` layer found).
struct Refused;

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        let message = MessagePage::new(Lang::English, MessageKind::NoAccess)
            .home("/maud", "To the gallery")
            .render();
        let page = LOOK_SHELL.page_current(Lang::English, "No access", "/look/refused", message);
        (StatusCode::FORBIDDEN, page).into_response()
    }
}

/// A page with an inline style and an inline script: under the CSP both are refused, and the
/// harness must see that (tests/smoke.rs).
const CSP_VIOLATION_PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>CSP check</title></head>
<body><p style="color: red">An inline style.</p><script>document.title = "inline";</script></body>
</html>"#;

/// The harness's own pages' stylesheet (the CSP refuses an inline one).
const HARNESS_CSS: &str = "\
body { margin: 0; font: 16px sans-serif; }
p { margin: 0; padding: 12px; }
.harness-box { position: relative; margin: 12px; }
.harness-cover { position: absolute; inset: 0; z-index: 1; background: #ddd; }
.harness-low { position: absolute; top: calc(100vh - 44px); }
.harness-narrow { width: 6em; }
.harness-tall { height: 250vh; }
.harness-bar { position: fixed; inset: auto 0 0 0; height: 72px; background: #eee; }
.harness-bar a { display: block; height: 100%; }
.harness-frame { width: 150px; margin: 12px; overflow-x: auto; }
.harness-wide { width: 600px; padding-left: 300px; white-space: nowrap; }
";

/// A page for the click check: a link that is free, one covered by another element, one in a
/// narrow scrolling frame that is scrolled away from it (its middle is in the window, but on the
/// page beside the frame), and one just above the bottom edge under a fixed bar (a phone's tab
/// bar), with room below to scroll.
const COVERED_PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Click check</title>
<link rel="stylesheet" href="/__harness/harness.css"></head>
<body>
<p><a id="free" href="#free-hit">Free</a></p>
<div class="harness-box"><p><a id="covered" href="#covered-hit">Covered</a></p><div class="harness-cover" id="cover"></div></div>
<div class="harness-frame" id="frame"><p class="harness-wide"><a id="clipped" href="#clipped-hit">Clipped</a></p></div>
<p class="harness-low"><a id="low" href="#low-hit">Low</a></p>
<div class="harness-tall"></div>
<nav class="harness-bar" id="bar"><a href="#bar-hit">Bar</a></nav>
</body></html>"##;

/// A page of ordinary prose for the layout check: hyphenated words in a column narrower than each
/// of them, so every one breaks right after a hyphen (allowed), and none inside a part.
const HYPHENS_PAGE: &str = r#"<!doctype html>
<html lang="de"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<link rel="icon" href="data:,"><title>Hyphens</title>
<link rel="stylesheet" href="/aba/aba-theme.css"><link rel="stylesheet" href="/__harness/harness.css"></head>
<body><main class="main" id="main"><div class="page">
<p class="harness-narrow">Wochen-Ende-Plan Vor-Ort-Termin Line-up</p>
</div></main></body></html>"#;

/// A page that registers the service worker below (its script is a file: the CSP refuses an
/// inline one) and says how far it got in `data-sw` on `<html>`.
const SW_PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><link rel="icon" href="data:,"><title>Service worker check</title></head>
<body><p id="by">the network</p><script src="/__harness/sw-register.js"></script></body>
</html>"#;

const SW_REGISTER_JS: &str = "\
const root = document.documentElement;
root.dataset.sw = 'asked';
navigator.serviceWorker.register('/__harness/sw.js', { scope: '/__harness/' })
  .then(() => { root.dataset.sw = 'registered'; return navigator.serviceWorker.ready; })
  .then(() => { root.dataset.sw = 'ready'; })
  .catch((e) => { root.dataset.sw = 'failed: ' + e; });
";

/// The service worker: it answers `/__harness/sw-page` itself (without the network) and leaves
/// every other request alone.
const SW_JS: &str = "\
self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (event) => event.waitUntil(self.clients.claim()));
self.addEventListener('fetch', (event) => {
  if (new URL(event.request.url).pathname === '/__harness/sw-page') {
    event.respondWith(new Response(
      '<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><link rel=\"icon\" href=\"data:,\"><title>Worker</title></head>' +
      '<body><p id=\"by\">the worker</p></body></html>',
      { headers: { 'Content-Type': 'text/html; charset=utf-8' } }));
  }
});
";

/// The first part of the slow page: an element a test waits for, padded past the size a browser
/// may hold back before it parses.
fn slow_first_part() -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Slow page</title></head>\n\
         <body><p id=\"first\">The first part.</p>\n<!-- {} -->\n",
        "padding ".repeat(256)
    )
}

/// A page sent in two parts 800 ms apart (the second holds `#later`): what a server's answer
/// looks like to a test while it is still being parsed.
async fn slow_page() -> Response {
    let parts = futures_util::stream::iter([
        (0_u64, slow_first_part()),
        (
            800,
            "<p id=\"later\">The later part.</p>\n</body></html>\n".to_string(),
        ),
    ])
    .then(|(wait, text)| async move {
        tokio::time::sleep(std::time::Duration::from_millis(wait)).await;
        Ok::<_, std::io::Error>(axum::body::Bytes::from(text))
    });
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        axum::body::Body::from_stream(parts),
    )
        .into_response()
}

/// A file of the harness with its type.
fn harness_file(content_type: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response()
}

/// The boot script inside a function, so that a test runs it for any address and cookie jar.
async fn boot_under_test() -> Response {
    let body = format!(
        "window.abaBootUnderTest = function (document, location, window) {{\n{}\n}};\n",
        aba_kit::theme::BOOT_JS
    );
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        body,
    )
        .into_response()
}

/// A map tile that says which one it is, on two tones like a chess board.
fn tile(z: u8, x: u32, y: u32) -> Response {
    let ground = if (x + y).is_multiple_of(2) {
        "#cfe3c8"
    } else {
        "#e9e4d0"
    };
    let body = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" viewBox=\"0 0 256 256\">\
         <rect width=\"256\" height=\"256\" fill=\"{ground}\"/>\
         <path d=\"M0 90 C80 40 170 150 256 90 M120 0 V256\" fill=\"none\" stroke=\"#fff\" stroke-width=\"9\"/>\
         <text x=\"14\" y=\"236\" font-size=\"20\" fill=\"#556\">{z}/{x}/{y}</text></svg>"
    );
    ([(header::CONTENT_TYPE, "image/svg+xml")], body).into_response()
}

// ---- tiles that fail a few times (0.11.0) ------------------------------------------------------

/// When each tile of `/tiles/flaky/...` was asked for, by its path.
static FLAKY: std::sync::Mutex<std::collections::BTreeMap<String, Vec<std::time::Instant>>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

/// A tile that answers its first `fails` requests with nothing.
async fn flaky_tile(Path((fails, z, x, y)): Path<(usize, u8, u32, u32)>) -> Response {
    let asked = {
        let mut asks = FLAKY.lock().expect("the asks");
        let times = asks.entry(format!("{fails}/{z}/{x}/{y}")).or_default();
        times.push(std::time::Instant::now());
        times.len()
    };
    if asked <= fails {
        StatusCode::NO_CONTENT.into_response()
    } else {
        tile(z, x, y)
    }
}

/// When each tile of `/tiles/flaky/{fails}/...` was asked for, one list per tile.
pub fn flaky_asks(fails: usize) -> Vec<Vec<std::time::Instant>> {
    let start = format!("{fails}/");
    (FLAKY.lock().expect("the asks").iter())
        .filter(|(path, _)| path.starts_with(&start))
        .map(|(_, times)| times.clone())
        .collect()
}

/// Which answers when a path is both a file of `dist` and a route of the test server.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Precedence {
    /// The route. The default, and what the kit's own tests need: their service worker and
    /// manifest are the server's (`/pwa-demo`).
    #[default]
    Routes,
    /// The file of `dist`: an app's own build is served as it is, and the routes answer only
    /// what it does not have.
    Dist,
}

/// The router of the test server for the gallery built into `dist`.
pub fn router(dist: PathBuf) -> Router {
    router_with(dist, Precedence::Routes)
}

/// [`router`] with the say on which wins, a route or a file of `dist`.
pub fn router_with(dist: PathBuf, precedence: Precedence) -> Router {
    let routes = Router::new()
        .merge(aba_kit::theme::router())
        .merge(maud_pages::router())
        .merge(crate::pwa_demo::router())
        .merge(crate::uilog_demo::router())
        .route(
            "/__harness/csp-violation",
            get(|| async { Html(CSP_VIOLATION_PAGE) }),
        )
        .route(
            "/__harness/harness.css",
            get(|| async { harness_file("text/css; charset=utf-8", HARNESS_CSS) }),
        )
        .route("/__harness/covered", get(|| async { Html(COVERED_PAGE) }))
        .route("/__harness/sw", get(|| async { Html(SW_PAGE) }))
        .route("/__harness/sw-page", get(|| async { Html(SW_PAGE) }))
        .route(
            "/__harness/sw-register.js",
            get(|| async { harness_file("text/javascript; charset=utf-8", SW_REGISTER_JS) }),
        )
        .route(
            "/__harness/sw.js",
            get(|| async { harness_file("text/javascript; charset=utf-8", SW_JS) }),
        )
        .route(
            "/tiles/{z}/{x}/{y}",
            get(|Path((z, x, y)): Path<(u8, u32, u32)>| async move { tile(z, x, y) }),
        )
        .route(
            "/tiles/holes/{z}/{x}/{y}",
            get(|Path((z, x, y)): Path<(u8, u32, u32)>| async move {
                if (x + y).is_multiple_of(2) {
                    tile(z, x, y)
                } else {
                    StatusCode::NO_CONTENT.into_response()
                }
            }),
        )
        .route("/tiles/flaky/{fails}/{z}/{x}/{y}", get(flaky_tile))
        .route("/__harness/boot-under-test.js", get(boot_under_test))
        .route("/__harness/slow", get(slow_page))
        .route("/__harness/hyphens", get(|| async { Html(HYPHENS_PAGE) }))
        .route("/favicon.ico", get(|| async { StatusCode::NO_CONTENT }))
        .route("/look/refused", get(|| async { Refused }))
        .fallback(static_file)
        .with_state(dist.clone());
    // The innermost layer: the app's files get the security headers as every answer does.
    let routes = match precedence {
        Precedence::Routes => routes,
        Precedence::Dist => routes.layer(middleware::from_fn_with_state(dist, dist_first)),
    };
    routes
        .layer(middleware::from_fn_with_state(
            Look::default(),
            aba_kit::theme::with_look,
        ))
        .layer(middleware::from_fn(aba_kit::http::reject_cross_site_writes))
        .layer(middleware::from_fn(aba_kit::http::security_headers))
}

/// Whether no part of `path` leaves `dist` or names a hidden file.
fn stays_inside(path: &str) -> bool {
    !path
        .split('/')
        .any(|part| part == ".." || part.starts_with('.') || part.contains(['\\', ':']))
}

/// The file of `dist` that `path` names, when there is one.
fn file_of(dist: &FilePath, path: &str) -> Option<PathBuf> {
    let relative = path.trim_start_matches('/');
    let file = dist.join(relative);
    (stays_inside(relative) && file.is_file()).then_some(file)
}

/// A file of `dist` as the answer.
async fn serve_file(file: PathBuf, request: Request) -> Response {
    // A test that needs a page the browser may keep in its page cache says so in the address.
    let kept = request
        .uri()
        .query()
        .is_some_and(|query| query.split('&').any(|part| part.starts_with("page-cache")));
    let mut response = match ServeFile::new(&file).try_call(request).await {
        Ok(response) => response.into_response(),
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
        }
    };
    // The gallery changes with every build: never cached.
    let cache = if kept { "no-cache" } else { "no-store" };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, cache.parse().unwrap());
    response
}

/// [`Precedence::Dist`]: a file of `dist` answers before any route.
async fn dist_first(State(dist): State<PathBuf>, request: Request, next: Next) -> Response {
    let reads = matches!(*request.method(), Method::GET | Method::HEAD);
    match file_of(&dist, request.uri().path()) {
        Some(file) if reads => serve_file(file, request).await,
        _ => next.run(request).await,
    }
}

/// A file of `dist`, or its `index.html` for a client route.
async fn static_file(State(dist): State<PathBuf>, request: Request) -> Response {
    let path = request.uri().path().to_string();
    let relative = path.trim_start_matches('/');
    if !stays_inside(relative) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let last = relative.rsplit('/').next().unwrap_or("");
    let file = if relative.is_empty() || !last.contains('.') {
        dist.join("index.html")
    } else {
        dist.join(relative)
    };
    if !file.is_file() {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    serve_file(file, request).await
}

/// Serves `dist` on 127.0.0.1 (`port` 0: a free one) until the runtime stops; the address.
pub async fn start(dist: PathBuf, port: u16) -> std::io::Result<SocketAddr> {
    start_with(dist, port, Precedence::Routes).await
}

/// [`start`] with the say on which wins, a route or a file of `dist`.
pub async fn start_with(
    dist: PathBuf,
    port: u16,
    precedence: Precedence,
) -> std::io::Result<SocketAddr> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let addr = listener.local_addr()?;
    let app = router_with(dist, precedence);
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Ok(addr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_names_only_a_file_inside_the_dist() {
        let folder = tempfile::tempdir().expect("a folder");
        let dist = folder.path().join("dist");
        std::fs::create_dir_all(dist.join("aba")).expect("a folder");
        std::fs::write(dist.join("aba").join("pwa.js"), "x").expect("a file");
        std::fs::write(dist.join(".secret"), "x").expect("a file");
        std::fs::write(folder.path().join("outside.js"), "x").expect("a file");
        assert!(file_of(&dist, "/aba/pwa.js").is_some());
        for path in ["/", "/aba", "/sw.js", "/.secret", "/../outside.js"] {
            assert_eq!(file_of(&dist, path), None, "{path}");
        }
        assert_eq!(file_of(&dist, "/..\\outside.js"), None);
    }
}
