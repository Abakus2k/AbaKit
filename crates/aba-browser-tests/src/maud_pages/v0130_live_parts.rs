//! 0.13.0: the parts of a server page that refresh in place. `/maud/v0130-live-parts` is the
//! gallery state; `/maud/live-driven/{id}` is the page a test drives: every test takes an `id` of
//! its own and says with [`drive`] what the next answers are (values, an error, a redirect, other
//! keys, the age of the stamp). [`asked`] is when the page's script asked for it (its requests say
//! `Accept: text/html`, a person's navigation does not) and [`loads`] how often a browser loaded
//! it.

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use aba_kit::Lang;
use aba_kit::theme::{LIVE_PATH, NavLink, Shell};
use aba_kit::ui::{Disclosure, Gauge, LivePage, LivePart, LogTail, Readout, Row, Table, rows};
use axum::{
    Router,
    extract::{Path, Query},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use maud::{Markup, PreEscaped, Render, html};
use serde::Deserialize;

use super::{Ctx, Page, state};

/// What the next request for a driven page is answered with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Answer {
    /// The page.
    #[default]
    Page,
    /// 500 with the page as its body.
    Error,
    /// A redirect to `.../login`, which is a page with `.live-page` and other values.
    Redirect,
    /// The page as `text/plain`.
    Text,
    /// HTML without `.live-page`.
    NoPage,
    /// No answer for 20 s.
    Hang,
}

/// What a driven page shows and how it answers.
#[derive(Debug, Clone)]
pub struct Driven {
    pub answer: Answer,
    /// The number the values, the table and their words show.
    pub value: u32,
    /// How old the page's stamp is, in seconds.
    pub age: u64,
    /// One part more.
    pub extra: bool,
    /// The script's asks (not a navigation) get one part more.
    pub flap: bool,
    /// The `data-say` of the `values` part (`None`: none).
    pub say: Option<String>,
    /// The `data-say` of the `table` part.
    pub say_table: Option<String>,
    /// The new content of `values` carries a script of its own.
    pub scripted: bool,
    /// Two parts have one key.
    pub twice: bool,
    /// The page's `every`.
    pub every: u32,
    /// An id the new content of `values` carries, and a `span.echo-ref` named by it.
    pub echo: Option<String>,
    /// What the server has for the fields of `values`: the text, the box, the second radio and
    /// the second option of the select.
    pub note: String,
    pub ticked: bool,
    pub mode_b: bool,
    pub second: bool,
    /// What the server has for the field outside every part.
    pub search: String,
    asked: Vec<Instant>,
    loads: u32,
}

impl Default for Driven {
    fn default() -> Driven {
        Driven {
            answer: Answer::Page,
            value: 1,
            age: 0,
            extra: false,
            flap: false,
            say: None,
            say_table: None,
            scripted: false,
            twice: false,
            every: 5,
            echo: None,
            note: String::new(),
            ticked: false,
            mode_b: false,
            second: false,
            search: String::new(),
            asked: Vec::new(),
            loads: 0,
        }
    }
}

static DRIVEN: LazyLock<Mutex<BTreeMap<String, Driven>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// Changes what the page `id` answers from now on.
pub fn drive(id: &str, change: impl FnOnce(&mut Driven)) {
    change(
        DRIVEN
            .lock()
            .expect("the pages")
            .entry(id.into())
            .or_default(),
    );
}

/// When the script asked for page `id`.
pub fn asked(id: &str) -> Vec<Instant> {
    let pages = DRIVEN.lock().expect("the pages");
    pages.get(id).map(|d| d.asked.clone()).unwrap_or_default()
}

/// How often a browser loaded page `id` (not counting the script's asks).
pub fn loads(id: &str) -> u32 {
    let pages = DRIVEN.lock().expect("the pages");
    pages.get(id).map_or(0, |d| d.loads)
}

/// A script a new part's content carries: it must not run.
const BOOM_JS: &str = "window.__boom = (window.__boom || 0) + 1;\n";

#[derive(Debug, Deserialize)]
struct LangQuery {
    lang: Option<String>,
}

pub(super) fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/maud/live-driven/{id}", get(driven))
        .route("/maud/live-driven/{id}/login", get(login))
        .route("/maud/live-boom.js", get(boom))
}

async fn boom() -> Response {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        BOOM_JS,
    )
        .into_response()
}

fn now() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since.as_secs()).unwrap_or(0)
}

const SHELL: Shell = Shell {
    app: "AbaKit maud gallery",
    nav: &[NavLink {
        href: "/maud",
        label: "Pages",
    }],
    head: PreEscaped(""),
};

async fn driven(
    Path(id): Path<String>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let script = headers
        .get(header::ACCEPT)
        .is_some_and(|accept| accept == "text/html");
    let (answer, shown) = {
        let mut pages = DRIVEN.lock().expect("the pages");
        let driven = pages.entry(id.clone()).or_default();
        if script {
            driven.asked.push(Instant::now());
        } else {
            driven.loads += 1;
        }
        let mut shown = driven.clone();
        if script && driven.flap {
            shown.extra = true;
        }
        (driven.answer, shown)
    };
    // A navigation is always answered with the page.
    let answer = if script { answer } else { Answer::Page };
    let lang = query
        .lang
        .as_deref()
        .and_then(Lang::parse)
        .unwrap_or_default();
    let page = driven_page(lang, &id, &shown).into_string();
    match answer {
        Answer::Page => Html(page).into_response(),
        Answer::Error => (StatusCode::INTERNAL_SERVER_ERROR, Html(page)).into_response(),
        Answer::Redirect => Redirect::to(&format!("/maud/live-driven/{id}/login")).into_response(),
        Answer::Text => {
            ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], page).into_response()
        }
        Answer::NoPage => {
            Html("<!doctype html><p class=\"live-part\" data-live=\"values\">gone</p>")
                .into_response()
        }
        Answer::Hang => {
            tokio::time::sleep(Duration::from_secs(20)).await;
            Html(page).into_response()
        }
    }
}

