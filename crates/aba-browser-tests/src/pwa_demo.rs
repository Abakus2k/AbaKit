//! The installable-app demo of the test server: a page of a small app that carries aba-kit's
//! `pwa` head and merges its router, so tests/pwa_worker.rs drives the real worker in Chrome.
//!
//! | Path | What |
//! |---|---|
//! | `/pwa-demo` | the app's page: a heading `#live` and a form that posts to `/pwa-demo/save` |
//! | `/pwa-demo/save` | the form's answer (POST): a page with `#saved` |
//! | `/pwa-demo/down`, `/pwa-demo/up` | stop and start the app: while it is down every other path of the demo answers 502, as a sign-on proxy does when its app is not running |
//! | `/manifest.webmanifest`, `/sw.js`, `/aba/pwa.js`, `/aba/offline.html` | `Pwa::router` |

use aba_kit::{
    Language,
    pwa::{Manifest, Pwa},
    theme::{NavLink, Shell},
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use axum::{
    Router,
    extract::{Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use maud::{PreEscaped, html};

/// The app's icon.
const ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="#2f6b3a"/></svg>"##;

/// The demo app: a tailnet app in English with the default shell (no client-side shell).
fn pwa() -> Pwa<'static> {
    let manifest = Manifest::new("Planner", "Planner")
        .expect("a valid name")
        .language(Language::English);
    Pwa::new(manifest)
        .version("browser-test")
        .tailnet(true)
        .shell_files(&["/icon.svg"])
}

fn page(content: maud::Markup) -> Html<String> {
    let head = pwa().head().into_string();
    let shell = Shell {
        app: "Planner",
        nav: &[NavLink {
            href: "/pwa-demo",
            label: "Today",
        }],
        head: PreEscaped(&head),
    };
    Html(
        shell
            .page_in(Language::English, "Today", "/pwa-demo", content)
            .into_string(),
    )
}

/// The demo's routes, to merge into the test server's router.
pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let down = Arc::new(AtomicBool::new(false));
    Router::new()
        .route(
            "/pwa-demo",
            get(|| async {
                page(html! {
                    h1 id="live" { "Live page" }
                    form method="post" action="/pwa-demo/save" {
                        button class="btn primary" id="send" type="submit" { "Save" }
                    }
                })
            }),
        )
        .route(
            "/icon.svg",
            get(|| async { ([(axum::http::header::CONTENT_TYPE, "image/svg+xml")], ICON) }),
        )
        .route(
            "/pwa-demo/save",
            axum::routing::post(|| async { page(html! { h1 id="saved" { "Saved" } }) }),
        )
        .merge(pwa().router())
        // The layer covers the routes above; the two switches below stay reachable.
        .layer(middleware::from_fn_with_state(
            Arc::clone(&down),
            refuse_while_down,
        ))
        .route("/pwa-demo/down", switch(&down, true))
        .route("/pwa-demo/up", switch(&down, false))
}

/// A route that sets the "app is down" flag.
fn switch<S>(down: &Arc<AtomicBool>, value: bool) -> axum::routing::MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    let down = Arc::clone(down);
    get(move || {
        let down = Arc::clone(&down);
        async move {
            down.store(value, Ordering::SeqCst);
            "ok"
        }
    })
}

/// 502 while the app is down: the proxy answers, the app does not.
async fn refuse_while_down(
    State(down): State<Arc<AtomicBool>>,
    request: Request,
    next: Next,
) -> Response {
    if down.load(Ordering::SeqCst) {
        StatusCode::BAD_GATEWAY.into_response()
    } else {
        next.run(request).await
    }
}
