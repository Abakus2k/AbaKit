//! Serves the built gallery (and the maud pages) under the production CSP for a look in a
//! browser of your own, as the browser tests serve it:
//!
//!     cargo run -p aba-browser-tests --bin aba-gallery-serve -- [port]
//!
//! Port 0 (the default) picks a free one; the address is printed. Builds the gallery first when
//! its dist is missing or stale (as the tests do). Opens no window; stop it with Ctrl+C.

fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(0);
    let dist = aba_browser_tests::gallery_dist();
    let rt = tokio::runtime::Runtime::new().expect("a tokio runtime");
    rt.block_on(async {
        let addr = aba_browser_tests::server::start(dist.clone(), port)
            .await
            .expect("the server starts");
        println!("gallery: http://{addr}/   (dist: {})", dist.display());
        println!("maud twins: http://{addr}/maud");
        std::future::pending::<()>().await;
    });
}
