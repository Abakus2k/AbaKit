//! The receiver of the usage log (0.13.0): it takes the lines a page sends, checks each one, keeps them in files and
//! shows them to the person they are about. What a line can say and what the log never holds is in docs/ui-log.md and
//! `aba_core::uilog`.
//!
//! Two forms of one [`Receiver`]:
//!
//! ```
//! use aba_kit::{Identity, uilog::{self, Level, People, Receiver}};
//! use axum::{Router, middleware};
//!
//! // One receiver for many apps, behind the sign-on proxy, which names the person (`X-Aba-User`) and the app
//! // (`X-Aba-App`).
//! let log = Receiver::shared("/var/lib/usage-log", Identity::default())
//!     .person("p1") // the one person whose devices may record
//!     .app("pantry", Level::Full, People::One) // one person: the devices start by themselves
//!     .app("ledger", Level::Strict, People::Several) // more than one: only after a press
//!     .reader("overview"); // the app id under which every app's lines can be read
//! log.set_people("pantry", People::Several); // also while it runs, from a server's own list of people
//!
//! // Inside an app on the person's own computer.
//! let local = Receiver::local("usage-log", "ledger", Level::Strict, People::One).host("desk.example:8080");
//!
//! // Inside the app's guard and header layers, as every route.
//! let app: Router = Router::new()
//!     .merge(uilog::router(local))
//!     .layer(middleware::from_fn(aba_kit::http::reject_cross_site_writes))
//!     .layer(middleware::from_fn(aba_kit::http::security_headers));
//! # let _ = log;
//! ```
//!
//! The server must be started with `into_make_service_with_connect_info::<SocketAddr>()` for a shared receiver:
//! without the peer address no header of the proxy counts.

mod page;
mod store;

use std::{
    collections::BTreeMap,
    convert::Infallible,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock},
};

use aba_core::uilog::{self as core, DEVICE_COOKIE, LOG_PATH, STATE_PATH, mark_lines};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, FromRequestParts, OptionalFromRequestParts, State},
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header, request::Parts},
    middleware,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;

pub use aba_core::uilog::{Level, Mark};

use crate::{
    AbaUser, Identity,
    identity::valid_app_id,
    theme::{came_over_https, request_host},
};
use store::{Now, Store, Taken};

/// The header in which the sign-on proxy names the app a request belongs to (shared receiver). It counts only from a
/// trusted peer, as the identity headers do.
pub const APP_HEADER: &str = "x-aba-app";

/// One request with lines is at most this big.
const MAX_BODY: usize = 64 * 1024;

/// How many people can sign in to an app. A person is somebody who can sign in, not a visitor of a public page.
///
/// With [`People::One`] the devices of that one person start recording by themselves (an app that asks); with
/// [`People::Several`] only after a press of "Start recording". The app's program or server says it, never a default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum People {
    One,
    Several,
}

/// The receiver of the usage log. A cheap clone over shared state.
#[derive(Clone)]
pub struct Receiver(Arc<Inner>);

struct Inner {
    setup: RwLock<Setup>,
    store: Mutex<Store>,
}

struct Setup {
    kind: Kind,
    apps: BTreeMap<String, Rules>,
}

enum Kind {
    Shared {
        identity: Identity,
        person: Option<String>,
        reader: Option<String>,
    },
    Local {
        app: String,
        hosts: Vec<String>,
    },
}

#[derive(Clone, Copy)]
struct Rules {
    level: Level,
    people: People,
}

impl std::fmt::Debug for Receiver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Receiver")
    }
}

impl Receiver {
    fn new(root: PathBuf, kind: Kind) -> Receiver {
        Receiver(Arc::new(Inner {
            setup: RwLock::new(Setup {
                kind,
                apps: BTreeMap::new(),
            }),
            store: Mutex::new(Store::new(root)),
        }))
    }

