//! Owner: choice (the 0.5.0 wave; docs/conventions.md, section 13). The maud gallery's pages of
//! this worker's new twins (buttons, chips, badge, star rating, radio group, progress and meter, the new icons), served at `/maud/<slug>` next to the pages of
//! `maud_pages.rs`. A page is a [`Page`](super::Page) whose body builds its states with
//! [`state`](super::state) from the [`Ctx`](super::Ctx) (language, look, posted values); a slug is
//! unique across every file (start it with something of your own, `/maud/<slug>`).
//!
//! | Page | Twins (0.5.0) |
//! |---|---|
//! | `/maud/choice-buttons` | `Button::aria_label` and `title` on a button and a link, `button_form` with an `IconButton` |
//! | `/maud/choice-chips` | `ChipsLegend::shown`, `ChoiceChip` disabled, class and title, in a form; `Badge` with a title |
//! | `/maud/choice-radio-row` | `RadioGroup::row` in a form |
//! | `/maud/choice-progress` | progress tones and thin, `decorative`, `announce`, `Meter::hide_label` |

use aba_kit::ui::{
    Badge, BadgeKind, Button, ChipsLegend, ChoiceChip, Icon, IconButton, Meter, ProgressBar,
    ProgressTone, RadioGroup, Table, button_form, check_chips, radio_chips, texts,
};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// This worker's pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "choice-buttons",
        title: "Buttons: names and tooltips",
        about: "0.5.0: a longer accessible name and a tooltip on a button and a link; a one-button form with an icon button.",
        body: buttons_page,
    },
    Page {
        slug: "choice-chips",
        title: "Chips with a label and option states",
        about: "0.5.0: a visible legend, disabled, marked and described chips in a form; a badge with a tooltip.",
        body: chips_page,
    },
    Page {
        slug: "choice-radio-row",
        title: "Radio row",
        about: "0.5.0: short choices side by side, a scale with its ends as hints, in a form.",
        body: radio_row_page,
    },
    Page {
        slug: "choice-progress",
        title: "Progress tones, thin, hidden, live",
        about: "0.5.0: warn and neutral tones, a thin bar, a decorative bar in a link, a live label, a meter named for a screen reader only.",
        body: progress_page,
    },
];

/// Where a form of this page posts to: the page itself, in its language.
fn back(ctx: &Ctx) -> String {
    format!("{}?lang={}", ctx.path, ctx.lang.code())
}

fn buttons_page(ctx: &Ctx) -> Markup {
    let back = back(ctx);
    html! {
        (state("button-named", Button::new("Replace")
            .aria_label("Replace Tomato soup")
            .title("Put another dish here")
            .render()))
        (state("link-button-named", Button::new("Open")
            .ghost()
            .href("/goals/3")
            .aria_label("Open Run a 10k")
            .title("The goal's page")
            .render()))
        (state("button-form-icon", html! {
            div class="gallery-row" {
                (button_form(&back, &[("to", "up")], IconButton::new(Icon::ArrowUp, "Move Mood up")))
                (button_form(&back, &[("to", "down")], IconButton::new(Icon::ArrowDown, "Move Mood down")))
                (button_form(&back, &[("later", "q7")], Button::new("Later")
                    .ghost()
                    .aria_label("Later: move this question to the end of the list")
                    .title("Move this question to the end of the open list")))
            }
        }))
    }
}

fn chips_page(ctx: &Ctx) -> Markup {
    let chosen = |name: &str, value: &str, start: bool| {
        ctx.posted
            .as_ref()
            .map(|fields| fields.iter().any(|(n, v)| n == name && v == value))
            .unwrap_or(start)
    };
    let kind = ctx.posted("kind").unwrap_or("note");
    html! {
        (state("chips-options-form", html! {
            form method="post" action=(back(ctx)) {
                (check_chips(ChipsLegend::shown("Powders"), "powder", [
                    ChoiceChip::new("whey", "Whey")
                        .checked(chosen("powder", "whey", true))
                        .title("Milk protein"),
                    // Locked: it stays checked and is not sent (a disabled input never is).
                    ChoiceChip::new("pea", "Pea")
                        .checked(true)
                        .disabled(true)
                        .title("Set by the variant"),
                    ChoiceChip::new("oat", "Oat")
                        .checked(chosen("powder", "oat", false))
                        .class("struck"),
                ]))
                (radio_chips(ChipsLegend::shown("Kind"), "kind", [
                    ChoiceChip::new("note", "Note").checked(kind == "note"),
                    ChoiceChip::new("tip", "Tip")
                        .disabled(true)
                        .title("Only for your own recipes"),
                    ChoiceChip::new("photo", "Photo").checked(kind == "photo"),
                ]))
                div class="btn-row" {
                    (Button::new(texts(ctx.lang).maud.send).primary().icon(Icon::Send).submit())
                }
            }
        }))
        (state("badge-title", Badge::new("72")
            .kind(BadgeKind::Info)
            .title("Score from 0 to 100")
            .render()))
    }
}

