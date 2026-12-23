//! The layout check in a browser (docs/layout.md): [`assert_layout`] opens each address at a
//! phone's and a desktop's size, runs the page check of `aba_contract::layout` on the document as
//! it stands, and looks at what only a browser knows.
//!
//! ```rust,ignore
//! use aba_browser_tests::{Session, layout};
//! use aba_contract::layout::{Layout, Rule};
//!
//! let layout = Layout::new("Pantry").except("/live", Rule::Frame, "a board on the wall");
//! let mut session = Session::app("web/dist");
//! layout::assert_layout(&mut session, &layout, &["/", "/recipes", "/recipes/7", "/settings"]);
//! ```

use aba_contract::layout::{Layout, Rule, Seen};
use serde::Deserialize;

use crate::{Session, View};

/// The two sizes every address is looked at in.
const PHONE: View = View::phone().height(844);
const DESKTOP: View = View::desktop();

/// How long a screen may take to show a title.
const TITLE_MS: u64 = 20_000;

/// The smallest a press target may be.
const TARGET: f64 = 44.0;

/// Whether the screen has a title to read yet (a client app fills it when its bundle has run).
const HAS_TITLE: &str =
    "[...document.querySelectorAll('main h1')].some(h => h.textContent.trim() !== '')";

/// What the browser says about the frame, the title and the back link. A box that is not shown
/// (`display: none`, or a screen reader's 1 px) is `null`.
const FACTS: &str = r#"(() => {
  const box = e => {
    if (!e) return null;
    const r = e.getBoundingClientRect(), s = getComputedStyle(e);
    if (r.width <= 1 || r.height <= 1 || s.visibility === "hidden") return null;
    return { x: r.left, y: r.top, w: r.width, h: r.height };
  };
  const d = document.documentElement;
  window.scrollTo(0, 0);
  const list = document.querySelector("ul.nav-list");
  const nav = list && list.closest("nav");
  const places = list ? [...list.children]
    .filter(li => !li.matches(".nav-sep, .nav-section"))
    .map(li => li.querySelector(":scope > a.nav-link, :scope > details > summary.nav-link"))
    .map(box).filter(b => b !== null).map(b => b.h) : [];
  return {
    width: innerWidth,
    height: innerHeight,
    scrollWidth: d.scrollWidth,
    clientWidth: d.clientWidth,
    nav: box(nav),
    places,
    title: box(document.querySelector("main h1")),
    back: box(document.querySelector("main a.page-head-back")),
    backThere: document.querySelector("main a.page-head-back") !== null,
  };
})()"#;