    /// One receiver for many apps, behind the sign-on proxy: the person is the [`AbaUser`] of `identity`, the app
    /// is `X-Aba-App`, and both count only from a trusted peer. Name the person with [`person`](Receiver::person) and
    /// each app with [`app`](Receiver::app); the files are kept under `root`.
    pub fn shared(root: impl Into<PathBuf>, identity: Identity) -> Receiver {
        Receiver::new(
            root.into(),
            Kind::Shared {
                identity,
                person: None,
                reader: None,
            },
        )
    }

    /// A receiver inside an app on the person's own computer, for the app `app` alone: there is no person, and it
    /// answers only when `Host` is `127.0.0.1`, `localhost` or `[::1]` (any port) or one named with
    /// [`host`](Receiver::host). Without that rule a page of another site could reach it through a changed DNS
    /// answer. The app decides who can reach its port. `app` is the app id: lower-case letters, digits and `-`, at
    /// most 32 characters (another one is logged and answers 404).
    pub fn local(folder: impl Into<PathBuf>, app: &str, level: Level, people: People) -> Receiver {
        let log = Receiver::new(
            folder.into(),
            Kind::Local {
                app: app.to_owned(),
                hosts: Vec::new(),
            },
        );
        log.add_app(app, Rules { level, people });
        log
    }

    /// The one person whose devices may record (shared receiver).
    #[must_use]
    pub fn person(self, id: impl Into<String>) -> Receiver {
        if let Kind::Shared { person, .. } = &mut self.setup_mut().kind {
            *person = Some(id.into());
        }
        self
    }

    /// An app of a shared receiver with how much it lets be recorded and how many people it has. An app that was not
    /// named is 404. The id is checked as in [`local`](Receiver::local).
    #[must_use]
    pub fn app(self, id: &str, level: Level, people: People) -> Receiver {
        if matches!(self.setup_mut().kind, Kind::Shared { .. }) {
            self.add_app(id, Rules { level, people });
        } else {
            tracing::warn!("uilog: a local receiver has one app; .app() is ignored");
        }
        self
    }

    /// The app id under which the person reads every app's lines (`GET /aba/log/all`; shared receiver).
    #[must_use]
    pub fn reader(self, id: &str) -> Receiver {
        if let Kind::Shared { reader, .. } = &mut self.setup_mut().kind {
            *reader = Some(id.to_owned());
        }
        self
    }

    /// Another `Host` under which a local receiver answers, `desk.example:8080`; without a port, any port.
    #[must_use]
    pub fn host(self, host: &str) -> Receiver {
        if let Kind::Local { hosts, .. } = &mut self.setup_mut().kind {
            hosts.push(host.to_ascii_lowercase());
        }
        self
    }

    /// Says how many people the app `app` has now; the next request sees it. An app that was not named is left
    /// alone.
    pub fn set_people(&self, app: &str, people: People) {
        if let Some(rules) = self.setup_mut().apps.get_mut(app) {
            rules.people = people;
        }
    }

    fn add_app(&self, id: &str, rules: Rules) {
        if valid_app_id(id) {
            self.setup_mut().apps.insert(id.to_owned(), rules);
        } else {
            tracing::error!(
                "uilog: an app id must be lower-case letters, digits and -, at most 32 characters"
            );
        }
    }

    fn setup_mut(&self) -> std::sync::RwLockWriteGuard<'_, Setup> {
        self.0.setup.write().unwrap_or_else(PoisonError::into_inner)
    }

    fn setup(&self) -> std::sync::RwLockReadGuard<'_, Setup> {
        self.0.setup.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// The store, after the day's housekeeping.
    fn store(&self, now: Now) -> MutexGuard<'_, Store> {
        let mut store = self.0.store.lock().unwrap_or_else(PoisonError::into_inner);
        store.daily(now.day);
        store
    }
}

