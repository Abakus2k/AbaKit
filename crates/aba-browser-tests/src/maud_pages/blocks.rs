//! The maud gallery's pages of
//! the new twins (rows, disclosure, data table, notice, avatar and image, Markdown), served at `/maud/<slug>` next to the pages of
//! `maud_pages.rs`. A page is a [`Page`](super::Page) whose body builds its states with
//! [`state`](super::state) from the [`Ctx`](super::Ctx) (language, look, posted values); a slug is
//! unique across every file (start it with something of your own, `/maud/<slug>`).
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/blocks-rows` | rows with their own forms and a fold, the current and quiet rows |
//! | `/maud/blocks-row-targets` | a row with a picture, a row that is one link (also in a new tab) |
//! | `/maud/blocks-tips` | a tooltip on text and on a control, a list of facts, tinted rows (0.8.0) |
//! | `/maud/blocks-disclosure` | the disclosure with a heading and an id |
//! | `/maud/blocks-table` | the table with a footer, a row class, the stacked phone layout |
//! | `/maud/blocks-notice` | the flash notice (after a post, as an app shows it), the Info icon |
//! | `/maud/blocks-markdown` | Markdown with heading ids, outside links, task lists, a text hook |
//! | `/maud/blocks-measure` | a closed disclosure that holds something too wide: the page `scripts/measure-layout.ps1 -OpenDetails` is tested on |
//!
//! The avatar and the image have no maud twin (their fallback needs a script).

use aba_kit::ui::{
    BadgeKind, Button, Disclosure, Fact, FactList, Field, Icon, IconButton, Markdown, Notice,
    NoticeKind, Row, Table, TipPlace, Tooltip, button_form, disclosure, rows,
};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "blocks-rows",
        title: "Rows: actions, fold, current, quiet",
        about: "A row's own forms, a fold under it, the current and the quiet rows (0.5.0).",
        body: rows_page,
    },
    Page {
        slug: "blocks-row-targets",
        title: "Rows: a picture, the whole row a link",
        about: "A row with a picture before the title and a row that is one link, inside or outside the page (0.7.0).",
        body: row_targets_page,
    },
    Page {
        slug: "blocks-tips",
        title: "Tooltip, facts, tinted rows",
        about: "A tip on text and on a control (CSS only), a list of short facts, tinted rows (0.8.0).",
        body: tips_page,
    },
    Page {
        slug: "blocks-disclosure",
        title: "Disclosure: heading and id",
        about: "The title as a heading in the summary, an id a link leads to (0.5.0).",
        body: disclosure_page,
    },
    Page {
        slug: "blocks-table",
        title: "Table: footer, row class, stacked",
        about: "Footer rows, a class per row, the stacked phone layout (0.5.0).",
        body: table_page,
    },
    Page {
        slug: "blocks-notice",
        title: "Notice: flash and info",
        about: "A flash after a post that folds away in its place; the Info icon (0.5.0).",
        body: notice_page,
    },
    Page {
        slug: "blocks-markdown",
        title: "Markdown",
        about: "Heading ids, links to another site, task lists and a text hook (0.5.0).",
        body: markdown_page,
    },
    Page {
        slug: "blocks-measure",
        title: "Measure: a closed disclosure",
        about: "Something too wide inside a closed disclosure, for the layout script that opens every details element first.",
        body: measure_page,
    },
];

// ---- rows ------------------------------------------------------------------------------------

fn rows_page(ctx: &Ctx) -> Markup {
    // The forms post back to this page in the same language.
    let back = format!("/maud/blocks-rows?lang={}", ctx.lang.code());
    let done = ctx.posted("task").is_some();
    html! {
        (state("row-list-actions", rows([
            Row::titled("Water the plants")
                .meta("Today")
                .actions(Button::new("Done"))
                .below(disclosure("Rename", false, html! { p { "A form." } })),
            Row::new("Plank", "2:00").actions(Button::new("Edit")),
        ])))
        (state("row-list-current", rows([
            Row::new("Monday", "45 min"),
            Row::new("Tuesday", "30 min").meta("Today").current(),
        ])))
        (state("row-list-quiet", rows([
            Row::new("Monday", "45 min").meta("Done").quiet(),
            Row::new("Tuesday", "30 min"),
        ])))
        (state("row-forms", html! {
            div class="card" {
                (rows([
                    {
                        let row = Row::titled("Take out the paper bin")
                            .meta(if done { "Done" } else { "Due today" })
                            .actions(button_form(&back, &[("task", "paper")],
                                Button::new(if done { "Open again" } else { "Done" })))
                            .below(Disclosure::new("Rename", html! {
                                form method="post" action=(back) {
                                    (Field::text("name", "Name").id("rename-paper").value("Take out the paper bin"))
                                    (Button::new("Save").primary().submit())
                                }
                            }).heading(3));
                        if done { row.quiet() } else { row }
                    },
                    Row::new(
                        "A task with a title long enough to wrap on a phone, Averyveryveryverylongwordwithoutanyspace",
                        "3 min",
                    )
                    .meta("and a second line that is long as well")
                    .actions(html! {
                        (IconButton::new(Icon::Edit, "Edit the task"))
                        (button_form(&back, &[("task", "long")], Button::new("Delete").danger_text()))
                        (Button::new("Later").ghost())
                    }),
                ]))
            }
        }))
        (state("row-plan", rows([
            Row::new("Monday", "30 min").meta("Done").quiet(),
            Row::new("Tuesday", "35 min").meta("Done").quiet(),
            Row::new("Wednesday", "40 min").meta("Today").current(),
            Row::new("Thursday", "45 min"),
        ])))
    }
}

// ---- rows as one target ----------------------------------------------------------------------

/// A small square picture as a `data:` URL (the CSP allows `data:` images).
const THUMB: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='40' height='40'%3E%3Crect width='40' height='40' fill='%23c9d8c5'/%3E%3Ccircle cx='20' cy='20' r='12' fill='%23d98f2b'/%3E%3C/svg%3E";

fn thumb() -> Markup {
    html! { img src=(THUMB) alt="" width="40" height="40"; }
}

fn row_targets_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("row-with-picture", rows([
            Row::new("Bench press", "45").meta("3 sets").lead(thumb()),
            Row::titled("Plank").lead(thumb()),
        ])))
        (state("row-as-link", rows([
            Row::new("Bench press", "45")
                .meta("The whole row is the link")
                .lead(thumb())
                .link("/maud/blocks-disclosure"),
            Row::titled("Plank").link("/maud/blocks-disclosure"),
            Row::titled("With a button at the end")
                .meta("The form keeps its own target")
                .link("/maud/blocks-disclosure")
                .actions(button_form("/maud/blocks-row-targets", &[("task", "edit")], Button::new("Edit"))),
            Row::titled("Guide")
                .meta("Opens in a new tab")
                .link_external(lang, "/maud/blocks-disclosure"),
            Row::new(
                "A title with a very long word Averyveryveryverylongwordwithoutanyspace",
                "1 234,5",
            )
            .meta("and a second line that is long as well")
            .lead(thumb())
            .link("/maud/blocks-disclosure"),
        ])))
    }
}

// ---- tooltip, facts and the tone of a row (0.8.0) ----------------------------------------------

fn tips_page(_: &Ctx) -> Markup {
    let facts = || {
        FactList::new()
            .fact(Fact::new("25 min").icon(Icon::Clock).label("Time"))
            .fact(Fact::new("4 servings").label("Servings"))
            .fact(Fact::new("Easy").label("Effort").tone(BadgeKind::Ok))
            .fact(Fact::new("Spicy").tone(BadgeKind::Warn))
            .fact(Fact::new("Raw egg").tone(BadgeKind::Danger))
            .fact(Fact::new("Keeps 3 days").tone(BadgeKind::Info))
    };
    html! {
        (state("tip-text", html! {
            p {
                "A word with a tip: "
                (Tooltip::new(html! { span id="tip-text-trigger" { "Quick" } }, "Needs about 20 minutes")
                    .focusable())
                " and the text goes on."
            }
        }))
        (state("tip-control", html! {
            p {
                (Tooltip::new(Button::new("Details"), "Opens the details of this item").id("tip-control-tip"))
            }
        }))
        (state("tip-below", html! {
            p {
                (Tooltip::new(html! { span id="tip-below-trigger" { "Below" } }, "Stands below")
                    .place(TipPlace::Below)
                    .focusable())
            }
        }))
        // A div, not a p: the tip holds a list, which a p would close at the parser.
        (state("tip-facts", html! {
            div {
                (Tooltip::new(html! { span id="tip-facts-trigger" { "Facts" } }, facts()).focusable())
            }
        }))
        (state("fact-list", facts().render()))
        (state("row-tone", rows([
            Row::new("Monday", "45 min").meta("On plan").tone(BadgeKind::Ok),
            Row::new("Tuesday", "30 min").meta("A little short").tone(BadgeKind::Warn),
            Row::new("Wednesday", "0 min").meta("Missed").tone(BadgeKind::Danger),
            Row::new("Thursday", "20 min").meta("Rest day").tone(BadgeKind::Info),
            Row::new("Friday", "30 min"),
        ])))
    }
}

// ---- disclosure ------------------------------------------------------------------------------

fn disclosure_page(_: &Ctx) -> Markup {
    html! {
        (state("disclosure-heading", Disclosure::new("Nutrition", html! { p { "Per serving." } })
            .heading(3)
            .id("nutrition")
            .open(true)
            .render()))
        (state("disclosure-anchor", html! {
            p { a href="#rename-anchor" { "To the renaming" } }
            (Disclosure::new("Renaming", html! { p { "A link with #rename-anchor leads here." } })
                .heading(4)
                .id("rename-anchor"))
            (Disclosure::new(
                "A heading so long that it has to wrap beside its chevron on a small phone screen",
                html! { p { "Averyveryveryverylongwordwithoutanyspace and more words." } },
            )
            .heading(2)
            .open(true))
        }))
    }
}

// ---- table -----------------------------------------------------------------------------------

/// The nutrition table of the fixtures, without its rows.
fn nutrition() -> Table {
    Table::new("Nutrition")
        .column("Name")
        .numeric_column("Per serving")
}

/// A wider table: the parts of a powder.
fn powder() -> Table {
    Table::new("The powder")
        .column("Ingredient")
        .numeric_column("Per day")
        .numeric_column("Per batch")
        .numeric_column("Per day in €")
        .column("Note")
        .row([
            "Oat flakes",
            "80 g",
            "560 g",
            "0.21 €",
            "Fine ones mix better",
        ])
        .row([
            "Whey powder with a long name, Averyveryverylongwordwithoutspace",
            "30 g",
            "210 g",
            "0.64 €",
            "Unflavoured",
        ])
        .row_with_class(
            "muted",
            [
                "Cocoa",
                "5 g",
                "35 g",
                "0.05 €",
                "Not in the powder: added when mixing",
            ],
        )
        .footer_row(["Total", "115 g", "805 g", "0.90 €", ""])
}

fn table_page(_: &Ctx) -> Markup {
    html! {
        (state("table-footer", nutrition()
            .row(["Protein", "12 g"])
            .row(["Fat", "8 g"])
            .footer_row(["Total", "20 g"])
            .render()))
        (state("table-row-class", nutrition()
            .row(["Protein", "12 g"])
            .row_with_class("muted", ["Fat", "8 g"])
            .render()))
        (state("table-stacked", nutrition()
            .row(["Protein", "12 g"])
            .row(["Fat", "8 g"])
            .stacked()
            .render()))
        (state("table-stacked-wide", powder().stacked().render()))
        (state("table-wide-not-stacked", powder().render()))
    }
}

// ---- notice ----------------------------------------------------------------------------------

fn notice_page(ctx: &Ctx) -> Markup {
    let back = format!("/maud/blocks-notice?lang={}", ctx.lang.code());
    html! {
        // What an app shows after a post (post, redirect, get): a flash in its place.
        @if ctx.posted("plan").is_some() {
            (state("notice-flash-posted", Notice::new(NoticeKind::Ok, "The plan was saved.")
                .title("Saved")
                .announced()
                .flash()
                .render()))
        }
        (state("notice-flash", Notice::new(NoticeKind::Ok, "Saved.").announced().flash().render()))
        (state("notice-info", Notice::new(NoticeKind::Info, "Notes sit in the page.").render()))
        (state("notice-save", html! {
            (button_form(&back, &[("plan", "week")], Button::new("Save the plan").primary()))
            p id="after-flash" { "This line moves up when the flash has folded away." }
        }))
    }
}

// ---- Markdown --------------------------------------------------------------------------------

const MD_EVERYTHING: &str = "\
# A log of the week

Go to [the method](#method) or [the shop](https://example.org/shop), or write to \
[the kitchen](mailto:kitchen@example.org).

## Method

- [x] Soak the oats
- [ ] Mix the powder
  - [ ] Weigh it first
- plain point

## Method

Again, so the id is numbered. Set m_m in text, not in `code m_m`.

| Day | Done |
|:----|-----:|
| Mon | 3 |

Averyveryveryverylongwordwithoutanyspacetoseehowtheblockbreaksit and [a long link to another \
site that wraps](https://example.org/a/very/long/path/that/keeps/going).
";

fn markdown_page(ctx: &Ctx) -> Markup {
    let symbols = |text: &str| -> Option<String> {
        text.contains("m_m")
            .then(|| text.replace("m_m", "m<sub>m</sub>"))
    };
    let route = |url: &str, image: bool| -> Option<String> {
        if url.contains(':') {
            return None;
        }
        let page = if image { "/picture" } else { "/view" };
        Some(format!("{page}?path={url}"))
    };
    html! {
        (state("markdown-heading-ids", Markdown::new(ctx.lang, "## Steps\n\nMix.\n\n## Steps\n\n### Next time (B2)")
            .heading_ids()
            .render()))
        (state("markdown-external-links", Markdown::new(ctx.lang, "[Shop](https://example.org/shop) and [the recipe](/recipes/3).")
            .external_links()
            .render()))
        (state("markdown-task-lists", Markdown::new(ctx.lang, "- [x] Flour\n- [ ] Sugar")
            .task_lists()
            .render()))
        (state("markdown-text-hook", Markdown::new(ctx.lang, "Set m_m, not `m_m`.")
            .text_hook(&symbols)
            .render()))
        (state("markdown-heading-links", Markdown::new(ctx.lang, "See [the prep](#prep) and [the tips](#tips), not [away](/log/b2#prep).\n\n## Prep\n\n## Tips")
            .heading_ids()
            .render()))
        (state("markdown-footnotes", Markdown::new(ctx.lang, "Mix well.[^a] Then rest.[^b]\n\n[^a]: Stir slowly.\n[^b]: Cover it.")
            .footnotes()
            .render()))
        (state("markdown-html-comments", Markdown::new(ctx.lang, "Before<!-- note --> after.\n\n<!-- a block -->\n\n<!--\nmany\nlines\n-->\n\n<b>raw</b>")
            .drop_html_comments()
            .render()))
        (state("markdown-address-hook", Markdown::new(ctx.lang, "[Notes](notes/b.md) ![Cover](cover.png) [Elsewhere](https://example.org)")
            .address_hook(&route)
            .render()))
        (state("markdown-everything", Markdown::new(ctx.lang, MD_EVERYTHING)
            .heading_ids()
            .external_links()
            .task_lists()
            .text_hook(&symbols)
            .render()))
    }
}

// ---- the page measure-layout.ps1 -OpenDetails is tested on -----------------------------------

/// A picture 1600 px wide (an SVG as a `data:` URL, which the CSP allows).
const WIDE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='1600' height='20'%3E%3C/svg%3E";

fn measure_page(_: &Ctx) -> Markup {
    html! {
        (state("closed-wide", html! {
            p { "Closed, the disclosure below fits every screen. Opened, a picture 1600 px wide sticks out of it: a layout check that opens every details element finds it." }
            (Disclosure::new("Opens to something too wide", html! {
                img src=(WIDE) alt="A wide strip" width="1600" height="20";
            }).id("measure-wide"))
        }))
    }
}
