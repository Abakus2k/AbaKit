//! The maud twins' gallery (more pages in src/maud_pages/<key>.rs): every twin of `aba_kit::ui` in its states, on
//! pages rendered by aba-kit's maud `Shell`, served by the test server under the production CSP
//! (the same server as the Leptos gallery), so tests/w4_maud.rs tests them as the Leptos pages
//! are tested. Paths start with `/maud`: `/maud` lists the pages, `/maud/<slug>` is one page.
//! A state is a `<section class="gallery-state" data-state="<name>">`, as in the Leptos gallery.
//!
//! The query is the gallery's: `?lang=de|en` (German without it), `?scheme=` and `?palette=`. The
//! pages are rendered as an app renders them with `Shell::page_themed`: the person's theme (the
//! `aba_theme` cookie) on `<html>`, with the query's scheme and palette over it, so a test opens
//! any palette and scheme, and a choice posted to `/aba/theme` shows on the page it comes back
//! to. The two form pages also answer a POST (`/maud/forms`,
//! `/maud/choices`) with the page again and the posted values listed, so a form works end to end
//! without a script: the server validates the title and answers the field's error.
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/toast` | the CSS-only flash toast |
//! | `/maud/side-view` | the 0.11.0 side view |
//! | `/maud/data-texts` | 0.11.0 meter texts, the empty table, Markdown table options |
//! | `/maud/feedback` | spinner, error box, notice, empty state |
//! | `/maud/messages` | the message pages |
//! | `/maud/progress` | progress bar, meter |
//! | `/maud/blocks` | card head, row list, tiles, badge, static chips, disclosure, buttons, one-button forms |
//! | `/maud/forms` | the field rows in a real form |
//! | `/maud/choices` | the chips that act, the radio group, the shown rating, in a real form |
//! | `/maud/table` | the table, wide and narrow |
//! | `/maud/theme` | the theme picker |
//! | `/maud/charts-line`, `charts-bars`, `charts-small` | the 0.6.0 charts (src/maud_pages/charts.rs) |
//! | `/maud/data-stats`, `data-values`, `data-controls`, `data-tables`, `data-days` | the 0.6.0 data widgets (same file) |
//! | `/maud/v090-tiles` | the 0.9.0 avatars, cards with a cover, key and value list, row end icon (src/maud_pages/v090_tiles.rs) |
//! | `/maud/live` | the 0.10.0 live displays (src/maud_pages/live.rs) |
//! | `/maud/fixed-answers` | the 0.12.0 table with widths and the lights for an answer (src/maud_pages/v0120_fixed.rs) |
//! | `/maud/live-charts` | the 0.10.0 live chart, ground track and bearing pointer (src/maud_pages/live_charts.rs) |
//! | `/maud/tools` | the 0.10.0 map tiles, QR code, log and check list (src/maud_pages/tools.rs) |
//! | `/maud/v0110-track` | the 0.11.0 ground track with areas, dots and moving marks (src/maud_pages/v0110_track.rs) |
//! | `/maud/v0110-hold` | the 0.11.0 huge and practice buttons (src/maud_pages/v0110_hold.rs) |
//! | `/maud/v0110-pictures` | the 0.11.0 upright covers (src/maud_pages/v0110_pictures.rs) |
//! | `/maud/v0110-buttons` | the 0.11.0 count badge, link face, disabled link button and menu choices (src/maud_pages/v0110_buttons.rs) |
//! | `/maud/v0120-words` | `widest_of` of badge and button, a QR code of a fixed size (src/maud_pages/v0120_words.rs) |
//! | `/maud/v0130-head` | the head of a screen (src/maud_pages/v0130_head.rs) |
//! | `/maud/v090-chips`, `v090-more*`, `v090-pager-1` to `-5` | the 0.9.0 chips with icons, the end-of-list link and the pager (src/maud_pages/v090_maud.rs) |
//! | `/maud/v0130-nav` | the 0.13.0 navigation, a page with its own shell (src/maud_pages/v0130_nav.rs) |
//! | `/maud/v0130-live-parts`, `/maud/live-driven/{id}` | the 0.13.0 parts of a page that refresh in place with `/aba/aba-live.js` (src/maud_pages/v0130_live_parts.rs) |
//! | `/maud/v0120-press` | the 0.12.0 readouts that are links, in every size and state, and that keep the room of words and units (src/maud_pages/v0120_press.rs) |
//! | `/maud/status-rows` | the 0.13.0 linked and bare lamps and texts of a fixed number of lines (src/maud_pages/v0130_rows.rs) |
//! | `/maud/v0130-uilog-names` | buttons with a name for the usage log (src/maud_pages/v0130_uilog_names.rs) |
//!
//! Two more switches belong to the 0.6.0 pages: `?density=compact` writes the data apps' compact
//! density on `<html>`, and `?script=off` leaves `/aba/aba-chart.js` out of the head.

use aba_kit::Lang;
use aba_kit::theme::{Density, Look, NavLink, Shell, ThemeChoice, ThemeCookie};
use aba_kit::ui::{
    BadgeKind, Button, ChoiceChip, EmptyState, ErrorBox, Field, Icon, IconButton, LinkChip,
    MessageKind, MessagePage, Meter, Notice, NoticeKind, Palette, ProgressBar, RadioGroup, Row,
    Scheme, Table, Tile, Toast, badge, button_form, card_head, card_head_level, check_chips, chips,
    disclosure, error_box, link_chips, radio_chips, rows, spinner, spinner_text, stars, texts,
    theme_picker, theme_picker_with, tiles, toasts,
};
use axum::{
    Form, Router,
    extract::{Path, Query},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use maud::{Markup, PreEscaped, Render, html};
use serde::Deserialize;

/// The maud gallery's shell.
const SHELL: Shell = Shell {
    app: "AbaKit maud gallery",
    nav: &[NavLink {
        href: "/maud",
        label: "Pages",
    }],
    head: PreEscaped(r#"<link rel="stylesheet" href="/maud/gallery.css">"#),
};

/// The gallery's own look: a frame around each state. Tokens only.
const GALLERY_CSS: &str = "\
.gallery-state {
  margin: 0 0 20px;
  padding: 12px;
  border: 1px dashed var(--border);
  border-radius: 8px;
}
.gallery-state > .state-name {
  margin: 0 0 8px;
  color: var(--muted);
  font: 0.75rem ui-monospace, monospace;
}
.gallery-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.gallery-squeeze {
  display: flex;
  align-items: flex-start;
  gap: 8px;
}
.gallery-box-wide {
  height: 300px;
}
";

/// `?lang=de|en&scheme=&palette=` (as the Leptos gallery), and for the 0.6.0 pages
/// (`maud_pages/charts.rs`) `density=compact` (the data apps' `Shell::density`) and `script=off`
/// (no `/aba/aba-chart.js`: a chart as it is without the script).
#[derive(Debug, Deserialize)]
pub struct PageQuery {
    lang: Option<String>,
    scheme: Option<String>,
    palette: Option<String>,
    density: Option<String>,
    script: Option<String>,
}

impl PageQuery {
    /// The shell this request's pages are written in: the gallery's, with the chart script
    /// (`/aba/aba-chart.js`, which does nothing on a page without a chart) unless the query
    /// leaves it out.
    fn shell(&self) -> Shell<'static> {
        if self.script.as_deref() == Some("off") {
            SHELL
        } else {
            Shell {
                head: PreEscaped(concat!(
                    r#"<link rel="stylesheet" href="/maud/gallery.css">"#,
                    r#"<script src="/aba/aba-chart.js" defer></script>"#
                )),
                ..SHELL
            }
        }
    }

    /// Whether the page is written in the compact density (`?density=compact`).
    fn compact(&self) -> bool {
        self.density.as_deref() == Some("compact")
    }

    pub fn lang(&self) -> Lang {
        self.lang
            .as_deref()
            .and_then(Lang::parse)
            .unwrap_or_default()
    }

    /// The look the page shows: the query's scheme and palette over the person's choice (the
    /// cookie), the kit's default for what neither names.
    fn look(&self, theme: ThemeCookie) -> Look {
        let query = ThemeChoice {
            scheme: self.scheme.as_deref().and_then(Scheme::parse),
            palette: self.palette.as_deref().and_then(Palette::parse),
        };
        theme.0.merged(query).look(Look::default())
    }
}

/// What a page body knows: the language, the look it shows and what was posted.
struct Ctx {
    lang: Lang,
    look: Look,
    path: String,
    posted: Option<Vec<(String, String)>>,
}

impl Ctx {
    /// The first posted value of `name`.
    fn posted(&self, name: &str) -> Option<&str> {
        self.posted
            .as_ref()?
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// One page of the gallery.
struct Page {
    slug: &'static str,
    title: &'static str,
    about: &'static str,
    body: fn(&Ctx) -> Markup,
}

const PAGES: &[Page] = &[
    Page {
        slug: "toast",
        title: "Flash toast",
        about: "A toast after a form post: it hides itself by CSS, and waits while it is hovered or focused.",
        body: toast_page,
    },
    Page {
        slug: "feedback",
        title: "Feedback",
        about: "Spinner, error box, notice, empty state.",
        body: feedback_page,
    },
    Page {
        slug: "messages",
        title: "Message pages",
        about: "Not found, a fault, no access.",
        body: messages_page,
    },
    Page {
        slug: "progress",
        title: "Progress and meter",
        about: "The native elements, labelled.",
        body: progress_page,
    },
    Page {
        slug: "blocks",
        title: "Blocks",
        about: "Card head, rows, tiles, badges, chips, disclosure, buttons.",
        body: blocks_page,
    },
    Page {
        slug: "forms",
        title: "Field rows",
        about: "Text, number, select, textarea, checkbox and switch in a form that posts to the server.",
        body: forms_page,
    },
    Page {
        slug: "choices",
        title: "Choices",
        about: "Chips that act, a radio group and the rating that only shows, in a form.",
        body: choices_page,
    },
    Page {
        slug: "table",
        title: "Table",
        about: "A table inside its scrolling, focusable frame.",
        body: table_page,
    },
    Page {
        slug: "theme",
        title: "Theme picker",
        about: "The scheme and the palette as buttons that post to /aba/theme.",
        body: theme_page,
    },
];

// The pages of 0.5.0 are in their own modules (src/maud_pages/<key>.rs), whose `PAGES` follow the ones above.
mod blocks;
mod choice;
mod fields;
mod flows;
// The 0.5.2 fixes' pages.
mod patch;
// The 0.6.0 chart family and data widgets.
mod charts;
// The 0.7.0 values that show.
mod shown;
// The 0.7.0 floating button and dock.
mod dock;
// The 0.7.0 number field with a step and a range.
mod numbers;
// The 0.9.0 buttons that open something, the icon link, the file picker and the action menu.
mod menu;
// The 0.9.0 avatars, cards with a cover, key and value list and a row's end icon.
mod v090_tiles;
// The 0.9.0 maud twins of the browse widgets: chips with icons, the end-of-list link, the pager.
mod v090_maud;
// The 0.9.0 colour field, the text field with a hidden label and the radio option with a control.
mod v090_fields;
// The 0.10.0 live displays.
mod live;
// The 0.10.0 live chart, ground track and bearing pointer.
mod live_charts;
mod tools;
// The 0.11.0 ground track: areas, dots, moving marks.
mod v0110_sideview;
mod v0110_track;
// The 0.11.0 problem step, large bearing pointer and big notice.
mod v0110_live;
// The 0.11.0 huge and practice buttons.
mod v0110_hold;
// The 0.11.0 row body, disclosure line, cards, Stat link, colour key and field pair.
mod v0110_rows;
// The 0.11.0 upright covers.
mod v0110_pictures;
// The 0.11.0 count badge, link face, disabled link and menu choices.
mod v0110_buttons;
// The 0.11.0 data twins: meter texts, the empty table, Markdown table options.
mod v0110_data;
// The 0.12.0 notice over the page.
mod v0120_over;
// The 0.12.0 readouts that are links and that keep the room of words and units.
mod v0120_press;
// The 0.12.0 table with widths and the lights for an answer.
mod v0120_fixed;
// The kept size of words and the QR code of a fixed size.
mod v0120_words;
// The 0.13.0 navigation: settings and five places, a page with a shell of its own.
mod v0130_nav;
// The 0.13.0 parts of a page that refresh in place, and the page their test drives.
pub mod v0130_live_parts;
// The 0.13.0 head of a screen.
mod v0130_head;
// The 0.13.0 layout check's demo app, a server's.
pub mod v0130_layout;
// The 0.13.0 rows of a status list: lamps as links and in folds, texts of fixed lines.
mod v0130_rows;
// The 0.13.0 buttons with a name for the usage log.
mod v0130_uilog_names;
// The 0.13.0 usage log on server pages.
mod v0130_uilog_maud;

/// Every page: the ones above, then those of 0.5.0, then 0.5.2's, then 0.6.0's.
fn all_pages() -> impl Iterator<Item = &'static Page> {
    PAGES
        .iter()
        .chain(fields::PAGES)
        .chain(choice::PAGES)
        .chain(blocks::PAGES)
        .chain(flows::PAGES)
        .chain(patch::PAGES)
        .chain(charts::PAGES)
        .chain(shown::PAGES)
        .chain(dock::PAGES)
        .chain(numbers::PAGES)
        .chain(menu::PAGES)
        .chain(v090_tiles::PAGES)
        .chain(v090_maud::PAGES)
        .chain(v090_fields::PAGES)
        .chain(live::PAGES)
        .chain(live_charts::PAGES)
        .chain(tools::PAGES)
        .chain(v0110_track::PAGES)
        .chain(v0110_sideview::PAGES)
        .chain(v0110_live::PAGES)
        .chain(v0110_hold::PAGES)
        .chain(v0110_rows::PAGES)
        .chain(v0110_pictures::PAGES)
        .chain(v0110_buttons::PAGES)
        .chain(v0110_data::PAGES)
        .chain(v0120_over::PAGES)
        .chain(v0120_press::PAGES)
        .chain(v0120_fixed::PAGES)
        .chain(v0120_words::PAGES)
        .chain(v0130_live_parts::PAGES)
        .chain(v0130_head::PAGES)
        .chain(v0130_rows::PAGES)
        .chain(v0130_uilog_names::PAGES)
        .chain(v0130_uilog_maud::PAGES)
}

/// The routes of the maud gallery (absolute paths, merged into the test server).
pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/maud", get(index))
        .route("/maud/gallery.css", get(gallery_css))
        .merge(v0130_live_parts::router())
        .route("/maud/{slug}", get(page).post(post_page))
        .merge(v0130_nav::router())
        .merge(v0130_uilog_maud::router())
}

async fn gallery_css() -> Response {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        GALLERY_CSS,
    )
        .into_response()
}

async fn index(Query(query): Query<PageQuery>, theme: ThemeCookie) -> Markup {
    let lang = query.lang();
    let suffix = match &query.lang {
        Some(code) => format!("?lang={code}"),
        None => String::new(),
    };
    let links: Vec<(String, &Page)> = all_pages()
        .map(|page| (format!("/maud/{}{suffix}", page.slug), page))
        .collect();
    SHELL.page_themed(
        lang,
        query.look(theme),
        "Maud twins",
        "/maud",
        html! {
            div class="page-head" {
                h1 { "Maud twins" }
                p class="sub" { "Every twin of aba_kit::ui in its states, as a server renders it." }
            }
            (tiles(links.iter().map(|(href, page)| Tile::link(page.title, href.as_str()).about(page.about))))
        },
    )
}

fn render_page(
    page: &Page,
    query: &PageQuery,
    theme: ThemeCookie,
    posted: Option<Vec<(String, String)>>,
) -> Markup {
    let path = format!("/maud/{}", page.slug);
    let ctx = Ctx {
        lang: query.lang(),
        look: query.look(theme),
        path: path.clone(),
        posted,
    };
    let content = html! {
        div class="page-head" {
            h1 { (page.title) }
            p class="sub" { (page.about) }
        }
        (page.body(&ctx))
        // What the form sent, so a test (and a person) sees the round trip.
        @if let Some(fields) = &ctx.posted {
            (state("posted", html! {
                (rows(fields.iter().map(|(name, value)| Row::new(name.as_str(), value.as_str()))))
            }))
        }
    };
    let shell = query.shell();
    if query.compact() {
        shell
            .density(Density::Compact)
            .page_themed(ctx.lang, ctx.look, page.title, &path, content)
    } else {
        shell.page_themed(ctx.lang, ctx.look, page.title, &path, content)
    }
}

impl Page {
    fn body(&self, ctx: &Ctx) -> Markup {
        (self.body)(ctx)
    }
}

async fn page(
    Path(slug): Path<String>,
    Query(query): Query<PageQuery>,
    theme: ThemeCookie,
) -> Response {
    match all_pages().find(|page| page.slug == slug) {
        Some(page) => render_page(page, &query, theme, None).into_response(),
        None => not_found(&query, theme),
    }
}

async fn post_page(
    Path(slug): Path<String>,
    Query(query): Query<PageQuery>,
    theme: ThemeCookie,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    match all_pages().find(|page| page.slug == slug) {
        Some(page) => render_page(page, &query, theme, Some(fields)).into_response(),
        None => not_found(&query, theme),
    }
}

/// An unknown slug: the message page twin, with the 404 it asks for.
fn not_found(query: &PageQuery, theme: ThemeCookie) -> Response {
    let lang = query.lang();
    let page = SHELL.page_themed(
        lang,
        query.look(theme),
        "Not found",
        "/maud",
        html! { (MessagePage::new(lang, MessageKind::NotFound).home("/maud", "To the gallery")) },
    );
    (StatusCode::NOT_FOUND, page).into_response()
}

/// A state of a twin: a frame with its name, found by tests with `[data-state='<name>']`.
fn state(name: &str, content: Markup) -> Markup {
    html! {
        section class="gallery-state" data-state=(name) {
            p class="state-name" { (name) }
            (content)
        }
    }
}

// ---- the pages ------------------------------------------------------------------------------

fn toast_page(_: &Ctx) -> Markup {
    let undo = html! { "Moved to the end. " a href="/maud/toast#undone" { "Undo" } };
    html! {
        (state("toast-flash", html! {
            p { "These toasts float above the navigation and hide themselves: the first after 6 s, the error after 12 s. Hover a toast, or focus its link, and its timer waits." }
            (toasts(&[
                Toast::info(undo),
                Toast::error("Not saved.").details(["Name is empty."]),
            ]))
        }))
    }
}

fn feedback_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let retry_again = ErrorBox::new("The list could not be loaded.")
        .details(["The server did not answer.", "Check the connection."])
        .retry(lang, "/maud/feedback")
        .extra(html! { a class="btn ghost" href="/maud" { span { "Back to the gallery" } } });
    html! {
        (state("spinner", spinner(lang)))
        (state("spinner-own-text", spinner_text("Saving the list …")))
        (state("error-box", error_box("Not saved.")))
        (state("error-box-details-retry", retry_again.render()))
        (state("notice-kinds", html! {
            (Notice::new(NoticeKind::Info, "Your changes are saved on the server."))
            (Notice::new(NoticeKind::Ok, "Backup finished."))
            (Notice::new(NoticeKind::Warn, "Changes are kept on this device.")
                .title("Offline copy")
                .actions(Button::new("Reload").href("/maud/feedback").render()))
            (Notice::new(NoticeKind::Error, "Not saved: the list is full."))
        }))
        (state("notice-announced", html! {
            (Notice::new(NoticeKind::Error, "Not saved.").announced())
            (Notice::new(NoticeKind::Ok, "Saved.").announced())
        }))
        (state("empty-state", EmptyState::new("No recipes yet")
            .icon(Icon::Book)
            .text("Add the first one with the plus.")
            .action(Button::new("Add a recipe").primary().icon(Icon::Plus).href("/maud/forms").render())
            .render()))
        (state("empty-state-title-only", EmptyState::new("Nothing here yet").render()))
    }
}

fn messages_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("message-not-found", MessagePage::new(lang, MessageKind::NotFound).render()))
        (state("message-fault", MessagePage::new(lang, MessageKind::Fault).render()))
        (state("message-no-access", MessagePage::new(lang, MessageKind::NoAccess).render()))
        (state("message-own-words", MessagePage::new(lang, MessageKind::NoAccess)
            .title("Members only")
            .text("Sign in with the account you were given, then open this page again.")
            .home("/maud", "To the sign-in page")
            .render()))
    }
}

fn progress_page(_: &Ctx) -> Markup {
    html! {
        (state("progress", html! {
            (ProgressBar::new("Upload").value(30.0, 100.0).text("30 %"))
            (ProgressBar::new("Milestones done").value(2.0, 5.0).text("2 of 5"))
            (ProgressBar::new("Finished").value(100.0, 100.0).text("100 %"))
            (ProgressBar::new("Not started").value(0.0, 100.0).text("0 %"))
        }))
        (state("progress-indeterminate", ProgressBar::new("Syncing").render()))
        (state("progress-long-label", ProgressBar::new("A very long label that has to wrap inside a phone's width without making the page wider than the screen: Supercalifragilisticexpialidocious_and_more")
            .value(60.0, 100.0)
            .text("60 %")
            .render()))
        (state("meter", html! {
            (Meter::new("Protein", 62.0, 0.0, 120.0).low(40.0).high(100.0).optimum(80.0).text("62 g"))
            (Meter::new("Sugar", 95.0, 0.0, 100.0).low(30.0).high(60.0).optimum(10.0).text("95 g"))
            (Meter::new("Water", 1.5, 0.0, 3.0).text("1,5 l"))
        }))
    }
}

fn blocks_page(ctx: &Ctx) -> Markup {
    // The forms post back to this page in the same language.
    let back = format!("/maud/blocks?lang={}", ctx.lang.code());
    let kinds = [
        (BadgeKind::Neutral, None, "New"),
        (BadgeKind::Ok, Some(Icon::Check), "Done"),
        (BadgeKind::Warn, Some(Icon::Warning), "Late"),
        (BadgeKind::Danger, None, "Failed"),
        (BadgeKind::Info, None, "Draft"),
    ];
    html! {
        (state("card-head", html! {
            div class="card" {
                (card_head("Today", html! { a href="/maud/blocks" { "All" } }))
                p { "Three tasks are due." }
            }
            div class="card" {
                (card_head("A heading that is long enough to wrap onto a second line on a small phone", badge(BadgeKind::Neutral, None, "Day 3 of 12")))
                p { "The heading wraps, the badge keeps its width." }
            }
            div class="card" {
                (card_head_level(3, "Details", html! {}))
                p { "A card under a section heading uses h3." }
            }
        }))
        (state("row-list", html! {
            div class="card" {
                (rows([
                    Row::new("Push-ups", "45").meta("3 sets"),
                    Row::new("Plank", "2:00"),
                    Row::new("A long exercise name that wraps next to its number on a narrow screen", "1 234,5").meta("Supercalifragilisticexpialidocious_note"),
                ]))
            }
        }))
        (state("tiles", tiles([
            Tile::link("Day", "/maud/blocks").about("Tasks and goals"),
            Tile::link("Workout", "/maud/blocks").about("Plans and sessions"),
            Tile::planned("Books").about("Planned"),
        ])))
        (state("badges", html! {
            div class="badges" {
                @for (kind, icon, text) in kinds { (badge(kind, icon, text)) }
            }
        }))
        (state("chips-static", chips(["Basil", "Thyme", "A rather long tag that wraps inside its line"])))
        (state("disclosure", html! {
            (disclosure("Nutrition", false, html! { p { "Per serving." } }))
            (disclosure("Method (open)", true, html! { p { "Stir for ten minutes." } }))
        }))
        (state("buttons", html! {
            div class="gallery-row" {
                (Button::new("Cancel"))
                (Button::new("Save").primary().icon(Icon::Check))
                (Button::new("Delete").danger().icon(Icon::Trash))
                (Button::new("All recipes").ghost().href("/maud/blocks"))
                (Button::new("Remove").danger_text())
                (Button::new("Disabled").disabled())
                (Button::new("Big").primary().big())
                (IconButton::new(Icon::Edit, "Edit"))
            }
        }))
        (state("button-forms", html! {
            div class="gallery-row" {
                (button_form(&back, &[("back", "/maud/blocks")], Button::new("Done").icon(Icon::Check)))
                (button_form(&back, &[("id", "7")], Button::new("Delete").danger().icon(Icon::Trash)))
                (button_form(&back, &[], Button::new("Later").ghost()))
            }
        }))
    }
}

fn forms_page(ctx: &Ctx) -> Markup {
    let posted = ctx.posted.is_some();
    let title = ctx.posted("title").unwrap_or("");
    // The server's validation: a title is required.
    let title_error = (posted && title.trim().is_empty()).then_some("The title is required.");
    let text = {
        let field = Field::text("title", "Title")
            .required()
            .help("As it shows in the list.")
            .value(title);
        match title_error {
            Some(error) => field.error(error),
            None => field,
        }
    };
    let place = ctx.posted("place").unwrap_or("2");
    html! {
        (state("form", html! {
            form method="post" action={ "/maud/forms?lang=" (ctx.lang.code()) } {
                (text)
                (Field::number("amount", "Amount").unit("kg").value(ctx.posted("amount").unwrap_or("-2,5")))
                (Field::select("place", "Place", [("1", "Home"), ("2", "Work")]).empty_choice("None").value(place))
                (Field::textarea("notes", "Notes").value(ctx.posted("notes").unwrap_or("First line")))
                (Field::switch("remind", "Remind me").help("On this device.").checked(!posted || ctx.posted("remind").is_some()))
                (Field::checkbox("agree", "I agree").checked(ctx.posted("agree").is_some()))
                div class="btn-row" {
                    (Button::new(texts(ctx.lang).maud.send).primary().icon(Icon::Send).submit())
                }
            }
        }))
        (state("field-states", html! {
            (Field::text("a", "Disabled").value("Fixed").disabled())
            (Field::text("b", "With a placeholder").placeholder("Soup"))
            (Field::text("c", "Email").input_type("email").autocomplete("email").help("We never send mail."))
            (Field::text("d", "Day").input_type("date"))
            (Field::number("e", "Weight").unit("kg").error("Enter a number.").value("abc"))
            (Field::textarea("f", "Notes").rows(2).error("Too long.").value("x"))
            (Field::switch("g", "Dark mode").disabled())
        }))
        (state("field-long-words", html! {
            (Field::text("h", "A very long label that has to wrap inside a phone's width: Supercalifragilisticexpialidocious")
                .help("A very long help line: Supercalifragilisticexpialidocious_Supercalifragilisticexpialidocious")
                .value("Supercalifragilisticexpialidocious_Supercalifragilisticexpialidocious"))
        }))
    }
}

fn choices_page(ctx: &Ctx) -> Markup {
    let diet = |value: &str| {
        ctx.posted
            .as_ref()
            .map(|fields| fields.iter().any(|(n, v)| n == "diet" && v == value))
            .unwrap_or(value == "veg")
    };
    let sort = ctx.posted("sort").unwrap_or("new");
    let plan = ctx.posted("plan").unwrap_or("light");
    html! {
        (state("link-chips", link_chips("Categories", [
            LinkChip::new("Soup", "/maud/choices#soup").current(true),
            LinkChip::new("Bread", "/maud/choices#bread"),
            LinkChip::new("Dessert", "/maud/choices#dessert"),
        ])))
        (state("form", html! {
            form method="post" action={ "/maud/choices?lang=" (ctx.lang.code()) } {
                (check_chips("Diet", "diet", [
                    ChoiceChip::new("veg", "Vegetarian").checked(diet("veg")),
                    ChoiceChip::new("quick", "Quick").checked(diet("quick")),
                    ChoiceChip::new("cheap", "Cheap").checked(diet("cheap")),
                ]))
                (radio_chips("Sort", "sort", [
                    ChoiceChip::new("new", "Newest").checked(sort == "new"),
                    ChoiceChip::new("az", "A to Z").checked(sort == "az"),
                ]))
                (RadioGroup::new("Plan", "plan")
                    .option("light", "Light", Some("Three days a week"))
                    .option("full", "Full", Some("Every day, with a long hint that wraps on a small phone"))
                    .option("none", "None", None)
                    .value(plan))
                div class="btn-row" {
                    (Button::new(texts(ctx.lang).maud.send).primary().icon(Icon::Send).submit())
                }
            }
        }))
        (state("stars-shown", html! {
            div class="gallery-row" {
                (stars(ctx.lang, 4, 5))
                (stars(ctx.lang, 0, 5))
                (stars(ctx.lang, 5, 5))
            }
        }))
    }
}

fn table_page(ctx: &Ctx) -> Markup {
    html! {
        (state("table", Table::new("Nutrition")
            .column("Name")
            .numeric_column("Per serving")
            .row(["Protein", "12 g"])
            .row(["Fat", "8 g"])
            .render()))
        (state("table-wide", Table::new("A table wider than a phone")
            .column("Name")
            .numeric_column("Energy")
            .numeric_column("Fat")
            .numeric_column("Carbohydrates")
            .numeric_column("Protein")
            .numeric_column("Fibre")
            .numeric_column("Salt")
            .row(["Tomato soup, a big bowl", "250 kcal", "8 g", "30 g", "12 g", "4 g", "1,2 g"])
            .row(["Bread", "180 kcal", "2 g", "35 g", "6 g", "3 g", "0,9 g"])
            .row(["Supercalifragilisticexpialidocious_Supercalifragilisticexpialidocious", "1", "2", "3", "4", "5", "6"])
            .render()))
        (state("table-empty", Table::new("No rows").lang(ctx.lang).column("Name").numeric_column("Count").render()))
    }
}

fn theme_page(ctx: &Ctx) -> Markup {
    html! {
        (state("theme-picker", theme_picker(ctx.lang, &ctx.path, ctx.look.scheme, ctx.look.palette)))
        (state("theme-picker-in-card", html! {
            div class="card" {
                (card_head("Appearance, without the switch", html! {}))
                (theme_picker_with(ctx.lang, &ctx.path, ctx.look, None))
            }
        }))
    }
}