/// The routes of the receiver, for `merge` into an app's router, inside its guard and header layers. It also guards
/// its own writes with [`reject_cross_site_writes`](crate::http::reject_cross_site_writes).
pub fn router<S>(log: Receiver) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route(LOG_PATH, get(page::show).post(take))
        .route(STATE_PATH, get(state))
        .route("/aba/log/on", post(on))
        .route("/aba/log/off", post(off))
        .route("/aba/log/mine", get(mine))
        .route("/aba/log/delete", post(delete))
        .route("/aba/log/all", get(all))
        .route_layer(DefaultBodyLimit::max(MAX_BODY))
        .route_layer(middleware::from_fn(crate::http::reject_cross_site_writes))
        .with_state(log)
}

/// What a handler knows of the request: never its body.
struct Caller {
    peer: Option<IpAddr>,
    headers: HeaderMap,
    uri: Uri,
    /// The trusted user, when the receiver is shared.
    user: Option<String>,
}

impl FromRequestParts<Receiver> for Caller {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, log: &Receiver) -> Result<Self, Infallible> {
        let identity = match &log.setup().kind {
            Kind::Shared { identity, .. } => Some(identity.clone()),
            Kind::Local { .. } => None,
        };
        let mut user = None;
        if let Some(identity) = &identity {
            let found = <AbaUser as OptionalFromRequestParts<Identity>>::from_request_parts(
                parts, identity,
            )
            .await;
            user = found.ok().flatten().map(|found| found.id);
        }
        let peer = ConnectInfo::<SocketAddr>::from_request_parts(parts, log)
            .await
            .ok()
            .map(|ConnectInfo(addr)| addr.ip());
        Ok(Caller {
            peer,
            headers: parts.headers.clone(),
            uri: parts.uri.clone(),
            user,
        })
    }
}

impl Caller {
    /// Every `Cookie` header (HTTP/2 may split them) as one.
    fn cookies(&self) -> String {
        let all: Vec<&str> = self
            .headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .collect();
        all.join("; ")
    }

    /// The host the browser asked for, for the cookies.
    fn host(&self) -> String {
        let named = request_host(&self.headers);
        match self.uri.authority() {
            Some(authority) if named.is_empty() => authority.to_string(),
            _ => named,
        }
    }

    fn wants_json(&self) -> bool {
        self.headers
            .get_all(header::ACCEPT)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .any(|value| value.contains("application/json"))
    }
}

/// Who and what a request is about.
struct Context {
    app: String,
    level: Level,
    people: People,
    local: bool,
    /// The person, or anybody on a local receiver.
    may: bool,
    /// The proxy names somebody who is not the person.
    another: bool,
}

/// The app of a request: the local app (after the `Host` rule, 403), or `X-Aba-App` from a trusted peer (404 for
/// none or one that was not named, 400 for two).
fn context(log: &Receiver, caller: &Caller) -> Result<Context, StatusCode> {
    let setup = log.setup();
    let (app, local, may, another) = match &setup.kind {
        Kind::Local { app, hosts } => {
            if !local_host(&caller.host(), hosts) {
                return Err(StatusCode::FORBIDDEN);
            }
            (app.clone(), true, true, false)
        }
        Kind::Shared {
            identity, person, ..
        } => {
            let app = header_app(identity, caller)?.ok_or(StatusCode::NOT_FOUND)?;
            let may = person.is_some() && caller.user == *person;
            (app, false, may, caller.user.is_some() && !may)
        }
    };
    let rules = setup.apps.get(&app).copied().ok_or(StatusCode::NOT_FOUND)?;
    Ok(Context {
        app,
        level: rules.level,
        people: rules.people,
        local,
        may,
        another,
    })
}

