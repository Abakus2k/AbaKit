//! aba-kit: the pieces a small Rust web app behind a sign-on proxy needs, taken out of an
//! existing app's server so that the next app does not write them again.
//!
//! | Module | What it gives an app |
//! |---|---|
//! | [`identity`] | [`AbaUser`], the user the sign-on proxy names in `X-Aba-User` |
//! | [`http`] | the security headers, the guard against cross-site writes, `/healthz` and `/api/version` |
//! | [`theme`] | `aba-theme.css` at `/aba/aba-theme.css` and the page shell for maud |
//! | [`pwa`] | the manifest, head tags, service worker (offline page, Web Push) and register script of an installable app |
//! | [`telemetry`] | the `tracing` setup |
//! | `sqlite` | the data layer: open and migrate a database, the `sqlite::Db` handle, backup and restore (feature `sqlite`, on by default) |
//! | [`time`] | instants as UTC RFC 3339 text, calendar days as `YYYY-MM-DD` |
//! | [`ui`] | the maud twins of aba-ui's widgets: the same markup and classes, server-rendered |
//! | [`uilog`] | the receiver of the usage log: taking, checking, keeping and showing its lines, and the page `/aba/log` |
//!
//! The README shows each piece in an app; `examples/hello.rs` is all of them in one binary.
//! The rule for this crate: every change is checked against the apps that use it, and a widget
//! a maud page can use has the same markup as its aba-ui twin (docs/markup-contract.md).
//!
//! Features: `sqlite` (default) is the data layer, the one part that needs a C compiler
//! (rusqlite's bundled SQLite). With `default-features = false` the crate is
//! pure Rust and builds for `x86_64-unknown-linux-musl` without a C toolchain: identity, http,
//! theme, the maud twins, the usage log's receiver, telemetry, time and the language stay.
//!
//! The six texts aba-kit writes itself (three in the page shell, three JSON error messages) are
//! German unless the app sets a [`Language`] ([`Lang`], the same type aba-ui provides to its
//! widgets). The maud twins' built-in texts come from `aba_core::texts`, as aba-ui's do.

pub mod http;
pub mod identity;
mod language;
pub mod pwa;
#[cfg(feature = "sqlite")]
pub mod sqlite;
pub mod telemetry;
pub mod theme;
pub mod time;
pub mod ui;
pub mod uilog;

pub use aba_core::{Lang, strings, ui_name};
pub use identity::{AbaUser, Identity};
pub use language::Language;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

/// The JSON body of an error this crate answers with: `code`, `message` and `details`, the
/// shape of the apps' own API errors, so a client reads every error of an app the same way.
#[derive(serde::Serialize)]
struct ErrorBody {
    code: &'static str,
    message: &'static str,
    details: [&'static str; 0],
}

fn error_response(status: StatusCode, code: &'static str, message: &'static str) -> Response {
    let body = ErrorBody {
        code,
        message,
        details: [],
    };
    (status, Json(body)).into_response()
}

#[cfg(test)]
mod test_util {
    use axum::{body::Body, http::Response};
    use http_body_util::BodyExt;

    pub async fn body_string(response: Response<Body>) -> String {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    pub fn header_of<'a>(response: &'a Response<Body>, name: &str) -> &'a str {
        response
            .headers()
            .get(name)
            .unwrap_or_else(|| panic!("missing header {name}"))
            .to_str()
            .unwrap()
    }
}
