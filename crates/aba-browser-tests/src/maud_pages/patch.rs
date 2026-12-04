//! The maud gallery's pages of the 0.5.2 fixes, served at `/maud/<slug>` next to the pages of
//! `maud_pages.rs` (tests/v052.rs drives them). A page is a [`Page`](super::Page) whose body builds
//! its states with [`state`](super::state) from the [`Ctx`](super::Ctx).
//!
//! | Page | What |
//! |---|---|
//! | `/maud/patch-radio-quiet` | `RadioOption` with its own spoken words, a quiet chosen state and an app's class, in a form, in the row form and stacked |
//! | `/maud/patch-long-form` | a long form under the shell's tab bar: every Tab stop must end above the bar (WCAG 2.4.11) |
//! | `/maud/patch-blocks` | a radio group stacked after a text field and before one, a flash notice, badges beside a long text in a flex row, a link in the eyebrow line, a switch |

use aba_kit::ui::{
    Badge, BadgeKind, Button, Field, Icon, Notice, NoticeKind, RadioGroup, RadioOption, texts,
};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The 0.5.2 pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "patch-radio-quiet",
        title: "Radio options: spoken words, quiet, a class",
        about: "0.5.2: a '–' read as 'no entry' and quiet when chosen, an option with the app's class, in a form.",
        body: radio_quiet_page,
    },
    Page {
        slug: "patch-long-form",
        title: "A long form",
        about: "0.5.2: on a phone every Tab stop of a long form ends above the tab bar.",
        body: long_form_page,
    },
    Page {
        slug: "patch-blocks",
        title: "Stacks, flash, badges, eyebrow",
        about: "0.5.2: a radio group in a stack of fields, a flash that folds its own height, badges that keep their words, the way back as a tap target.",
        body: blocks_page,
    },
];

/// Where a form of this page posts to: the page itself, in its language.
fn back(ctx: &Ctx) -> String {
    format!("{}?lang={}", ctx.path, ctx.lang.code())
}

/// A scale of "–" (no entry, quiet, read as "no entry") and 1 to 5 with its ends as hints; the
/// third option carries the app's class `marked` (no rule in the theme).
fn scale(legend: &str, name: &str, value: &str) -> RadioGroup {
    RadioGroup::new(legend, name)
        .choice(RadioOption::new("", "–").spoken("no entry").quiet())
        .choice(RadioOption::new("1", "1").hint("low"))
        .option("2", "2", None)
        .choice(RadioOption::new("3", "3").class("marked"))
        .option("4", "4", None)
        .option("5", "5", Some("high"))
        .value(value)
}

fn radio_quiet_page(ctx: &Ctx) -> Markup {
    let sleep = ctx.posted("sleep").unwrap_or("");
    let mood = ctx.posted("mood").unwrap_or("2");
    html! {
        (state("radio-quiet-form", html! {
            form class="fields" method="post" action=(back(ctx)) {
                (scale("Sleep", "sleep", sleep).row())
                (scale("Mood", "mood", mood).row())
                div class="btn-row" {
                    (Button::new(texts(ctx.lang).maud.send).primary().icon(Icon::Send).submit())
                }
            }
        }))
        // Inside a card, the quiet option chosen (a new day: every field on "no entry").
        div class="card" data-state="radio-quiet-card" {
            (scale("Energy", "energy", "").row())
        }
        // The stacked cards: the quiet option chosen, the radio circle drawn.
        (state("radio-quiet-stacked", html! {
            (RadioGroup::new("Plan", "plan")
                .choice(RadioOption::new("", "None yet").spoken("No plan chosen yet").quiet())
                .choice(RadioOption::new("light", "Light").hint("Three days a week"))
                .value(""))
        }))
    }
}

/// A long form inside `.fields` under the shell (its tab bar is fixed over the bottom of a phone's
/// window): text and number fields, a select, a text area, a radio row, a switch, a button.
fn long_form_page(ctx: &Ctx) -> Markup {
    html! {
        (state("long-form", html! {
            form class="fields" method="post" action=(back(ctx)) id="long-form" {
                @for n in 1..=8 {
                    (Field::text(format!("t{n}"), format!("Text field {n}")))
                }
                (Field::number("weight", "Weight").unit("kg"))
                (Field::select("size", "Size", [("s", "Small"), ("m", "Medium"), ("l", "Large")]))
                (scale("Sleep", "sleep", "").row())
                (Field::textarea("note", "Note").rows(3))
                @for n in 9..=16 {
                    (Field::number(format!("n{n}"), format!("Number field {n}")))
                }
                (Field::switch("remind", "Remind me"))
                @for n in 17..=20 {
                    (Field::text(format!("t{n}"), format!("Text field {n}")))
                }
                div class="btn-row" {
                    (Button::new(texts(ctx.lang).maud.send).primary().icon(Icon::Send).submit())
                }
            }
        }))
    }
}

fn blocks_page(_: &Ctx) -> Markup {
    let sentence = "An ordinary sentence of several short words that is wider than any phone's row \
                    and wraps onto more lines beside the badges.";
    html! {
        // A text field, then a radio group, then a number field, in a stack: 12 px between each.
        (state("stack-mixed", html! {
            div class="fields" {
                (Field::text("title", "Title").id("stack-title"))
                (RadioGroup::new("Mood", "stack-mood").row()
                    .option("1", "1", Some("low")).option("2", "2", None).option("3", "3", Some("high")))
                (Field::number("count", "Count").id("stack-count"))
                (RadioGroup::new("Done", "stack-done").row()
                    .option("yes", "Yes", None).option("no", "No", None))
            }
        }))
        // A flash notice: after 3 s it fades and folds its own height away.
        (state("flash", html! {
            (Notice::new(NoticeKind::Ok, "Saved: Order the wood for the shed").announced().flash())
            p id="after-flash" { "What follows the notice moves up as it folds." }
        }))
        // Badges in a flex row of an app's own, beside a long text (no remedy on the row): each
        // badge keeps its word whole.
        (state("badges-row", html! {
            div class="gallery-squeeze" {
                span { (sentence) }
                div class="badges" {
                    (Badge::new("Supersatz").kind(BadgeKind::Info))
                    (Badge::new("Aufwärmen"))
                }
            }
        }))
        // A badge with a word longer than a phone is wide: cut at the badge's edge, the page
        // keeps its width.
        (state("badge-long", html! {
            div class="badges" {
                (Badge::new("https://example.invalid/projects/alpha/beta/gamma/delta/12345678"))
            }
        }))
        // The way back in the eyebrow line above a heading.
        (state("eyebrow-link", html! {
            p class="eyebrow" { a href="#back" id="eyebrow-back" { "Goals" } span { "Week 47" } }
            h2 { "Run a 10k" }
        }))
        // A switch: its track covers its input.
        (state("switch", html! {
            form class="fields" {
                (Field::switch("alarm", "Alarm").id("alarm"))
            }
        }))
    }
}
