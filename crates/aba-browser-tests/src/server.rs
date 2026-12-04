//! The test server (owner: foundation): the gallery's `dist` folder, aba-kit's `/aba/` routes and
//! the maud twins' pages, behind aba-kit's production layers (the CSP and the other security
//! headers on every answer, the cross-site write guard), on 127.0.0.1 with a free port.
//!
//! | Path | What |
//! |---|---|
//! | `/aba/...` | `aba_kit::theme::router()`: the stylesheet, the boot script, and what W5 adds (`/aba/theme`) |
//! | `/maud...` | `maud_pages::router()` (W4): the maud twins' gallery |
//! | `/look/refused` | a refusal built in `IntoResponse` with `Shell::page_current`: the person's look from the `theme::with_look` layer (0.5.0, fields) |
//! | `/__harness/csp-violation` | a page that breaks the CSP on purpose: the harness's own check |
//!
//! Every answer passes `aba_kit::theme::with_look` (the kit's default look under the person's
//! `aba_theme` cookie), as an app with maud pages has it.
//! | `/favicon.ico` | 204 (no icon, and no 404 in the console) |
//! | a file of `dist` | the file |
//! | any other path without a dot | `dist/index.html` (the gallery's client routes) |
//! | any other path with a dot | 404 |

use std::net::SocketAddr;
use std::path::PathBuf;

use aba_kit::Lang;
use aba_kit::theme::{Look, NavLink, Shell};
use aba_kit::ui::{MessageKind, MessagePage};
use axum::{
    Router,
    extract::{Request, State},
    http::{StatusCode, header},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::get,
};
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

/// The router of the test server for the gallery built into `dist`.
pub fn router(dist: PathBuf) -> Router {
    Router::new()
        .merge(aba_kit::theme::router())
        .merge(maud_pages::router())
        .route(
            "/__harness/csp-violation",
            get(|| async { Html(CSP_VIOLATION_PAGE) }),
        )
        .route("/favicon.ico", get(|| async { StatusCode::NO_CONTENT }))
        .route("/look/refused", get(|| async { Refused }))
        .fallback(static_file)
        .with_state(dist)
        .layer(middleware::from_fn_with_state(
            Look::default(),
            aba_kit::theme::with_look,
        ))
        .layer(middleware::from_fn(aba_kit::http::reject_cross_site_writes))
        .layer(middleware::from_fn(aba_kit::http::security_headers))
}

/// A file of `dist`, or its `index.html` for a client route.
async fn static_file(State(dist): State<PathBuf>, request: Request) -> Response {
    let path = request.uri().path().to_string();
    let relative = path.trim_start_matches('/');
    if relative
        .split('/')
        .any(|part| part == ".." || part.starts_with('.'))
    {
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
    let mut response = match ServeFile::new(&file).try_call(request).await {
        Ok(response) => response.into_response(),
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
        }
    };
    // The gallery changes with every build: never cached.
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    response
}

/// Serves `dist` on 127.0.0.1 (`port` 0: a free one) until the runtime stops; the address.
pub async fn start(dist: PathBuf, port: u16) -> std::io::Result<SocketAddr> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let addr = listener.local_addr()?;
    let app = router(dist);
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Ok(addr)
}
