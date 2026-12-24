//! The usage log's receiver for the browser tests (0.13.0): a local one for the app `demo`, in a temporary folder
//! that lives as long as the server, on the server's own `/aba/log` routes.
//!
//! | Path | What |
//! |---|---|
//! | `POST /__harness/uilog/people?n=one\|several` | how many people the app has; the demo starts with `several`, so no other test records by accident |
//! | `POST /__harness/uilog/answer?status=204\|403\|404\|409\|429\|500\|html\|real` | what `/aba/log` and `/aba/log/state` answer from now on; `html` is a 200 with a web page, as a static app gives, `real` the receiver again; with `&once=1` only the next `POST /aba/log` gets it |
//! | `POST /__harness/uilog/hold?ms=<n>` | from now on the answer of every `POST /aba/log` leaves the server `n` ms after the receiver has it; 0 is at once again. With it a test sees what a page does before it has heard the answer |
//! | `GET /__harness/uilog/stored` | the lines the receiver keeps, one per text line |
//! | `GET /__harness/uilog/sends` | how many `POST /aba/log` have arrived |
//!
//! [`stored`] and [`sends`] ask over a plain `TcpStream`, not through the page, so they work while the page is
//! offline.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use aba_kit::uilog::{self, Level, People, Receiver};
use axum::{
    Router,
    extract::{Request, State},
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};

const APP: &str = "demo";

struct Demo {
    log: Receiver,
    folder: tempfile::TempDir,
    answer: Mutex<Option<String>>,
    /// The next send only.
    once: Mutex<Option<String>>,
    sends: AtomicU32,
    /// How long the answer of a send is held back, in ms.
    hold: AtomicU64,
}

/// The receiver's routes and the harness's own for it.
pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let folder = tempfile::tempdir().expect("a folder for the usage log");
    let log = Receiver::local(folder.path(), APP, Level::Full, People::Several);
    let demo = Arc::new(Demo {
        log: log.clone(),
        folder,
        answer: Mutex::new(None),
        once: Mutex::new(None),
        sends: AtomicU32::new(0),
        hold: AtomicU64::new(0),
    });
    let receiver = uilog::router::<Arc<Demo>>(log)
        .route_layer(middleware::from_fn_with_state(demo.clone(), answered));
    Router::new()
        .route("/__harness/uilog/people", post(set_people))
        .route("/__harness/uilog/answer", post(set_answer))
        .route("/__harness/uilog/hold", post(set_hold))
        .route("/__harness/uilog/stored", get(lines))
        .route("/__harness/uilog/sends", get(count))
        .merge(receiver)
        .with_state(demo)
}

/// Counts the sends and, while an answer is set, gives it instead of the receiver. Holds the answer
/// of a send back as long as it is asked to.
async fn answered(State(demo): State<Arc<Demo>>, request: Request, next: Next) -> Response {
    let send = request.uri().path() == "/aba/log" && request.method() == Method::POST;
    let response = answer(&demo, send, request, next).await;
    let hold = demo.hold.load(Ordering::SeqCst);
    if send && hold > 0 {
        tokio::time::sleep(Duration::from_millis(hold)).await;
    }
    response
}

/// The receiver's answer, or the one that is set.
async fn answer(demo: &Demo, send: bool, request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let mut once = None;
    if send {
        demo.sends.fetch_add(1, Ordering::SeqCst);
        once = demo
            .once
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }
    let set = once.or_else(|| {
        demo.answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    });
    let Some(set) = set.filter(|_| path == "/aba/log" || path == "/aba/log/state") else {
        return next.run(request).await;
    };
    let no_store = [(header::CACHE_CONTROL, "no-store")];
    if set == "html" {
        let html = [(header::CONTENT_TYPE, "text/html; charset=utf-8")];
        return (no_store, html, "<!doctype html><title>A static app</title>").into_response();
    }
    let status = set
        .parse()
        .ok()
        .and_then(|code| StatusCode::from_u16(code).ok());
    (
        status.unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        no_store,
    )
        .into_response()
}

/// The value of the query's `name`.
fn query(request: &Request, name: &str) -> Option<String> {
    request.uri().query()?.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then(|| value.to_owned())
    })
}

async fn set_people(State(demo): State<Arc<Demo>>, request: Request) -> StatusCode {
    let people = match query(&request, "n").as_deref() {
        Some("one") => People::One,
        Some("several") => People::Several,
        _ => return StatusCode::BAD_REQUEST,
    };
    demo.log.set_people(APP, people);
    StatusCode::NO_CONTENT
}

async fn set_answer(State(demo): State<Arc<Demo>>, request: Request) -> StatusCode {
    let Some(status) = query(&request, "status") else {
        return StatusCode::BAD_REQUEST;
    };
    let place = if query(&request, "once").is_some() {
        &demo.once
    } else {
        &demo.answer
    };
    *place.lock().unwrap_or_else(PoisonError::into_inner) = (status != "real").then_some(status);
    StatusCode::NO_CONTENT
}

async fn set_hold(State(demo): State<Arc<Demo>>, request: Request) -> StatusCode {
    let Some(ms) = query(&request, "ms").and_then(|ms| ms.parse().ok()) else {
        return StatusCode::BAD_REQUEST;
    };
    demo.hold.store(ms, Ordering::SeqCst);
    StatusCode::NO_CONTENT
}

async fn lines(State(demo): State<Arc<Demo>>) -> Response {
    (
        [(header::CACHE_CONTROL, "no-store")],
        read_files(&demo.folder.path().join(APP)),
    )
        .into_response()
}

async fn count(State(demo): State<Arc<Demo>>) -> Response {
    demo.sends
        .load(Ordering::SeqCst)
        .to_string()
        .into_response()
}

/// Every line of the files in `folder`, oldest file first.
fn read_files(folder: &Path) -> String {
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|file| std::fs::read_to_string(file).ok())
        .collect()
}

/// `GET path` on the server of `base_url` (`http://127.0.0.1:port/...`), over a plain connection; the body.
fn ask(base_url: &str, path: &str) -> String {
    let host = base_url
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .expect("a test server's address");
    let mut stream = TcpStream::connect(host).expect("the test server");
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .expect("the request");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("the answer");
    let (head, body) = answer.split_once("\r\n\r\n").expect("an answer");
    assert!(head.starts_with("HTTP/1.1 200"), "{path}: {head}");
    body.to_owned()
}

/// The lines the demo's receiver keeps, oldest first.
pub fn stored(base_url: &str) -> Vec<String> {
    ask(base_url, "/__harness/uilog/stored")
        .lines()
        .map(str::to_owned)
        .collect()
}

/// How many `POST /aba/log` the demo's receiver has seen.
pub fn sends(base_url: &str) -> u32 {
    ask(base_url, "/__harness/uilog/sends")
        .trim()
        .parse()
        .expect("a number")
}