/// [`context`] for a route that only the person (or a local receiver) may use.
fn allowed(log: &Receiver, caller: &Caller) -> Result<Context, StatusCode> {
    let ctx = context(log, caller)?;
    if ctx.may {
        Ok(ctx)
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

/// The value of `X-Aba-App` from a trusted peer; two values mean a client's header got through.
fn header_app(identity: &Identity, caller: &Caller) -> Result<Option<String>, StatusCode> {
    if !identity.trusts_peer(caller.peer) {
        return Ok(None);
    }
    let mut values = caller.headers.get_all(APP_HEADER).iter();
    match (values.next(), values.next()) {
        (Some(_), Some(_)) => Err(StatusCode::BAD_REQUEST),
        (value, _) => Ok(value
            .and_then(|value| value.to_str().ok())
            .map(|value| value.trim().to_owned())),
    }
}

/// Whether a local receiver answers under `host`: the loopback names on any port, or a named one.
fn local_host(host: &str, named: &[String]) -> bool {
    let host = host.to_ascii_lowercase();
    // The name without a port: `[::1]:80` keeps its brackets, `127.0.0.1:80` loses `:80`.
    let name = match host.rsplit_once(':') {
        Some((name, port))
            if !port.is_empty()
                && port.bytes().all(|b| b.is_ascii_digit())
                && (name.ends_with(']') || !name.contains(':')) =>
        {
            name
        }
        _ => host.as_str(),
    };
    matches!(name, "127.0.0.1" | "localhost" | "[::1]")
        || named.iter().any(|one| *one == host || one == name)
}

/// The values of the device cookie that have its form: 32 lower-case hex digits.
fn device_ids(cookies: &str) -> impl Iterator<Item = &str> {
    cookies.split(';').filter_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        (name.trim() == DEVICE_COOKIE && is_device_id(value.trim())).then_some(value.trim())
    })
}

fn is_device_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The `Set-Cookie` lines that store (`Some`) or remove the device cookie, with the line that removes a host-only one
/// before it on the shared domain, as `set_cookie_headers` does for the theme.
fn device_lines(id: Option<&str>, host: &str, secure: bool) -> Vec<String> {
    let secure = if secure { "; Secure" } else { "" };
    let line = |value: &str, age: u32, domain: &str| {
        format!(
            "{DEVICE_COOKIE}={value}; Path=/; Max-Age={age}; HttpOnly; SameSite=Strict{secure}{domain}"
        )
    };
    let domain = aba_core::theme::cookie_domain(host);
    let mut lines = Vec::new();
    if domain.is_some() {
        lines.push(line("", 0, ""));
    }
    let domain = domain.map_or(String::new(), |d| format!("; Domain={d}"));
    lines.push(match id {
        Some(id) => line(id, aba_core::theme::COOKIE_MAX_AGE, &domain),
        None => line("", 0, &domain),
    });
    lines
}

fn set_cookies(response: &mut Response, lines: Vec<String>) {
    for line in lines {
        if let Ok(value) = HeaderValue::from_str(&line) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
}

fn no_store(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn status(code: StatusCode) -> Response {
    no_store(code.into_response())
}

/// 403 for somebody the receiver does not record for.
fn refused() -> Response {
    no_store(
        (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "may": false })),
        )
            .into_response(),
    )
}

/// The answer to a request that [`context`] turns away.
fn turned_away(code: StatusCode) -> Response {
    if code == StatusCode::FORBIDDEN {
        refused()
    } else {
        status(code)
    }
}

/// An answer for a file that could not be read or written: the page keeps its lines. The error names a file, never a
/// line.
fn failed(error: std::io::Error) -> Response {
    tracing::warn!("uilog: the log cannot be read or written: {error}");
    status(StatusCode::INTERNAL_SERVER_ERROR)
}

/// The value of `name` in a form body (`a=b&c=d`); the values the log reads need no decoding.
fn field<'a>(body: &'a [u8], name: &str) -> Option<&'a str> {
    let body = std::str::from_utf8(body).ok()?;
    body.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then_some(value.trim())
    })
}

