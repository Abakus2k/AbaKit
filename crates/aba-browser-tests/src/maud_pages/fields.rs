//! Owner: fields (the 0.5.0 wave; docs/conventions.md, section 13). The maud gallery's pages of
//! this worker's new twins (form fields (aba-ui form.rs and the maud Field), the page class, the toasts' top offset, the theme middleware for maud pages), served at `/maud/<slug>` next to the pages of
//! `maud_pages.rs`. A page is a [`Page`](super::Page) whose body builds its states with
//! [`state`](super::state) from the [`Ctx`](super::Ctx) (language, look, posted values); a slug is
//! unique across every file (start it with something of your own, `/maud/<slug>`).
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/fields-more` | the field rows' 0.5.0 additions: day limits, keyboards, option groups, a hidden label, a label with markup or a control beside it, the file field, the spacing in a stack |
//! | `/maud/fields-answer` | a post-redirect-get answer form: the focus on load and the browser's own required check |
//! | `/maud/fields-toast-top` | the flash toast's area at the top |
//! | `/maud/fields-look` | the person's look on every page (`theme::with_look`, `current_look`; the refusal at `/look/refused` is `Shell::page_current`) |

use aba_kit::theme::current_look;
use aba_kit::ui::{Button, Field, Icon, Row, Toast, rows, texts, toasts_top};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// This worker's pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "fields-more",
        title: "More field rows",
        about: "Day limits, keyboards, option groups, a hidden label, a label with markup or a control beside it, a file, the spacing in a stack.",
        body: more_page,
    },
    Page {
        slug: "fields-answer",
        title: "An answer form",
        about: "A form that posts and is answered with a redirect: the focus on the answer, the browser's own required check.",
        body: answer_page,
    },
    Page {
        slug: "fields-toast-top",
        title: "Flash toast at the top",
        about: "The toast area at the top, below an app's own sticky header when the app sets --toasts-top.",
        body: toast_top_page,
    },
    Page {
        slug: "fields-look",
        title: "The look of every page",
        about: "theme::with_look knows the person's look for the whole request: a refusal built in IntoResponse shows it too.",
        body: look_page,
    },
];

fn more_page(ctx: &Ctx) -> Markup {
    let remove = |step: &str| {
        html! {
            button class="btn danger-text" type="button" aria-label={ "Remove " (step) } {
                span { "Remove" }
            }
        }
    };
    html! {
        (state("date-range", html! {
            div class="fields" {
                (Field::text("pause", "Pause until").input_type("date").id("m-pause")
                    .value("2026-03-14").min("2026-03-01").max("2026-12-31")
                    .help("At most until the end of the year."))
                (Field::text("alarm", "Alarm").input_type("time").id("m-alarm")
                    .value("07:30").min("06:00").max("10:00"))
            }
        }))
        (state("keyboard", html! {
            div class="fields" {
                (Field::text("code", "Code").id("m-code").value("12").maxlength(6)
                    .inputmode("numeric").enterkeyhint("go"))
                (Field::textarea("note", "Note").id("m-note").rows(2).maxlength(80)
                    .help("At most 80 characters."))
            }
        }))
        (state("select-groups", html! {
            (Field::select("voice", "Voice", [("auto", "Automatic")]).id("m-voice")
                .group("Stock", [("alto", "Alto"), ("tenor", "Tenor")])
                .group("Own", [("mine", "Mine, a voice with a long name that wraps")])
                .value("tenor"))
        }))
        (state("select-hidden-label", html! {
            p class="muted" { "Results of the two tries (one heading names both selects):" }
            div class="fields" {
                (Field::select("first", "First try", [("ok", "Worked"), ("no", "Failed")])
                    .id("m-first").value("ok").hide_label())
                (Field::select("second", "Second try", [("ok", "Worked"), ("no", "Failed")])
                    .id("m-second").value("no").hide_label())
            }
        }))
        (state("checkbox-label-markup", html! {
            (Field::checkbox("point", "H2O boils at 100 °C").id("m-point")
                .label_markup(html! { "H" sub { "2" } "O boils at 100 °C" }))
        }))
        (state("label-aside", html! {
            div class="fields" {
                (Field::text("step", "Step 1").id("m-step-1").value("Chop the onions")
                    .label_aside(remove("step 1")))
                (Field::text("step", "Step 2 with a label long enough to wrap on a small phone")
                    .id("m-step-2").value("Fry the onions").label_aside(remove("step 2")))
            }
        }))
        (state("file", html! {
            form method="post" action={ "/maud/fields-more?lang=" (ctx.lang.code()) }
                enctype="multipart/form-data" {
                (Field::file("savefile", "Save file").id("m-file")
                    .accept(".json,application/json").help("The file the app exported."))
                (Field::file("photos", "Photos").id("m-photos").accept("image/*").multiple())
            }
        }))
        (state("stack-spacing", html! {
            div class="fields" id="m-stack" {
                (Field::text("title", "Title").id("m-title").value("Soup")
                    .help("As it shows in the list."))
                (Field::text("place", "Place").id("m-place"))
                (Field::switch("remind", "Remind me").id("m-remind").checked(true)
                    .help("On this device."))
                (Field::text("after", "After that").id("m-after"))
            }
        }))
    }
}

fn answer_page(ctx: &Ctx) -> Markup {
    html! {
        (state("answer-form", html! {
            form method="post" action={ "/maud/fields-answer?lang=" (ctx.lang.code()) } {
                div class="fields" {
                    (Field::textarea("answer", "Your answer").id("a-answer").rows(3)
                        .autofocus().native_required().maxlength(500)
                        .value(ctx.posted("answer").unwrap_or("")))
                    (Field::select("sure", "How sure", [("1", "Guessed"), ("2", "Sure")])
                        .id("a-sure").empty_choice("Choose").native_required()
                        .value(ctx.posted("sure").unwrap_or("")))
                }
                div class="btn-row" {
                    (Button::new(texts(ctx.lang).maud.send).primary().icon(Icon::Send).submit())
                }
            }
        }))
    }
}

fn toast_top_page(_: &Ctx) -> Markup {
    html! {
        (state("toast-flash-top", html! {
            p { "The toast area at the top: an app with a sticky header of its own sets the header's height as --toasts-top on :root, and the area starts below it." }
            (toasts_top(&[Toast::info("Saved, at the top.")]))
        }))
    }
}

fn look_page(_: &Ctx) -> Markup {
    let (palette, scheme) = match current_look() {
        Some(look) => (
            look.palette.name().to_string(),
            look.scheme.as_str().to_string(),
        ),
        None => ("none".to_string(), "none".to_string()),
    };
    html! {
        (state("current-look", html! {
            p { "What theme::current_look() says while this page is answered (the test server has the with_look layer; its default is the kit's):" }
            div id="m-look" {
                (rows([
                    Row::new("Palette", palette.as_str()),
                    Row::new("Scheme", scheme.as_str()),
                ]))
            }
            p { a class="btn" href="/look/refused" { span { "A refusal built in IntoResponse" } } }
        }))
    }
}