#[derive(Debug, Deserialize)]
struct Area {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Facts {
    width: f64,
    height: f64,
    scroll_width: f64,
    client_width: f64,
    nav: Option<Area>,
    places: Vec<f64>,
    title: Option<Area>,
    back: Option<Area>,
    back_there: bool,
}

/// What the browser adds to the page check, for the size `phone` or desktop.
fn look(facts: &Facts, view: View, seen: &mut Seen) {
    // The window's own width: a page that overflows makes a phone's layout viewport wider.
    let phone = view.width == PHONE.width;
    let at = format!("{} px wide", view.width);
    seen.applied(Rule::Frame);
    match &facts.nav {
        None => seen.add(
            Rule::Frame,
            format!("no navigation in sight at {at}"),
            "the kit's Shell or AppFrame (except the rule for a view that hides the bar)",
        ),
        Some(nav) if phone => {
            let bottom = (nav.y + nav.h - facts.height).abs() <= 1.5;
            let across = nav.w >= facts.width - 1.5 && nav.h < facts.height / 2.0;
            if !(bottom && across) {
                seen.add(
                    Rule::Frame,
                    format!("the navigation is not a bar at the bottom at {at}"),
                    "the kit's Shell or AppFrame",
                );
            }
        }
        Some(nav) => {
            let left = nav.x <= 1.5;
            let side = nav.x + nav.w <= facts.width / 2.0 && nav.h >= facts.height / 2.0;
            if !(left && side) {
                seen.add(
                    Rule::Frame,
                    format!("the navigation is not a list at the left at {at}"),
                    "the kit's Shell or AppFrame",
                );
            }
        }
    }
    if phone && !facts.places.is_empty() {
        seen.applied(Rule::Places);
        if facts.places.len() > 5 {
            seen.add(
                Rule::Places,
                format!("{} places in sight at {at}", facts.places.len()),
                "nav=five_places(links) (a server page: .menu(&NAV).five_places())",
            );
        }
        if let Some(low) = facts.places.iter().find(|h| **h < TARGET - 0.5) {
            seen.add(
                Rule::Places,
                format!("a place {low} px high at {at}"),
                format!("targets of at least {TARGET} px (no rule of the app on .nav-link)"),
            );
        }
    }
    seen.applied(Rule::VisibleTitle);
    match &facts.title {
        None => seen.add(
            Rule::VisibleTitle,
            format!("no title in sight at {at}"),
            "a shown h1 with the screen's name",
        ),
        Some(title) if title.y < 0.0 || title.y > facts.height / 2.0 => seen.add(
            Rule::VisibleTitle,
            format!("the title {} px down at {at}", title.y.round()),
            "the title at the top of the screen",
        ),
        Some(_) => {}
    }
    if facts.back_there {
        seen.applied(Rule::Back);
        match (&facts.back, &facts.title) {
            (None, _) => seen.add(
                Rule::Back,
                format!("a back link that is not shown at {at}"),
                "PageHead's own back link",
            ),
            (Some(back), title) => {
                if back.h < TARGET - 0.5 {
                    seen.add(
                        Rule::Back,
                        format!("a back link {} px high at {at}", back.h.round()),
                        format!("a press target of at least {TARGET} px"),
                    );
                }
                // The link's box may reach into the title's by its own negative margin.
                if title
                    .as_ref()
                    .is_some_and(|t| back.y + back.h / 2.0 > t.y + 1.0)
                {
                    seen.add(
                        Rule::Back,
                        format!("the back link not above the title at {at}"),
                        "PageHead, which writes it above",
                    );
                }
            }
        }
    }
    seen.applied(Rule::Width);
    if facts.scroll_width > facts.client_width {
        seen.add(
            Rule::Width,
            format!("a page {} px wide at {at}", facts.scroll_width.round()),
            "content that wraps or scrolls inside its own box",
        );
    }
}

/// Whether the screen showed a title within [`TITLE_MS`].
fn wait_for_title(session: &Session) -> bool {
    let until = std::time::Instant::now() + std::time::Duration::from_millis(TITLE_MS);
    loop {
        if session.eval::<bool>(HAS_TITLE) {
            return true;
        }
        if std::time::Instant::now() > until {
            return false;
        }
        session.sleep_ms(50);
    }
}

/// Panics unless every address follows the layout: at 390 x 844 and at 1280 x 800 each is opened
/// (a path on the session's own server, no query added; an address that begins with `http` as it
/// stands, a server app's own running server), waits up to 20 s for an `h1` in `main` and is read
/// by the page check and by the browser. One report for all addresses and both sizes, one line per
/// problem, then one panic. `except(path, Rule::Frame, reason)` allows a view that hides the
/// bar.
#[track_caller]
pub fn assert_layout(session: &mut Session, layout: &Layout, addresses: &[&str]) {
    let lines = problems(session, layout, addresses);
    assert!(
        lines.is_empty(),
        "the layout check found {} problem(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

/// What [`assert_layout`] would say: the report's lines, empty when every address follows the
/// layout.
pub fn problems(session: &mut Session, layout: &Layout, addresses: &[&str]) -> Vec<String> {
    let mut lines = Vec::new();
    for address in addresses {
        let url = if address.starts_with("http") {
            (*address).to_string()
        } else {
            session.url(address)
        };
        let mut seen = Seen::default();
        for view in [PHONE, DESKTOP] {
            session.open_url(&url, view);
            if !wait_for_title(session) {
                seen.add(
                    Rule::VisibleTitle,
                    format!("no title after {} s", TITLE_MS / 1000),
                    "a shown h1 with the screen's name",
                );
            }
            // Two frames: the layout is what the person sees.
            session.eval::<bool>(
                "new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))",
            );
            let html: String = session.eval("document.documentElement.outerHTML");
            seen.join(layout.read_page(address, &html));
            let facts: Facts = session.eval(FACTS);
            look(&facts, view, &mut seen);
        }
        lines.extend(layout.judge(address, &seen));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: f64, y: f64, w: f64, h: f64) -> Area {
        Area { x, y, w, h }
    }

    /// A screen that follows every rule, at the size `view`.
    fn right(view: View) -> Facts {
        let phone = view.width == PHONE.width;
        let (width, height) = if phone {
            (390.0, 844.0)
        } else {
            (1280.0, 800.0)
        };
        Facts {
            width,
            height,
            scroll_width: width,
            client_width: width,
            nav: Some(if phone {
                area(0.0, 780.0, 390.0, 64.0)
            } else {
                area(0.0, 0.0, 232.0, 800.0)
            }),
            places: vec![56.0; 5],
            title: Some(area(16.0, 60.0, 200.0, 44.0)),
            back: Some(area(8.0, 20.0, 120.0, 44.0)),
            back_there: true,
        }
    }

    /// The rules the look finds against the right screen with `wrong` done to it.
    fn found(view: View, wrong: impl FnOnce(&mut Facts)) -> Vec<Rule> {
        let mut facts = right(view);
        wrong(&mut facts);
        let mut seen = Seen::default();
        look(&facts, view, &mut seen);
        seen.findings().iter().map(|f| f.rule).collect()
    }

    #[test]
    fn a_right_screen_has_no_finding() {
        for view in [PHONE, DESKTOP] {
            assert_eq!(found(view, |_| {}), []);
            assert_eq!(found(view, |f| (f.back, f.back_there) = (None, false)), []);
        }
    }

    #[test]
    fn each_wrong_fact_is_one_finding_of_its_rule() {
        let frame = [Rule::Frame];
        for view in [PHONE, DESKTOP] {
            assert_eq!(found(view, |f| f.nav = None), frame);
        }
        // The bar: not at the bottom, not across.
        assert_eq!(
            found(PHONE, |f| f.nav = Some(area(0.0, 0.0, 390.0, 64.0))),
            frame
        );
        assert_eq!(
            found(PHONE, |f| f.nav = Some(area(0.0, 780.0, 200.0, 64.0))),
            frame
        );
        // The list: not at the left, not a list.
        assert_eq!(
            found(DESKTOP, |f| f.nav = Some(area(1048.0, 0.0, 232.0, 800.0))),
            frame
        );
        assert_eq!(
            found(DESKTOP, |f| f.nav = Some(area(0.0, 0.0, 1280.0, 64.0))),
            frame
        );
        assert_eq!(found(PHONE, |f| f.places = vec![56.0; 6]), [Rule::Places]);
        assert_eq!(found(PHONE, |f| f.places[2] = 40.0), [Rule::Places]);
        for view in [PHONE, DESKTOP] {
            let title = [Rule::VisibleTitle];
            let back = [Rule::Back];
            // Without a title there is nothing for the back link to stand above.
            assert_eq!(found(view, |f| f.title = None), title);
            assert_eq!(
                found(view, |f| f.title = Some(area(16.0, 600.0, 200.0, 44.0))),
                title
            );
            assert_eq!(
                found(view, |f| f.title = Some(area(16.0, -60.0, 200.0, 44.0))),
                [Rule::VisibleTitle, Rule::Back]
            );
            assert_eq!(found(view, |f| f.back = None), back);
            assert_eq!(
                found(view, |f| f.back = Some(area(8.0, 20.0, 120.0, 30.0))),
                back
            );
            assert_eq!(
                found(view, |f| f.back = Some(area(8.0, 70.0, 120.0, 44.0))),
                back
            );
            assert_eq!(found(view, |f| f.scroll_width += 40.0), [Rule::Width]);
        }
    }
}