/// `POST /aba/log`: the lines of a page. The device cookie decides who sends, also where nobody is signed in. While
/// somebody else than the person is signed in on that device, nothing is kept.
async fn take(State(log): State<Receiver>, caller: Caller, body: Bytes) -> Response {
    let ctx = match context(&log, &caller) {
        Ok(ctx) => ctx,
        Err(code) => return turned_away(code),
    };
    let cookies = caller.cookies();
    let mark = core::mark(&cookies);
    let Some(mark @ (Mark::Itself | Mark::Pressed)) = mark else {
        return status(StatusCode::FORBIDDEN);
    };
    let now = Now::read();
    let mut store = log.store(now);
    let (id, sign) = match store.device(ctx.local, device_ids(&cookies)) {
        Ok(Some(found)) => found,
        Ok(None) => return status(StatusCode::FORBIDDEN),
        Err(error) => return failed(error),
    };
    if mark == Mark::Itself && ctx.people == People::Several {
        return status(StatusCode::CONFLICT);
    }
    if ctx.another {
        // Not a refusal: the page would keep the lines and send them when the person is back.
        return status(StatusCode::NO_CONTENT);
    }
    let taken = match store.take(&ctx.app, ctx.level, sign, &body, now) {
        Ok(taken) => taken,
        Err(error) => return failed(error),
    };
    match taken {
        Taken::TooMany => status(StatusCode::PAYLOAD_TOO_LARGE),
        Taken::Full => status(StatusCode::TOO_MANY_REQUESTS),
        Taken::Stored { start } => {
            let mut response = status(StatusCode::NO_CONTENT);
            if start {
                // The cookies live a year from the last use.
                if !ctx.local
                    && let Err(error) = store.touch(&id, now.day)
                {
                    return failed(error);
                }
                let host = caller.host();
                let secure = came_over_https(&caller.headers, &host);
                set_cookies(&mut response, mark_lines(mark, &host, secure));
                set_cookies(&mut response, device_lines(Some(&id), &host, secure));
            }
            response
        }
    }
}

/// The JSON of `GET /aba/log/state` and of the answers of the switches.
#[derive(Serialize)]
struct StateBody {
    may: bool,
    /// Lines of this device would be taken here.
    on: bool,
    /// They would not, the mark is not `off` and the app has one person: the page may switch itself on.
    by_itself: bool,
    /// This app's lines of today, of every device.
    today: usize,
    /// The time of this app's newest line.
    last: Option<u64>,
    /// Today takes no more.
    full: bool,
    /// Lines refused since the server started.
    refused: u64,
}

fn state_of(
    store: &mut Store,
    ctx: &Context,
    mark: Option<Mark>,
    known: bool,
    now: Now,
) -> std::io::Result<StateBody> {
    let on = known
        && matches!(mark, Some(Mark::Itself | Mark::Pressed))
        && !(mark == Some(Mark::Itself) && ctx.people == People::Several);
    let today = store.day_lines(&ctx.app, now.day)?;
    Ok(StateBody {
        may: true,
        on,
        by_itself: !on && mark != Some(Mark::Off) && ctx.people == People::One,
        today,
        last: store.last(&ctx.app)?,
        full: store.is_full(&ctx.app, now.day)?,
        refused: store.refused(&ctx.app),
    })
}

/// `GET /aba/log/state`. It changes nothing and sets no cookie.
async fn state(State(log): State<Receiver>, caller: Caller) -> Response {
    let ctx = match allowed(&log, &caller) {
        Ok(ctx) => ctx,
        Err(code) => return turned_away(code),
    };
    let cookies = caller.cookies();
    let now = Now::read();
    let mut store = log.store(now);
    let known = match store.device(ctx.local, device_ids(&cookies)) {
        Ok(found) => found.is_some(),
        Err(error) => return failed(error),
    };
    match state_of(&mut store, &ctx, core::mark(&cookies), known, now) {
        Ok(body) => no_store(Json(body).into_response()),
        Err(error) => failed(error),
    }
}

/// The answer of a switch or a delete: the state for a script, else back to the page.
fn after(caller: &Caller, state: std::io::Result<StateBody>) -> Response {
    if caller.wants_json() {
        match state {
            Ok(body) => no_store(Json(body).into_response()),
            Err(error) => failed(error),
        }
    } else {
        no_store((StatusCode::SEE_OTHER, [(header::LOCATION, LOG_PATH)]).into_response())
    }
}

