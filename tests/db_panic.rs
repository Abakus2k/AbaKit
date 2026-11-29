//! A panic in a `Db` closure reaches the handler as the same panic, and hyper then drops the
//! connection. An app that answers its own JSON 500 instead wraps its router in tower-http's
//! `CatchPanicLayer` (feature `catch-panic`): the kit needs no option for it.

use aba_kit::sqlite::Db;
use axum::{
    Router,
    body::Body,
    extract::State,
    http::{Request, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use http_body_util::BodyExt;
use tower::ServiceExt;
use tower_http::catch_panic::CatchPanicLayer;

/// The app's own answer to a panic: the JSON error shape the kit's 400, 401 and 403 use.
fn json_500(_panic: Box<dyn std::any::Any + Send + 'static>) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(header::CONTENT_TYPE, "application/json")],
        r#"{"code":"internal","message":"Something went wrong","details":[]}"#,
    )
        .into_response()
}

async fn count(State(db): State<Db>) -> Result<String, StatusCode> {
    db.read(|conn| conn.query_row("SELECT 1 + 1", [], |row| row.get::<_, i64>(0)))
        .await
        .map(|n| n.to_string())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn broken(State(db): State<Db>) -> Result<String, StatusCode> {
    db.read(|_conn| -> Result<String, rusqlite::Error> { panic!("a bug in the closure") })
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn get_status(app: &Router, uri: &str) -> (StatusCode, String) {
    let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn a_panic_in_the_closure_becomes_the_apps_500_behind_catch_panic() {
    let db = Db::new(rusqlite::Connection::open_in_memory().unwrap());
    let app = Router::new()
        .route("/count", get(count))
        .route("/broken", get(broken))
        .with_state(db)
        .layer(CatchPanicLayer::custom(json_500));

    let (status, body) = get_status(&app, "/broken").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json["code"], "internal");
    assert_eq!(json["details"], serde_json::json!([]));

    // The connection the panic left behind is used on.
    assert_eq!(
        get_status(&app, "/count").await,
        (StatusCode::OK, "2".to_owned())
    );
}
