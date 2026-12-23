//! The layout check in Chrome (docs/layout.md): the gallery's demo app and its server twin follow
//! every rule in German and English, a screen made wrong is told line by line, and a view that
//! hides the bar needs its exception.

use std::panic::{AssertUnwindSafe, catch_unwind};

use aba_browser_tests::{Session, View, layout, maud_pages};
use aba_contract::layout::{GEAR_PATHS, Layout, Rule};

/// The demo app's addresses with their language; the query does not count for the check.
fn addresses(lang: &str) -> Vec<String> {
    ["/", "/recipes", "/recipes/7", "/settings"]
        .iter()
        .map(|path| format!("{path}?demo=layout&lang={lang}"))
        .collect()
}

fn refs(addresses: &[String]) -> Vec<&str> {
    addresses.iter().map(String::as_str).collect()
}

/// What `assert_layout` says: empty when it passes, else the panic's lines after the first.
fn said(session: &mut Session, layout: &Layout, addresses: &[&str]) -> Vec<String> {
    let result = catch_unwind(AssertUnwindSafe(|| {
        layout::assert_layout(session, layout, addresses)
    }));
    match result {
        Ok(()) => Vec::new(),
        Err(panic) => {
            let message = panic
                .downcast_ref::<String>()
                .expect("a message of the check");
            message.lines().skip(1).map(str::to_string).collect()
        }
    }
}

#[test]
fn the_gear_the_check_looks_for_is_the_kits() {
    assert_eq!(aba_core::Icon::Gear.paths(), GEAR_PATHS);
}

#[test]
fn the_demo_app_follows_the_layout_in_both_languages() {
    let mut session = Session::new();
    // The gallery was built from this checkout.
    session.open("/flows/layout-wrong", View::phone());
    let layout = Layout::new("Cookbook");
    for lang in ["de", "en"] {
        let addresses = addresses(lang);
        layout::assert_layout(&mut session, &layout, &refs(&addresses));
    }
    session.assert_clean();
}

#[test]
fn a_view_that_hides_the_bar_needs_its_exception() {
    let mut session = Session::new();
    let address = ["/cook/7?demo=layout&lang=en"];
    let lines = said(&mut session, &Layout::new("Cookbook"), &address);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].starts_with(
            "/cook/7?demo=layout&lang=en: rule 1 \"The app uses the kit's frame\": found "
        ),
        "{lines:#?}"
    );
    assert!(lines[0].contains("390 px"), "{lines:#?}");
    let cooking = Layout::new("Cookbook").except("/cook/7", Rule::Frame, "a timer read from afar");
    layout::assert_layout(&mut session, &cooking, &address);
    // The exception on a page that does not need it is a problem.
    let stale = Layout::new("Cookbook").except("/settings", Rule::Frame, "once a board");
    let lines = said(&mut session, &stale, &["/settings?demo=layout&lang=en"]);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(lines[0].contains("not needed"), "{lines:#?}");
}

#[test]
fn a_screen_made_wrong_is_told_line_by_line() {
    let mut session = Session::new();
    let address = "/flows/layout-wrong?lang=en";
    let lines = said(&mut session, &Layout::new("Cookbook"), &[address]);
    let rules: Vec<&str> = lines
        .iter()
        .map(|line| {
            let rest = line
                .strip_prefix(&format!("{address}: rule "))
                .unwrap_or_else(|| panic!("a line of {address}: {line}"));
            rest.split(' ').next().unwrap_or("")
        })
        .collect();
    assert_eq!(rules, ["2", "3", "6", "9", "10", "10", "20"], "{lines:#?}");
    let has = |at: usize, what: &str| assert!(lines[at].contains(what), "{what}: {lines:#?}");
    has(0, "6 places in the phone's bar");
    has(0, "6 places in sight at 390 px wide");
    has(1, "no icon on \"Guests\"");
    has(2, "the last entry is \"Guests\" at /guests");
    has(3, "the app's name \"Cookbook\" as the title");
    has(4, "no back link above the title");
    has(5, "0 entries marked as current");
    has(6, "px wide at 390 px wide");
}

/// A frame that never gets ready shows its spinner and no title: said after the wait.
#[test]
fn a_screen_that_never_shows_a_title_is_told_after_the_wait() {
    let mut session = Session::new();
    let address = "/flows/app-frame-head?wait=1&lang=en";
    let lines = said(&mut session, &Layout::new("Cookbook"), &[address]);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("rule 9 ") && line.contains("no title after 20 s")),
        "{lines:#?}"
    );
}

/// The server app's own running server: the maud demo beside aba-kit's `/aba/` routes.
fn serve_maud_demo(session: &Session) -> String {
    let app = maud_pages::v0130_layout::demo_router().merge(aba_kit::theme::router());
    session.block_on(async {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("a port");
        let address = listener.local_addr().expect("an address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        format!("http://{address}")
    })
}

#[test]
fn the_server_twin_follows_the_layout_too() {
    let mut session = Session::new();
    let server = serve_maud_demo(&session);
    let layout = Layout::new("Cookbook");
    for lang in ["de", "en"] {
        let addresses: Vec<String> = ["/", "/recipes", "/recipes/7", "/settings"]
            .iter()
            .map(|path| format!("{server}{path}?lang={lang}"))
            .collect();
        layout::assert_layout(&mut session, &layout, &refs(&addresses));
    }
    // The page check alone on the same pages: the three lines of a server app's test.
    session.open_url(&format!("{server}/recipes/7?lang=en"), View::phone());
    let html: String = session.eval("document.documentElement.outerHTML");
    layout.assert_page("/recipes/7", &html);
}