/// A login page that looks like a live page with other values: only its path tells it apart.
async fn login(Path(id): Path<String>) -> Response {
    let mut other = Driven {
        value: 999,
        ..Driven::default()
    };
    drive(&id, |d| other.every = d.every);
    Html(driven_page(Lang::English, &id, &other).into_string()).into_response()
}

/// Forty lines: a page that scrolls.
fn filler() -> Markup {
    html! {
        @for n in 0..40 {
            p class="filler" { "Line " (n) " of the page." }
        }
    }
}

fn values_part(d: &Driven) -> Markup {
    let v = d.value;
    let part = LivePart::new(
        "values",
        html! {
            p id="value" { "Value " (v) }
            p id="select-me" { "Some text to select, value " (v) "." }
            button type="button" class="btn" id="inside-button" { "Press " (v) }
            p { input class="input" id="part-field" aria-label="Note" type="text" value=(d.note); }
            p {
                label { input type="checkbox" id="part-box" checked[d.ticked]; " Box" }
                // No ids: the script knows them again by their name and value.
                label { input type="radio" name="mode" value="a" checked[!d.mode_b]; " A" }
                label { input type="radio" name="mode" value="b" checked[d.mode_b]; " B" }
                select id="part-pick" aria-label="Pick" {
                    option value="1" { "One" }
                    option value="2" selected[d.second] { "Two" }
                }
            }
            (Disclosure::new("Inner fold", html! { p id="inner-text" { "Inner " (v) } }).id("inner-fold"))
            (Disclosure::new("Fold without an id", html! { p { "Plain " (v) } }))
            dialog id="dlg" { p { "A dialog, value " (v) } }
            div popover="auto" id="pop" { p { "A popover, value " (v) } }
            @if let Some(id) = &d.echo {
                span id=(id) { "Counted" }
                span class="echo-ref" role="group" aria-labelledby=(id) { "Named by it" }
            }
            @if d.scripted {
                script src="/maud/live-boom.js" {}
            }
        },
    );
    let part = match &d.say {
        Some(say) => part.say(say.as_str()),
        None => part,
    };
    part.render()
}

/// Content that never changes, with ids the kit counts itself: they differ at every rendering.
fn fixed_part(lang: Lang) -> Markup {
    LivePart::new(
        "fixed",
        html! {
            p id="fixed-p" { "Unchanged" }
            (Gauge::new(lang, "Tank", Some(40.0), 0.0, 100.0))
            (Readout::new(lang, "Pressure", Some(2.5)))
            (Table::new("Fixed numbers").column("Name").column("Value").row(["a", "1"]))
            (rows([Row::new("Plank", "2:00").meta("one set")]))
        },
    )
    .render()
}

fn table_part(lang: Lang, d: &Driven) -> Markup {
    let v = d.value;
    let mut table = Table::new("Wide numbers").id("wide-numbers").column("Name");
    for n in 1..=12 {
        table = table.column(format!("Column number {n}"));
    }
    let mut cells = vec![format!("row, value {v}")];
    cells.extend((1..=12).map(|n| format!("{n}00 000 000")));
    let table = table.row(cells);
    // A log that grows by a line with every value.
    let lines = (0..40 + v).map(|n| format!("event {n}"));
    let log = LogTail::new(lang, "Events", lines);
    let part = LivePart::new("table", html! { (table) (log) });
    let part = match &d.say_table {
        Some(say) => part.say(say.as_str()),
        None => part,
    };
    part.render()
}

fn driven_page(lang: Lang, id: &str, d: &Driven) -> Markup {
    let stamp = now() - i64::try_from(d.age).unwrap_or(0);
    let content = html! {
        div class="page-head" { h1 { "Live parts " (id) } }
        (LivePage::new(lang, stamp).every(d.every).stale_after(120))
        p id="after" { "After the line." }
        (Disclosure::new("Outside fold", html! { p { "Outside, value " (d.value) } }).id("outer-fold"))
        p id="outside" { "Outside " (d.value) }
        p { input class="input" id="outside-field" aria-label="Search" type="text" value=(d.search); }
        (values_part(d))
        (fixed_part(lang))
        (table_part(lang, d))
        @if d.extra {
            (LivePart::new("extra", html! { p id="extra" { "One part more, " (d.value) } }))
        }
        @if d.twice {
            (LivePart::new("fixed", html! { p { "The same key again" } }))
        }
        (filler())
        script src=(LIVE_PATH) defer {}
    };
    SHELL.page_in(lang, "Live parts", "/maud", content)
}

pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0130-live-parts",
    title: "Parts that refresh in place",
    about: "LivePage and LivePart with /aba/aba-live.js.",
    body: live_page,
}];

fn live_page(ctx: &Ctx) -> Markup {
    let fresh = now();
    html! {
        (state("maud-live", html! {
            (LivePage::new(ctx.lang, fresh))
            (LivePart::new("checks", html! { p { "3 of 12 checks fail" } }).say("3 of 12 checks fail"))
            (LivePart::new("host", html! { p { "Load 0.4" } }))
        }))
        script src=(LIVE_PATH) defer {}
    }
}