fn radio_row_page(ctx: &Ctx) -> Markup {
    let mood = ctx.posted("mood").unwrap_or("3");
    let sleep = ctx.posted("sleep").unwrap_or("");
    html! {
        (state("radio-row-form", html! {
            form method="post" action=(back(ctx)) {
                (RadioGroup::new("Mood", "mood")
                    .row()
                    .option("1", "1", Some("low"))
                    .option("2", "2", None)
                    .option("3", "3", None)
                    .option("4", "4", None)
                    .option("5", "5", Some("high"))
                    .value(mood))
                (RadioGroup::new("Sleep, a legend long enough to wrap onto a second line on a phone", "sleep")
                    .row()
                    .option("", "–", None)
                    .option("1", "1", Some("niedrig"))
                    .option("2", "2", None)
                    .option("3", "3", None)
                    .option("4", "4", None)
                    .option("5", "5", Some("hoch"))
                    .value(sleep))
                div class="btn-row" {
                    (Button::new(texts(ctx.lang).maud.send).primary().icon(Icon::Send).submit())
                }
            }
        }))
        // The tightest place an app has: six choices inside a card in the page, the first one
        // chosen. The card is the state itself, not inside a dashed state box, so it is exactly
        // as wide as an app's card (a box around it would take 26 px more than any app page).
        div class="card" data-state="radio-row-card" {
            (RadioGroup::new("Sleep", "sleep-card")
                .row()
                .option("", "–", None)
                .option("1", "1", Some("niedrig"))
                .option("2", "2", None)
                .option("3", "3", None)
                .option("4", "4", None)
                .option("5", "5", Some("hoch"))
                .value("1"))
        }
        // 0.5.1: a hint longer than a sixth of a phone's card, the card inside the state's padded
        // box (two boxes around the row): the word stays whole and its card takes the room.
        (state("radio-row-long", html! {
            div class="card" {
                (RadioGroup::new("Day", "day")
                    .row()
                    .option("1", "1", Some("mies"))
                    .option("2", "2", None)
                    .option("3", "3", None)
                    .option("4", "4", None)
                    .option("5", "5", None)
                    .option("6", "6", Some("großartig"))
                    .value("6"))
            }
        }))
        // 0.5.1's last resort: six long hints together wider than a phone's card; the row wraps
        // onto a second line, every word whole.
        (state("radio-row-wrap", html! {
            div class="card" {
                (RadioGroup::new("Week", "week")
                    .row()
                    .option("1", "1", Some("furchtbar"))
                    .option("2", "2", Some("schlecht"))
                    .option("3", "3", Some("mittelmäßig"))
                    .option("4", "4", Some("ordentlich"))
                    .option("5", "5", Some("großartig"))
                    .option("6", "6", Some("fantastisch"))
                    .value("3"))
            }
        }))
    }
}

fn progress_page(_: &Ctx) -> Markup {
    html! {
        (state("progress-warn", ProgressBar::new("Time")
            .value(30.0, 30.0)
            .text("Target passed")
            .tone(ProgressTone::Warn)
            .render()))
        (state("progress-thin", ProgressBar::new("Time")
            .value(12.0, 30.0)
            .text("Day 12 of 30")
            .neutral()
            .thin()
            .render()))
        (state("progress-tones", html! {
            (ProgressBar::new("Work").value(40.0, 100.0).text("40 %"))
            (ProgressBar::new("Time").value(60.0, 100.0).text("60 %").neutral().thin())
            (ProgressBar::new("Late").value(80.0, 100.0).text("80 %").warn().thin())
        }))
        (state("progress-decorative", html! {
            a href="#goal-3" id="goal-link" {
                span { "Run a 10k: 2 of 5 milestones" }
                (ProgressBar::new("Milestones").value(2.0, 5.0).text("2 of 5").decorative())
            }
        }))
        (state("progress-announced", ProgressBar::new("3 of 11 done")
            .value(3.0, 11.0)
            .text("3 of 11")
            .announce()
            .render()))
        (state("meter-hidden-label", Meter::new("Protein", 62.0, 0.0, 120.0)
            .text("62 g")
            .hide_label()
            .render()))
        (state("meter-hidden-label-table", Table::new("Nutrients")
            .column("Nutrient")
            .column("Of the day's need")
            .row(["Protein".render(), Meter::new("Protein", 62.0, 0.0, 120.0).text("62 g").hide_label().render()])
            .row(["Fat".render(), Meter::new("Fat", 41.0, 0.0, 120.0).text("41 g").hide_label().render()])
            .render()))
    }
}