/// `POST /aba/log/on`: a press (the mark `on`), or with `by=itself` the page switching itself on.
async fn on(State(log): State<Receiver>, caller: Caller, body: Bytes) -> Response {
    let ctx = match allowed(&log, &caller) {
        Ok(ctx) => ctx,
        Err(code) => return turned_away(code),
    };
    let cookies = caller.cookies();
    let old = core::mark(&cookies);
    let by_itself = field(&body, "by") == Some("itself");
    if by_itself && (ctx.people == People::Several || old == Some(Mark::Off)) {
        return status(StatusCode::CONFLICT);
    }
    let mark = if by_itself && old != Some(Mark::Pressed) {
        Mark::Itself
    } else {
        Mark::Pressed
    };
    let now = Now::read();
    let mut store = log.store(now);
    let id = match store.switch_on(ctx.local, device_ids(&cookies), now.day) {
        Ok(id) => id,
        Err(error) => return failed(error),
    };
    let state = state_of(&mut store, &ctx, Some(mark), true, now);
    let mut response = after(&caller, state);
    let host = caller.host();
    let secure = came_over_https(&caller.headers, &host);
    set_cookies(&mut response, mark_lines(mark, &host, secure));
    set_cookies(&mut response, device_lines(Some(&id), &host, secure));
    response
}

/// `POST /aba/log/off`: the mark becomes `off`, the device cookie and the device go.
async fn off(State(log): State<Receiver>, caller: Caller) -> Response {
    let ctx = match allowed(&log, &caller) {
        Ok(ctx) => ctx,
        Err(code) => return turned_away(code),
    };
    let cookies = caller.cookies();
    let now = Now::read();
    let mut store = log.store(now);
    if !ctx.local
        && let Err(error) = store.switch_off(device_ids(&cookies))
    {
        return failed(error);
    }
    let state = state_of(&mut store, &ctx, Some(Mark::Off), false, now);
    let mut response = after(&caller, state);
    let host = caller.host();
    let secure = came_over_https(&caller.headers, &host);
    set_cookies(&mut response, mark_lines(Mark::Off, &host, secure));
    set_cookies(&mut response, device_lines(None, &host, secure));
    response
}

/// `GET /aba/log/mine`: this app's lines as a file.
async fn mine(State(log): State<Receiver>, caller: Caller) -> Response {
    let ctx = match allowed(&log, &caller) {
        Ok(ctx) => ctx,
        Err(code) => return turned_away(code),
    };
    // The lock is held for the list only, which the end of this line gives back.
    let parts = log.store(Now::read()).export(&ctx.app);
    match gathered(parts).await {
        Ok(lines) => file(lines, &format!("usage-log-{}.jsonl", ctx.app)),
        Err(error) => failed(error),
    }
}

/// Reads the listed files of an export off the runtime's threads and without the store's lock: there
/// may be hundreds of megabytes, and lines of every app keep coming in meanwhile.
async fn gathered(parts: std::io::Result<Vec<store::Part>>) -> std::io::Result<Vec<u8>> {
    let parts = parts?;
    tokio::task::spawn_blocking(move || store::read_parts(parts))
        .await
        .map_err(std::io::Error::other)?
}

/// `body` as a file of JSON lines.
fn file(body: Vec<u8>, name: &str) -> Response {
    let headers = [
        (
            header::CONTENT_TYPE,
            "application/jsonl; charset=utf-8".to_owned(),
        ),
        (
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        ),
    ];
    no_store((headers, body).into_response())
}

/// `POST /aba/log/delete`: the form field `what` is `app` or `all`.
async fn delete(State(log): State<Receiver>, caller: Caller, body: Bytes) -> Response {
    let ctx = match allowed(&log, &caller) {
        Ok(ctx) => ctx,
        Err(code) => return turned_away(code),
    };
    let only = match field(&body, "what") {
        Some("app") => Some(ctx.app.as_str()),
        Some("all") => None,
        _ => return status(StatusCode::BAD_REQUEST),
    };
    let cookies = caller.cookies();
    let now = Now::read();
    let mut store = log.store(now);
    if let Err(error) = store.delete(only) {
        return failed(error);
    }
    let known = match store.device(ctx.local, device_ids(&cookies)) {
        Ok(found) => found.is_some(),
        Err(error) => return failed(error),
    };
    let state = state_of(&mut store, &ctx, core::mark(&cookies), known, now);
    after(&caller, state)
}

