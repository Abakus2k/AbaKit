//! 0.6.0: the navigation (T69). A maud shell with seven entries, three of them behind the More
//! tab: a wide screen lists all seven, with the section heading; a 320 px phone shows four tabs
//! and More, opens the list above the bar (inside the window, every entry reachable) and marks
//! More while one of its entries is the current one. The page is served by the test's own small
//! server under the production layers (the CSP and the other security headers), so a script or
//! a style attribute would be caught as a violation.
//!
//! The Leptos twin writes the same markup (the fixtures `existing/shell-nav-*` in aba-ui's
//! markup test) and takes the same stylesheet, so this one browser test covers both.

use std::net::SocketAddr;

use aba_browser_tests::{Session, View, js_string};
use aba_kit::Language;
use aba_kit::theme::{NavItem, Shell};
use axum::{Router, extract::Request, middleware, response::Html};
use maud::{PreEscaped, html};

const MENU: &[NavItem] = &[
    NavItem::new("/", "Home"),
    NavItem::new("/bots", "Bots"),
    NavItem::new("/trades", "Trades"),
    NavItem::new("/charts", "Charts"),
    NavItem::new("/sectors", "Sectors")
        .heading("Explore")
        .in_more(),
    NavItem::new("/stocks", "Stocks")
        .in_more()
        .current_under(&["/stock"]),
    NavItem::new("/how", "How it works").in_more(),
];

const SHELL: aba_kit::theme::DenseShell = (Shell {
    app: "Planner",
    nav: &[],
    head: PreEscaped(""),
})
.menu(MENU);

/// Every path of the test's server is a page of the shell with that path as the current one.
async fn page(request: Request) -> Html<String> {
    let path = request.uri().path().to_string();
    let content = html! {
        h1 { "Page " (path) }
        p { "Some text." }
    };
    Html(
        SHELL
            .page_in(Language::English, "Page", &path, content)
            .into_string(),
    )
}

/// Starts the shell's server on the session's runtime; its address.
fn serve(s: &Session) -> SocketAddr {
    s.block_on(async {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("a free port");
        let addr = listener.local_addr().expect("an address");
        let app = Router::new()
            .merge(aba_kit::theme::router())
            .fallback(page)
            .layer(middleware::from_fn(aba_kit::http::security_headers));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        addr
    })
}

/// The texts of the navigation's links that are on screen (drawn: not `display: none`, not in a closed `details`).
fn shown(s: &Session) -> Vec<String> {
    s.eval(
        "[...document.querySelectorAll('.nav-list a.nav-link, .nav-list summary.nav-link')]\
         .filter(a => a.checkVisibility())\
         .map(a => a.textContent.trim())",
    )
}

/// Whether the element of `selector` is drawn.
fn is_shown(s: &Session, selector: &str) -> bool {
    s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); return !!e && e.checkVisibility(); }})()",
        js_string(selector)
    ))
}

#[test]
fn a_wide_screen_lists_every_entry() {
    let mut s = Session::new();
    let addr = serve(&s);
    s.open_url(&format!("http://{addr}/bots"), View::desktop().lang("en"));
    s.assert_clean();
    s.assert_no_overflow();
    // Seven entries in the side navigation, in order, and no More tab.
    assert_eq!(
        shown(&s),
        [
            "Home",
            "Bots",
            "Trades",
            "Charts",
            "Sectors",
            "Stocks",
            "How it works"
        ]
    );
    assert!(!is_shown(&s, ".nav-more"));
    // The section heading before the first of the entries that are behind More on a phone.
    assert!(is_shown(&s, ".nav-heading"));
    assert_eq!(s.text(".nav-heading"), "Explore");
    // The current entry is marked, and only one.
    assert_eq!(s.count(".nav-list a[aria-current='page']"), 1);
    assert_eq!(
        s.attr(
            ".nav-list li:not(.nav-extra) a[aria-current='page']",
            "href"
        )
        .as_deref(),
        Some("/bots")
    );
    s.screenshot("nav-wide");
    // A sub-page marks its parent: /stock/7 is the Stocks entry, an entry behind More.
    s.open_url(
        &format!("http://{addr}/stock/7"),
        View::desktop().lang("en"),
    );
    s.assert_clean();
    assert_eq!(
        s.attr(".nav-extra a[aria-current='page']", "href")
            .as_deref(),
        Some("/stocks")
    );
}

#[test]
fn a_small_phone_keeps_four_tabs_and_a_more_tab() {
    let mut s = Session::new();
    let addr = serve(&s);
    s.open_url(
        &format!("http://{addr}/bots"),
        View::small_phone().lang("en"),
    );
    s.assert_clean();
    s.assert_no_overflow();
    assert_eq!(shown(&s), ["Home", "Bots", "Trades", "Charts", "More"]);
    assert!(s.broken_words(".nav-list .nav-label").is_empty());
    assert!(!is_shown(&s, ".nav-more-list"), "closed at first");
    assert!(!is_shown(&s, ".nav-heading"), "no headings in a tab bar");
    // More is not the current tab while the current entry is another.
    assert_eq!(s.attr(".nav-more-menu > summary", "aria-current"), None);
    // Open it: the three entries stand above the bar, inside the window.
    s.click(".nav-more-menu > summary");
    s.wait_until("document.querySelector('.nav-more-menu').open", 3_000);
    assert_eq!(
        s.eval::<Vec<String>>(
            "[...document.querySelectorAll('.nav-more-list a')].map(a => a.textContent.trim())"
        ),
        ["Sectors", "Stocks", "How it works"]
    );
    let inside: bool = s.eval(
        "(() => { const l = document.querySelector('.nav-more-list').getBoundingClientRect(); \
         const bar = document.querySelector('.nav').getBoundingClientRect(); \
         return l.left >= 0 && l.right <= window.innerWidth && l.top >= 0 && l.bottom <= bar.top; })()",
    );
    assert!(inside, "the list is not inside the window above the bar");
    s.assert_no_overflow();
    s.screenshot("nav-more-open");
    // An entry in the list works; the new page marks More, as the entry it holds is current.
    s.click(".nav-more-list a[href='/how']");
    s.wait_until("location.pathname === '/how'", 5_000);
    assert_eq!(
        s.attr(".nav-more-menu > summary", "aria-current")
            .as_deref(),
        Some("true")
    );
    assert!(
        !is_shown(&s, ".nav-more-list"),
        "closed after the page loaded"
    );
    assert_eq!(
        s.attr(".nav-more-list a[aria-current='page']", "href")
            .as_deref(),
        Some("/how")
    );
    s.assert_clean();
    // The keyboard reaches More and its entries: Enter on the summary opens the list.
    s.focus(".nav-more-menu > summary");
    s.press("Enter");
    s.wait_until("document.querySelector('.nav-more-menu').open", 3_000);
}
