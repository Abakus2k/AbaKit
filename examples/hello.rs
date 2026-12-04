//! Every piece of aba-kit in one small app: a themed page that shows who you are and counts
//! your greetings in SQLite.
//!
//! ```text
//! cargo run --example hello
//! ```
//!
//! It listens on 127.0.0.1:8080 (`PORT` changes the port) and serves `/`, `POST /gruss`,
//! `/healthz`, `/api/version` and `/aba/aba-theme.css`. `hello --healthcheck` probes a running
//! instance and exits 0 or 1, as an image's HEALTHCHECK would run it.
//!
//! `hello backup --to <file>` writes a checked copy of the database, `hello restore --from <file>`
//! puts one back (`--replace-damaged` over a damaged database, its files kept as found); both
//! exit 0 only when done (see "Data: one way" in the README).
//!
//! The page knows you when the request carries `X-Aba-User` and comes from a trusted peer
//! (loopback by default, `ABA_TRUSTED_PEERS` otherwise); `ABA_DEV_USER=dev` gives every other
//! request a user. The database lives in `DATA_DIR` (default: `aba-kit-hello` in the temp
//! directory).
//!
//! Every page is in the person's theme (the `aba_theme` cookie that `/aba/theme` stores), written
//! by the server: `theme::with_look` knows the look for the whole request, and
//! `Shell::page_current` writes it, also on the pages built in `IntoResponse` (the 404 of an
//! unknown path, the page of a database error), which have no request at hand.

use std::{
    net::{Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    process::ExitCode,
};

use aba_kit::{
    AbaUser, Identity, Lang,
    http::{self, VersionInfo},
    sqlite::{self, Db},
    telemetry,
    theme::{self, Look, NavLink, Shell},
    ui::{MessageKind, MessagePage},
};
use axum::{
    Router,
    extract::{FromRef, State},
    http::{StatusCode, header},
    middleware,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{PreEscaped, html};
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

/// What every page of this app has in common.
const SHELL: Shell = Shell {
    app: "Hello",
    nav: &[NavLink {
        href: "/",
        label: "Start",
    }],
    head: PreEscaped(""),
};

/// The schema: entry `i` takes the database from version `i` to `i + 1`. Append only.
const MIGRATIONS: &[&str] = &["CREATE TABLE greetings (
       user_id  TEXT PRIMARY KEY,
       count    INTEGER NOT NULL
     );"];

#[derive(Clone)]
struct AppState {
    identity: Identity,
    db: Db,
}

/// This is what lets `AbaUser` be a handler argument.
impl FromRef<AppState> for Identity {
    fn from_ref(state: &AppState) -> Identity {
        state.identity.clone()
    }
}

/// The app's look while the person picked none: the kit's default (the aba palette, the
/// system's scheme).
const LOOK: Look = Look::palette(theme::Palette::Aba);

/// A page the app answers with instead of the one asked for: built in `IntoResponse`, where no
/// request is at hand, and still in the person's look (`Shell::page_current`).
enum Problem {
    /// The database failed: logged (the SQL problem, never a value of a row), 500.
    Database(rusqlite::Error),
    /// No page at this path: 404.
    NotFound,
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let (status, kind) = match self {
            Problem::Database(error) => {
                tracing::error!(%error, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, MessageKind::Fault)
            }
            Problem::NotFound => (StatusCode::NOT_FOUND, MessageKind::NotFound),
        };
        let message = MessagePage::new(Lang::German, kind).home("/", "Zur Startseite");
        let page = SHELL.page_current(Lang::German, "Hallo", "/", html! { (message) });
        (status, [(header::CACHE_CONTROL, "no-store")], page).into_response()
    }
}

/// A database error as the answer.
fn failed(error: rusqlite::Error) -> Problem {
    Problem::Database(error)
}

/// `GET /`: the page. `Option<AbaUser>` lets it also answer a request without a user.
async fn start(State(state): State<AppState>, user: Option<AbaUser>) -> Result<Response, Problem> {
    let greetings = match &user {
        None => 0,
        Some(user) => {
            let id = user.id.clone();
            state
                .db
                .read(move |conn| {
                    conn.query_row(
                        "SELECT coalesce(sum(count), 0) FROM greetings WHERE user_id = ?1",
                        [id],
                        |row| row.get::<_, i64>(0),
                    )
                })
                .await
                .map_err(failed)?
        }
    };
    let content = html! {
        div class="page-head" {
            h1 { "Hallo" }
            p class="sub" { "Die Bausteine aus aba-kit auf einer Seite." }
        }
        @match &user {
            Some(user) => {
                div class="card" {
                    h2 { "Angemeldet" }
                    dl class="kv" {
                        div { dt { "Benutzer" } dd { (user.id) } }
                        div { dt { "Name" } dd { (user.name) } }
                        div { dt { "Grüße" } dd { (greetings) } }
                    }
                    form class="btn-row" method="post" action="/gruss" {
                        button class="btn primary" type="submit" { "Grüßen" }
                    }
                }
            }
            None => {
                p class="note" {
                    "Nicht angemeldet: kein X-Aba-User von einem vertrauten Absender."
                }
            }
        }
    };
    // A page about one user is never stored by a cache.
    let no_store = [(header::CACHE_CONTROL, "no-store")];
    let page = SHELL.page_current(Lang::German, "Start", "/", content);
    Ok((no_store, page).into_response())
}

/// `POST /gruss`: a write. `AbaUser` answers 401 without a user; the guard in front of the
/// router has already refused the request if another site sent it.
async fn greet(State(state): State<AppState>, user: AbaUser) -> Result<Redirect, Problem> {
    state
        .db
        .write(move |conn| {
            conn.execute(
                "INSERT INTO greetings (user_id, count) VALUES (?1, 1)
                 ON CONFLICT (user_id) DO UPDATE SET count = count + 1",
                [user.id],
            )
        })
        .await
        .map_err(failed)?;
    Ok(Redirect::to("/"))
}

fn app(state: AppState) -> Router {
    let version = VersionInfo::new(
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        option_env!("GIT_SHA"),
    );
    let logged = Router::new()
        .route("/", get(start))
        .route("/gruss", post(greet))
        .fallback(|| async { Problem::NotFound })
        .with_state(state)
        .merge(theme::router())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        );
    // /healthz stays out of the request log: a container health check calls it on a timer.
    // with_look: every page of a request in the person's look, the ones built in IntoResponse
    // too.
    Router::new()
        .merge(http::health_router(version))
        .merge(logged)
        .layer(middleware::from_fn_with_state(LOOK, theme::with_look))
        .layer(middleware::from_fn(http::reject_cross_site_writes))
        .layer(middleware::from_fn(http::security_headers))
}