/// `GET /aba/log/all?from=YYYY-MM-DD`: every app's lines, for the person under the reader's app id (shared only).
async fn all(State(log): State<Receiver>, caller: Caller) -> Response {
    {
        let setup = log.setup();
        let Kind::Shared {
            identity,
            person,
            reader,
        } = &setup.kind
        else {
            return status(StatusCode::NOT_FOUND);
        };
        match header_app(identity, &caller) {
            Ok(app) if app.is_some() && app == *reader => {}
            Ok(_) => return status(StatusCode::NOT_FOUND),
            Err(code) => return turned_away(code),
        }
        if person.is_none() || caller.user != *person {
            return refused();
        }
    }
    let from = match caller
        .uri
        .query()
        .and_then(|query| field(query.as_bytes(), "from"))
    {
        None => None,
        Some(text) => match crate::time::parse_day(text) {
            Ok(day) => Some(day),
            Err(_) => return status(StatusCode::BAD_REQUEST),
        },
    };
    let parts = log.store(Now::read()).export_all(from);
    match gathered(parts).await {
        Ok(lines) => file(lines, "usage-log.jsonl"),
        Err(error) => failed(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_receiver_answers_only_loopback_names_and_the_named_hosts() {
        let named = vec!["desk.example:8080".to_owned(), "lan.example".to_owned()];
        for host in [
            "127.0.0.1",
            "127.0.0.1:8080",
            "localhost:3000",
            "LocalHost",
            "[::1]",
            "[::1]:80",
            "desk.example:8080",
            "lan.example:9",
            "lan.example",
        ] {
            assert!(local_host(host, &named), "{host}");
        }
        for host in [
            "",
            "evil.example",
            "127.0.0.1.evil.example",
            "localhost.evil.example:80",
            "desk.example",
            "desk.example:9",
            "192.168.1.5:8080",
            "::1",
            "localhost:abc",
        ] {
            assert!(!local_host(host, &named), "{host}");
        }
    }

    #[test]
    fn the_device_cookie_is_read_only_in_its_own_form() {
        let good = "0123456789abcdef0123456789abcdef";
        let cookies = format!("a=1; {DEVICE_COOKIE}=short; {DEVICE_COOKIE}={good}; other={good}");
        assert_eq!(device_ids(&cookies).collect::<Vec<_>>(), [good]);
        assert_eq!(
            device_ids("aba_uilog_id=0123456789ABCDEF0123456789ABCDEF").count(),
            0
        );
        assert_eq!(device_ids("aba_uilog_id=../../etc/passwd").count(), 0);
    }

    #[test]
    fn the_device_cookie_lines_follow_the_host_and_the_scheme() {
        let id = "0123456789abcdef0123456789abcdef";
        assert_eq!(
            device_lines(Some(id), "127.0.0.1:8080", false),
            [format!(
                "{DEVICE_COOKIE}={id}; Path=/; Max-Age=31536000; HttpOnly; SameSite=Strict"
            )]
        );
        let domain = aba_core::theme::SHARED_DOMAIN;
        let shared = device_lines(Some(id), &format!("pantry.{domain}"), true);
        assert_eq!(shared.len(), 2);
        assert_eq!(
            shared[0],
            format!("{DEVICE_COOKIE}=; Path=/; Max-Age=0; HttpOnly; SameSite=Strict; Secure")
        );
        assert!(
            shared[1].ends_with(&format!("; Secure; Domain={domain}")),
            "{}",
            shared[1]
        );
        assert!(device_lines(None, "localhost", false)[0].contains("Max-Age=0"));
    }
}