/// Where the database lives: `DATA_DIR`, else `aba-kit-hello` in the temp directory.
fn data_dir() -> PathBuf {
    std::env::var_os("DATA_DIR")
        .map_or_else(|| std::env::temp_dir().join("aba-kit-hello"), PathBuf::from)
}

/// `hello backup --to <file>` and `hello restore --from <file> [--replace-damaged]`: Ok (the line
/// to print) only when the copy is written and checked, or the restore is done and checked.
fn data_command(db: &Path, args: &[String]) -> anyhow::Result<String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    Ok(match args[..] {
        ["backup", "--to", file] => {
            let copy = sqlite::backup_to(&sqlite::open_existing(db)?, Path::new(file))?;
            format!("{file}: {} bytes, schema {}", copy.bytes, copy.schema)
        }
        ["restore", "--from", file] => {
            let mut conn = sqlite::open_existing(db)?;
            let done = sqlite::restore_from(&mut conn, Path::new(file), MIGRATIONS)?;
            format!("restored; before it: {}", done.before.path.display())
        }
        ["restore", "--from", file, "--replace-damaged"] => {
            let done = sqlite::restore_over_damaged(db, Path::new(file), MIGRATIONS)?;
            let kept: Vec<String> = done.kept.iter().map(|p| p.display().to_string()).collect();
            format!("restored; the damaged files as found: {}", kept.join(", "))
        }
        _ => anyhow::bail!(
            "usage: hello backup --to <file> | hello restore --from <file> [--replace-damaged]"
        ),
    })
}

async fn serve(addr: SocketAddr) -> anyhow::Result<()> {
    let identity = Identity::from_env().map_err(anyhow::Error::msg)?;
    let data_dir = data_dir();
    std::fs::create_dir_all(&data_dir)?;
    let state = AppState {
        identity: identity.clone(),
        db: Db::open(&data_dir.join("hello.db"), MIGRATIONS)?,
    };

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, data_dir = %data_dir.display(), ?identity, "listening");
    // The peer address is what the identity headers are judged by.
    axum::serve(
        listener,
        app(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}

fn main() -> ExitCode {
    let port = match std::env::var("PORT").ok().filter(|p| !p.trim().is_empty()) {
        None => 8080,
        Some(raw) => match raw.trim().parse() {
            Ok(port) => port,
            Err(_) => {
                eprintln!("PORT must be a port number, got {raw:?}");
                return ExitCode::from(2);
            }
        },
    };
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {}
        Some("--healthcheck") => {
            return if http::healthcheck(addr) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            };
        }
        Some("backup" | "restore") => {
            return match data_command(&data_dir().join("hello.db"), &args) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error:#}");
                    ExitCode::FAILURE
                }
            };
        }
        Some(other) => {
            eprintln!(
                "unknown argument {other:?}; the arguments are --healthcheck, backup --to <file> \
                 and restore --from <file> [--replace-damaged]"
            );
            return ExitCode::from(2);
        }
    }

    telemetry::init();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            tracing::error!(%error, "cannot start the async runtime");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(serve(addr)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error = format!("{error:#}"), "server stopped with an error");
            ExitCode::FAILURE
        }
    }
}
