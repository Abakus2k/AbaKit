//! The gallery pages of the widgets of 0.3: one page per group
//! (feedback, toasts, sheets, choice, stepper, search, fields, shell, icons, layers), every state
//! in a `state` section. The texts the pages pass are English; the widgets' built-in texts follow
//! the gallery's language switch. crates/aba-browser-tests/tests/w1_existing.rs drives them.

use aba_ui::form::described_by;
use aba_ui::*;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::{Frame, PageDef, state};

pub fn pages() -> Vec<PageDef> {
    vec![
        PageDef {
            slug: "feedback",
            title: "Spinner and error box",
            about: "What a screen shows while it loads and when loading failed.",
            frame: Frame::Gallery,
            view: feedback,
        },
        PageDef {
            slug: "toasts",
            title: "Toasts",
            about: "Short messages over the page: a confirmation, an error, an undo.",
            frame: Frame::Gallery,
            view: toasts,
        },
        PageDef {
            slug: "sheets",
            title: "Sheet, confirm sheet and choice sheet",
            about: "The modal sheet on a native dialog (with an optional footer) and the questions built on it.",
            frame: Frame::Gallery,
            view: sheets,
        },
        PageDef {
            slug: "choice",
            title: "Segmented control and tabs",
            about: "One of a few: a setting, or which panel shows.",
            frame: Frame::Gallery,
            view: choice,
        },
        PageDef {
            slug: "stepper",
            title: "Stepper",
            about: "A number with minus and plus buttons.",
            frame: Frame::Gallery,
            view: stepper,
        },
        PageDef {
            slug: "search",
            title: "Search field",
            about: "A search input with its clear button.",
            frame: Frame::Gallery,
            view: search,
        },
        PageDef {
            slug: "fields",
            title: "Form fields",
            about: "Text, number, text area, select, checkbox and switch in their frame.",
            frame: Frame::Gallery,
            view: fields,
        },
        PageDef {
            slug: "shell",
            title: "Shell",
            about: "The page shell: skip link, navigation with sections, main.",
            frame: Frame::Bare,
            view: shell,
        },
        PageDef {
            slug: "icons",
            title: "Icons",
            about: "Every icon of the set.",
            frame: Frame::Gallery,
            view: icons,
        },
        PageDef {
            slug: "layers",
            title: "Back gesture layers",
            about: "The back gesture closes what is open on top of the page.",
            frame: Frame::Gallery,
            view: layers,
        },
        PageDef {
            slug: "fields-more",
            title: "More form fields",
            about: "Day limits, keyboards, the focus, the browser's own required check, option groups, a hidden label, a label with markup or a control beside it, the commit hook, the spacing in a stack, the page class.",
            frame: Frame::Gallery,
            view: fields_more,
        },
        PageDef {
            slug: "toasts-top",
            title: "Toasts at the top",
            about: "The top place below an app's own sticky header (the --toasts-top token).",
            frame: Frame::Gallery,
            view: toasts_top,
        },
    ]
}

fn feedback() -> AnyView {
    let retries = RwSignal::new(0_u32);
    view! {
        {state("spinner", view! { <Spinner /> })}
        {state("spinner-label", view! { <Spinner label="Fetching the list …" /> })}
        {state("error-box", view! { <ErrorBox message="Not saved." /> })}
        {state(
            "error-box-details-retry",
            view! {
                <ErrorBox
                    message="The list could not be loaded."
                    details=vec!["The server did not answer.".to_string()]
                    retry=Callback::new(move |_| retries.update(|n| *n += 1))
                />
                <p class="muted">{move || format!("Retried {} times.", retries.get())}</p>
            },
        )}
        {state(
            "error-box-link",
            view! {
                <ErrorBox message="This page is gone.">
                    <a class="btn primary" href="/existing">
                        "To the existing widgets"
                    </a>
                </ErrorBox>
            },
        )}
    }
    .into_any()
}

fn toasts() -> AnyView {
    let toasts = Toasts::new().with_config(ToastConfig {
        info_ms: 3000,
        error_ms: 5000,
        max_shown: 4,
    });
    provide_context(toasts);
    let restored = RwSignal::new(false);
    view! {
        {state(
            "trigger",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-show="info"
                        on:click=move |_| {
                            toasts.info("Saved.");
                        }
                    >
                        "Show a confirmation"
                    </button>
                    <button
                        class="btn"
                        type="button"
                        data-show="error"
                        on:click=move |_| {
                            toasts.error_with_details("Not saved.", vec!["Name is empty.".into()]);
                        }
                    >
                        "Show an error"
                    </button>
                    <button
                        class="btn"
                        type="button"
                        data-show="undo"
                        on:click=move |_| {
                            toasts.with_action("Deleted.", "Undo", move || restored.set(true), 6000);
                        }
                    >
                        "Delete with undo"
                    </button>
                    <button
                        class="btn"
                        type="button"
                        data-show="short"
                        on:click=move |_| {
                            toasts.show("A short message.", Vec::new(), false, None, 1500);
                        }
                    >
                        "Show a short one"
                    </button>
                    <button
                        class="btn"
                        type="button"
                        data-show="sticky"
                        on:click=move |_| {
                            toasts.show("Stays until dismissed.", Vec::new(), false, None, 0);
                        }
                    >
                        "Show one that stays"
                    </button>
                </div>
                <p class="muted">
                    {move || if restored.get() { "Restored." } else { "Nothing restored yet." }}
                </p>
            },
        )}
        {state(
            "area",
            view! {
                <p class="muted">
                    "The toasts show at the bottom, above a tab bar, and bottom right from 900 px. The time stands still while the pointer is over one or the focus is in it."
                </p>
                <ToastArea />
            },
        )}
    }
    .into_any()
}

fn sheets() -> AnyView {
    let toasts = Toasts::new();
    provide_context(toasts);
    let plain = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let confirm = RwSignal::new(false);
    let deleted = RwSignal::new(false);
    let sending = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let back = RwSignal::new(false);
    let long = RwSignal::new(false);
    let footed = RwSignal::new(false);
    let saved = RwSignal::new(false);
    let leaving = RwSignal::new(false);
    let answer = RwSignal::new("No answer yet.");
    let asking = RwSignal::new(false);
    let choice_busy = RwSignal::new(false);
    view! {
        {state(
            "sheet",
            view! {
                <button class="btn" type="button" data-open="sheet" on:click=move |_| plain.set(true)>
                    "Open the sheet"
                </button>
                <Sheet open=plain title="Edit the list">
                    <p>"A sheet holds one short task."</p>
                    <TextField label="Name" bind=note />
                    <div class="btn-row">
                        <button
                            class="btn"
                            type="button"
                            on:click=move |_| {
                                toasts.info("Saved in the sheet.");
                            }
                        >
                            "Show a toast here"
                        </button>
                    </div>
                </Sheet>
            },
        )}
        {state(
            "confirm-sheet",
            view! {
                <button class="btn danger" type="button" data-open="confirm" on:click=move |_| confirm.set(true)>
                    "Delete the list"
                </button>
                <p class="muted">
                    {move || if deleted.get() { "The list was deleted." } else { "The list is there." }}
                </p>
                <ConfirmSheet
                    open=confirm
                    title="Delete the list?"
                    text="Its entries go too. This cannot be undone."
                    confirm_label="Delete"
                    on_confirm=Callback::new(move |_| {
                        deleted.set(true);
                        confirm.set(false);
                    })
                />
            },
        )}
        {state(
            "confirm-busy",
            view! {
                <button
                    class="btn"
                    type="button"
                    data-open="busy"
                    on:click=move |_| {
                        busy.set(false);
                        sending.set(true);
                    }
                >
                    "Send to everyone"
                </button>
                <ConfirmSheet
                    open=sending
                    title="Send it?"
                    text="Everyone on the list gets it."
                    danger=false
                    confirm_label="Send"
                    busy=busy
                    on_confirm=Callback::new(move |_| busy.set(true))
                />
            },
        )}
        {state(
            "back-closes",
            view! {
                <button class="btn" type="button" data-open="back" on:click=move |_| back.set(true)>
                    "Open a sheet the back gesture closes"
                </button>
                <Sheet open=back title="Back closes this" back_closes=true>
                    <p>"Go back: the sheet closes and the page stays."</p>
                </Sheet>
            },
        )}
        {state(
            "long",
            view! {
                <button class="btn" type="button" data-open="long" on:click=move |_| long.set(true)>
                    "Open a long sheet"
                </button>
                <Sheet open=long title="A long sheet whose title wraps on a small phone">
                    {(1..=30)
                        .map(|n| view! { <p>{format!("Line {n} of the long body.")}</p> })
                        .collect_view()}
                </Sheet>
            },
        )}
        {state(
            "sheet-footer",
            view! {
                <button class="btn" type="button" data-open="footer" on:click=move |_| footed.set(true)>
                    "Open a long sheet with a footer"
                </button>
                <p class="muted">
                    {move || if saved.get() { "The long list was saved." } else { "Nothing saved yet." }}
                </p>
                <Sheet
                    open=footed
                    title="A long list"
                    footer=move || {
                        view! {
                            <div class="btn-row">
                                <button
                                    class="btn primary"
                                    type="button"
                                    autofocus
                                    on:click=move |_| {
                                        saved.set(true);
                                        footed.set(false);
                                    }
                                >
                                    "Save the list"
                                </button>
                            </div>
                        }
                    }
                >
                    {(1..=30)
                        .map(|n| view! { <p>{format!("Entry {n} of the long list.")}</p> })
                        .collect_view()}
                </Sheet>
            },
        )}
        {state(
            "choice-sheet",
            view! {
                <button class="btn" type="button" data-open="choice" on:click=move |_| leaving.set(true)>
                    "Leave the session"
                </button>
                <p class="muted">{move || answer.get()}</p>
                <ChoiceSheet
                    open=leaving
                    title="Leave the session?"
                    text="The sets so far are kept unless you discard them."
                    back_closes=true
                    choices=vec![
                        (
                            "Keep going".into(),
                            ButtonKind::Default,
                            Callback::new(move |_| {
                                answer.set("Kept going.");
                                leaving.set(false);
                            }),
                        ),
                        (
                            "Finish now".into(),
                            ButtonKind::Primary,
                            Callback::new(move |_| {
                                answer.set("Finished.");
                                leaving.set(false);
                            }),
                        ),
                        (
                            "Discard the session".into(),
                            ButtonKind::Danger,
                            Callback::new(move |_| {
                                answer.set("Discarded.");
                                leaving.set(false);
                            }),
                        ),
                    ]
                />
            },
        )}
        {state(
            "choice-busy",
            view! {
                <button class="btn" type="button" data-open="choice-busy" on:click=move |_| {
                    choice_busy.set(false);
                    asking.set(true);
                }>"Leave and upload"</button>
                <ChoiceSheet
                    open=asking
                    title="Leave and upload the session?"
                    text="The upload runs while you stay on this page."
                    safe=1
                    busy=choice_busy
                    choices=vec![
                        (
                            "Upload and leave".into(),
                            ButtonKind::Primary,
                            Callback::new(move |_| choice_busy.set(true)),
                        ),
                        (
                            "Stay".into(),
                            ButtonKind::Default,
                            Callback::new(move |_| asking.set(false)),
                        ),
                    ]
                />
            },
        )}
        // The app's own toast area (after its shell in an app): it hides while a sheet is open.
        <ToastArea />
    }
    .into_any()
}

fn choice() -> AnyView {
    let size = RwSignal::new(2_u8);
    let changes = RwSignal::new(0_u32);
    let view_mode = RwSignal::new('l');
    let level = RwSignal::new(3_u8);
    let locked = RwSignal::new(1_u8);
    let liking = RwSignal::new(5_u8);
    let part = RwSignal::new(1_u8);
    let month = RwSignal::new(0_u8);
    let months: Vec<(u8, Signal<String>)> = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, name)| (i as u8, Signal::from(name.to_string())))
    .collect();
    let levels: Vec<(u8, Signal<String>)> = (1..=5_u8)
        .map(|n| (n, Signal::from(n.to_string())))
        .collect();
    let tier = RwSignal::new(2_u8);
    let tier_card = RwSignal::new(2_u8);
    let rank = RwSignal::new(1_u8);
    // Six choices with a long word each: together wider than a phone (0.5.1's last resort).
    let ranks = || -> Vec<(u8, Signal<String>)> {
        [
            "Anfänger",
            "Fortgeschritten",
            "Erfahren",
            "Wahnsinnig",
            "Übermenschlich",
            "Legendär",
        ]
        .into_iter()
        .zip(1_u8..)
        .map(|(word, n)| (n, Signal::from(word.to_string())))
        .collect()
    };
    let tiers = || -> Vec<(u8, Signal<String>)> {
        [
            ("Easy", "Leicht"),
            ("Medium", "Mittel"),
            ("Hard", "Schwer"),
            ("Insane", "Wahnsinnig"),
        ]
        .into_iter()
        .zip(1_u8..)
        .map(|((en, de), n)| {
            let text =
                Signal::derive(move || if lang() == Lang::German { de } else { en }.to_string());
            (n, text)
        })
        .collect()
    };
    view! {
        {state(
            "segmented",
            view! {
                <Segmented
                    label="Size"
                    options=vec![(1, "Small".into()), (2, "Medium".into()), (3, "Large".into())]
                    value=size
                    on_change=Callback::new(move |_| changes.update(|n| *n += 1))
                />
                <p class="muted">
                    {move || format!("Size {} (changed {} times).", size.get(), changes.get())}
                </p>
            },
        )}
        {state(
            "segmented-hidden-label",
            view! {
                <Segmented
                    label="View"
                    options=vec![('l', "List".into()), ('g', "Grid".into())]
                    value=view_mode
                    hide_label=true
                />
            },
        )}
        {state(
            "segmented-classes",
            view! {
                <Segmented
                    label="Level"
                    options=levels
                    value=level
                    option_class=Callback::new(|v: u8| format!("level-{v}"))
                />
            },
        )}
        {state(
            "segmented-many",
            view! {
                <Segmented
                    label="How much do you like it"
                    options=vec![
                        (1_u8, "Not at all".into()),
                        (2, "A little".into()),
                        (3, "Fine".into()),
                        (4, "Gladly".into()),
                        (5, "Very gladly".into()),
                    ]
                    value=liking
                />
            },
        )}
        // 0.5.1: four choices with one long word, as an app's tier picker ("Wahnsinnig" broke as
        // "Wahnsinni" / "g" at 320 and 390 px, the chosen "Medium" as "Mediu" / "m"), on the page
        // and inside a card.
        {state(
            "segmented-four",
            view! { <Segmented label="Tier" options=tiers() value=tier /> },
        )}
        {state(
            "segmented-four-card",
            view! {
                <div class="card">
                    <Segmented label="Tier" options=tiers() value=tier_card />
                </div>
            },
        )}
        // 0.5.1's last resort: six long words do not fit side by side on a phone; the bar scrolls
        // sideways inside its place, every word whole, and the page stays as wide as the phone.
        {state(
            "segmented-six-long",
            view! { <Segmented label="Rank" options=ranks() value=rank /> },
        )}
        {state(
            "segmented-disabled",
            view! {
                <Segmented
                    label="Locked"
                    options=vec![(1, "On".into()), (2, "Off".into())]
                    value=locked
                    disabled=true
                />
            },
        )}
        {state(
            "tabs",
            view! {
                <Tabs
                    label="Recipe parts"
                    options=vec![(1, "Ingredients".into()), (2, "Steps".into()), (3, "Notes".into())]
                    value=part
                    marked=Callback::new(|t: u8| t == 3)
                >
                    {move || match part.get() {
                        1 => view! { <p>"Flour, water, salt."</p> }.into_any(),
                        2 => view! { <p>"Mix, rest, bake."</p> }.into_any(),
                        _ => view! { <p>"A note about the oven."</p> }.into_any(),
                    }}
                </Tabs>
            },
        )}
        {state(
            "tabs-many",
            view! {
                <Tabs label="Months" options=months value=month>
                    <p>{move || format!("Month {} is open.", month.get() + 1)}</p>
                </Tabs>
            },
        )}
    }
    .into_any()
}

fn stepper() -> AnyView {
    let servings = RwSignal::new(4.0);
    let weight = RwSignal::new(2.5);
    let full = RwSignal::new(12.0);
    let dough = RwSignal::new(1.5);
    let plate = RwSignal::new(21.3);
    view! {
        // 0.7.0: every result lands on the grid (plates of a quarter kilogram).
        {state(
            "stepper-grid",
            view! {
                <Stepper
                    value=plate
                    min=0.0
                    max=300.0
                    step=2.5
                    grid=0.25
                    unit="kg"
                    label="Bar"
                    on_change=Callback::new(move |v| plate.set(v))
                />
            },
        )}
        {state(
            "stepper",
            view! {
                <Stepper
                    value=servings
                    min=1.0
                    max=12.0
                    step=1.0
                    label="Servings"
                    on_change=Callback::new(move |v| servings.set(v))
                />
            },
        )}
        {state(
            "stepper-half-unit",
            view! {
                <Stepper
                    value=weight
                    min=0.0
                    max=5.0
                    step=0.5
                    unit="kg"
                    label="Weight"
                    on_change=Callback::new(move |v| weight.set(v))
                />
            },
        )}
        {state(
            "stepper-at-max",
            view! {
                <Stepper
                    value=full
                    min=1.0
                    max=12.0
                    step=1.0
                    label="Seats"
                    on_change=Callback::new(move |v| full.set(v))
                />
            },
        )}
        {state(
            "stepper-comma",
            view! {
                <Stepper
                    value=dough
                    min=0.5
                    max=3.0
                    step=0.25
                    label="Dough"
                    unit="kg"
                    format=Callback::new(|v: f64| format!("{v:.2}").replace('.', ","))
                    on_change=Callback::new(move |v| dough.set(v))
                />
            },
        )}
    }
    .into_any()
}

fn search() -> AnyView {
    let empty = RwSignal::new(String::new());
    let typed = RwSignal::new("milk".to_string());
    let query = RwSignal::new(String::new());
    let searched = RwSignal::new(String::new());
    let filter = RwSignal::new(String::new());
    let entry = RwSignal::new(String::new());
    let submits = RwSignal::new(0_u32);
    view! {
        {state(
            "empty",
            view! {
                <SearchField
                    value=empty
                    label="Search the lists"
                    placeholder="Search"
                    icon=Icon::Search
                />
            },
        )}
        {state("with-text", view! { <SearchField value=typed label="Search the shop" /> })}
        {state(
            "on-enter",
            view! {
                <SearchField
                    value=query
                    label="Find a recipe"
                    icon=Icon::Search
                    on_enter=Callback::new(move |text: String| searched.set(text))
                />
                <p class="muted">{move || format!("Searched for: {}", searched.get())}</p>
            },
        )}
        {state(
            "in-a-form",
            view! {
                <form
                    id="search-form"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        submits.update(|n| *n += 1);
                    }
                >
                    <SearchField value=filter label="Filter the entries" />
                    <TextField label="Name of the entry" bind=entry />
                    <button class="btn" type="submit">
                        "Save"
                    </button>
                </form>
                <p class="muted" id="search-form-submits">
                    {move || submits.get()}
                </p>
            },
        )}
    }
    .into_any()
}

fn fields() -> AnyView {
    let name = RwSignal::new(String::new());
    let title = RwSignal::new("Soup".to_string());
    let shop = RwSignal::new(String::new());
    let shop_error = RwSignal::new(None::<String>);
    let mail = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let url = RwSignal::new(String::new());
    let tel = RwSignal::new(String::new());
    let day = RwSignal::new("2026-03-14".to_string());
    let time = RwSignal::new("07:30".to_string());
    let locked = RwSignal::new("Cannot be changed".to_string());
    let filled = RwSignal::new("Set by the app".to_string());
    let quick = RwSignal::new(String::new());
    let added = RwSignal::new(Vec::<String>::new());
    let amount = RwSignal::new("1,5".to_string());
    let change = RwSignal::new("-2,5".to_string());
    let plates = RwSignal::new("20".to_string());
    let ratio = RwSignal::new("2,5".to_string());
    let rounds = RwSignal::new("3".to_string());
    let stepped = RwSignal::new(0_u32);
    let servings = RwSignal::new(String::new());
    let height = RwSignal::new("172".to_string());
    let weight = RwSignal::new("68,5".to_string());
    let born = RwSignal::new("1990".to_string());
    // An app's own number behind a whole-number field: its setter takes only a text that parses
    // and ignores the rest.
    let portions = RwSignal::new(4_u32);
    let portions_bind = Bind::new(
        Signal::derive(move || portions.get().to_string()),
        move |text: String| {
            if let Ok(n) = text.parse::<u32>() {
                portions.set(n);
            }
        },
    );
    let notes = RwSignal::new("First line".to_string());
    let grow = RwSignal::new(String::new());
    let place = RwSignal::new(Some(1_u8));
    let fixed = RwSignal::new(Some(2_u8));
    let remind = RwSignal::new(true);
    let dark = RwSignal::new(false);
    let agree = RwSignal::new(false);
    let agree_error = RwSignal::new(None::<String>);
    let locked_switch = RwSignal::new(true);
    let places = || {
        vec![
            (1_u8, "Home".to_string()),
            (2, "Work".to_string()),
            (3, "Elsewhere".to_string()),
        ]
    };
    view! {
        {state(
            "text",
            view! {
                <TextField label="Name" bind=name kind=TextKind::Plain placeholder="A short name" />
            },
        )}
        {state(
            "text-help-error",
            view! {
                <TextField
                    label="Title"
                    bind=title
                    required=true
                    help="As it shows in the list."
                    error="The title is too long."
                />
            },
        )}
        {state(
            "text-check",
            view! {
                <TextField label="Shop" bind=shop required=true error=shop_error id="shop-field" />
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        on:click=move |_| {
                            let empty = shop.get_untracked().trim().is_empty();
                            shop_error.set(empty.then(|| "Name the shop.".to_string()));
                        }
                    >
                        "Check"
                    </button>
                </div>
            },
        )}
        {state(
            "text-kinds",
            view! {
                <div class="fields">
                    <TextField label="E-mail" bind=mail kind=TextKind::Email />
                    <TextField label="Password" bind=password kind=TextKind::Password />
                    <TextField label="Web address" bind=url kind=TextKind::Url />
                    <TextField label="Phone" bind=tel kind=TextKind::Tel />
                    <TextField label="Day" bind=day kind=TextKind::Date />
                    <TextField label="Time" bind=time kind=TextKind::Time />
                </div>
            },
        )}
        {state(
            "fields-side-by-side",
            view! {
                <div class="gallery-pair">
                    <NumberField label="Height" bind=height unit="cm" />
                    <NumberField label="Weight" bind=weight decimal=true unit="kg" />
                    <NumberField label="Year of birth" bind=born />
                </div>
            },
        )}
        {state(
            "text-disabled-readonly",
            view! {
                <TextField label="Locked" bind=locked disabled=true />
                <TextField label="Filled in" bind=filled readonly=true help="The app sets it." />
            },
        )}
        {state(
            "text-limit-enter",
            view! {
                <TextField
                    label="Quick add"
                    bind=quick
                    maxlength=12
                    id="quick-add"
                    help="Enter adds it; at most 12 characters."
                    on_enter=Callback::new(move |text: String| {
                        if !text.trim().is_empty() {
                            added.update(|list| list.push(text));
                            quick.set(String::new());
                        }
                    })
                />
                <p class="muted">{move || format!("Added: {}", added.get().join(", "))}</p>
            },
        )}
        {state(
            "number",
            view! { <NumberField label="Amount" bind=amount decimal=true placeholder="0,0" /> },
        )}
        {state(
            "number-unit-negative",
            view! {
                <NumberField
                    label="Change"
                    bind=change
                    decimal=true
                    negative=true
                    unit="kg"
                    id="change-field"
                    help="A loss is negative."
                />
            },
        )}
        // 0.7.0: a step and a range make the arrow keys step the number (Shift: ten steps),
        // through the bind and kept within the range; the range shows in the help line.
        {state(
            "number-step",
            view! {
                <NumberField
                    label="Plate weight"
                    bind=plates
                    decimal=true
                    unit="kg"
                    step=2.5
                    min=0.0
                    max=300.0
                    show_range=true
                    id="plates-field"
                />
                <p class="muted" id="plates-value">{move || plates.get()}</p>
            },
        )}
        // The comma the person typed stays a comma; the step has two decimals.
        {state(
            "number-step-comma",
            view! {
                <NumberField
                    label="Ratio"
                    bind=ratio
                    decimal=true
                    step=0.25
                    min=0.0
                    id="ratio-field"
                    help="Steps of a quarter."
                />
                <p class="muted" id="ratio-value">{move || ratio.get()}</p>
            },
        )}
        // A whole number with a range only: a step of one; on_change runs for every key.
        {state(
            "number-step-whole",
            view! {
                <NumberField
                    label="Rounds"
                    bind=rounds
                    min=1.0
                    max=12.0
                    show_range=true
                    id="rounds-field"
                    on_change=Callback::new(move |_: String| stepped.update(|n| *n += 1))
                />
                <p class="muted" id="rounds-changes">{move || stepped.get()}</p>
            },
        )}
        {state(
            "number-whole",
            view! {
                <NumberField label="Servings" bind=servings id="servings-field" />
                <p class="muted" id="servings-value">{move || servings.get()}</p>
            },
        )}
        {state(
            "number-whole-parsed",
            view! {
                <NumberField label="Portions" bind=portions_bind id="portions-field" />
                <p class="muted" id="portions-value">{move || portions.get()}</p>
            },
        )}
        {state("textarea", view! { <TextArea label="Notes" bind=notes /> })}
        {state(
            "textarea-grow",
            view! { <TextArea label="A line that grows" bind=grow grow=true /> },
        )}
        {state(
            "select",
            view! { <Select label="Place" options=places() bind=place none="None" /> },
        )}
        {state(
            "select-disabled",
            view! { <Select label="Fixed place" options=places() bind=fixed disabled=true /> },
        )}
        {state("checkbox", view! { <Checkbox label="Remind me" bind=remind /> })}
        {state(
            "switch",
            view! {
                <Checkbox
                    label="Dark mode on this device"
                    bind=dark
                    switch=true
                    help="Only here."
                />
            },
        )}
        {state(
            "checkbox-required",
            view! {
                <Checkbox label="I read the rules" bind=agree required=true error=agree_error />
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        on:click=move |_| {
                            agree_error
                                .set((!agree.get_untracked()).then(|| "Tick the box first.".to_string()));
                        }
                    >
                        "Go on"
                    </button>
                </div>
            },
        )}
        {state(
            "switch-disabled",
            view! { <Checkbox label="Locked switch" bind=locked_switch switch=true disabled=true /> },
        )}
        {state(
            "own-control",
            view! {
                <Field
                    label="Colour"
                    id="colour-field"
                    help="A control of the app's own in the field's frame."
                >
                    <input
                        id="colour-field"
                        class="input"
                        type="color"
                        value="#2f6b3a"
                        aria-describedby=described_by("colour-field", true, false)
                    />
                </Field>
            },
        )}
    }
    .into_any()
}

/// One row of the steps editor: its key and its text.
type Step = (u32, String);

/// A [`Bind`] onto the text of the step `key` in `steps`.
fn step_text(steps: RwSignal<Vec<Step>>, key: u32) -> Bind<String> {
    Bind::new(
        Signal::derive(move || {
            steps.with(|list| {
                list.iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, text)| text.clone())
                    .unwrap_or_default()
            })
        }),
        move |text: String| {
            steps.update(|list| {
                if let Some(step) = list.iter_mut().find(|(k, _)| *k == key) {
                    step.1 = text;
                }
            })
        },
    )
}

/// The steps editor of the label-aside state: each row a text field with a remove button beside
/// its label.
#[component]
fn StepsEditor(steps: RwSignal<Vec<Step>>) -> impl IntoView {
    let position = move |key: u32| {
        steps.with(|list| list.iter().position(|(k, _)| *k == key).unwrap_or(0) + 1)
    };
    let keys = move || {
        let keys: Vec<u32> = steps.with(|list| list.iter().map(|(key, _)| *key).collect());
        keys
    };
    view! {
        <div class="fields" id="steps">
            <For
                each=keys
                key=|key| *key
                children=move |key| {
                    let label = Signal::derive(move || format!("Step {}", position(key)));
                    view! {
                        <TextField
                            label=label
                            bind=step_text(steps, key)
                            id=format!("step-{key}")
                            label_aside=move || {
                                view! {
                                    <Button
                                        label="Remove"
                                        kind=ButtonKind::DangerText
                                        aria_label=Signal::derive(move || {
                                            Some(format!("Remove step {}", position(key)))
                                        })
                                        on_click=Callback::new(move |_| {
                                            steps.update(|list| list.retain(|(k, _)| *k != key))
                                        })
                                    />
                                }
                            }
                        />
                    }
                }
            />
        </div>
    }
}

fn fields_more() -> AnyView {
    let pause = RwSignal::new("2026-03-14".to_string());
    let alarm = RwSignal::new("07:30".to_string());
    let code = RwSignal::new("12".to_string());
    let search = RwSignal::new(String::new());
    let shown = RwSignal::new(false);
    let next_shown = RwSignal::new(false);
    let answer = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let size = RwSignal::new(None::<String>);
    let agree = RwSignal::new(false);
    let sent = RwSignal::new(false);
    let voice = RwSignal::new(Some("tenor".to_string()));
    let first = RwSignal::new(Some("ok".to_string()));
    let second = RwSignal::new(Some("no".to_string()));
    let point = RwSignal::new(false);
    let steps = RwSignal::new(vec![
        (1_u32, "Chop the onions".to_string()),
        (2, "Fry the onions".to_string()),
        (3, "Add the rice".to_string()),
    ]);
    let shop = RwSignal::new(String::new());
    let amount = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let day = RwSignal::new(String::new());
    let commits = RwSignal::new(Vec::<String>::new());
    let commit = move |what: &'static str| {
        Callback::new(move |text: String| commits.update(|c| c.push(format!("{what}: {text}"))))
    };
    let title = RwSignal::new("Soup".to_string());
    let place = RwSignal::new(String::new());
    let remind = RwSignal::new(true);
    let after = RwSignal::new(String::new());
    let sizes = || {
        vec![
            ("s".to_string(), "Small".to_string()),
            ("m".to_string(), "Medium".to_string()),
        ]
    };
    let results = || {
        vec![
            ("ok".to_string(), "Worked".to_string()),
            ("no".to_string(), "Failed".to_string()),
        ]
    };
    let voices = vec![
        (
            "Stock".to_string(),
            vec![
                ("alto".to_string(), "Alto".to_string()),
                ("tenor".to_string(), "Tenor".to_string()),
            ],
        ),
        (
            "Own".to_string(),
            vec![(
                "mine".to_string(),
                "Mine, a voice with a long name that wraps".to_string(),
            )],
        ),
    ];
    view! {
        {state(
            "date-range",
            view! {
                <div class="fields">
                    <TextField
                        label="Pause until"
                        bind=pause
                        kind=TextKind::Date
                        min="2026-03-01"
                        max="2026-12-31"
                        help="At most until the end of the year."
                        id="pause-field"
                    />
                    <TextField
                        label="Alarm"
                        bind=alarm
                        kind=TextKind::Time
                        min="06:00"
                        max="10:00"
                        id="alarm-field"
                    />
                </div>
            },
        )}
        {state(
            "keyboard",
            view! {
                <div class="fields">
                    <TextField
                        label="Code"
                        bind=code
                        maxlength=6
                        inputmode="numeric"
                        enterkeyhint="go"
                        id="code-field"
                    />
                    <TextField
                        label="Search the shop"
                        bind=search
                        kind=TextKind::Plain
                        inputmode="search"
                        enterkeyhint="search"
                    />
                </div>
            },
        )}
        {state(
            "autofocus",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        id="show-answer"
                        on:click=move |_| shown.set(true)
                    >
                        "Answer"
                    </button>
                </div>
                <Show when=move || shown.get()>
                    <TextArea label="Your answer" bind=answer autofocus=true id="answer-field" />
                </Show>
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        id="show-next"
                        on:click=move |_| next_shown.set(true)
                    >
                        "Next step"
                    </button>
                </div>
                <Show when=move || next_shown.get()>
                    <Button label="Send the answer" autofocus=true id="next-action" />
                </Show>
            },
        )}
        {state(
            "native-required",
            view! {
                <form
                    id="native-form"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        sent.set(true);
                    }
                >
                    <div class="fields">
                        <TextField
                            label="Name"
                            bind=name
                            native_required=true
                            name="name"
                            id="native-name"
                        />
                        <Select
                            label="Size"
                            options=sizes()
                            bind=size
                            none="Choose"
                            native_required=true
                            id="native-size"
                        />
                        <Checkbox
                            label="I read the rules"
                            bind=agree
                            native_required=true
                            id="native-agree"
                        />
                    </div>
                    <div class="btn-row">
                        <button class="btn primary" type="submit" id="native-send">
                            "Send"
                        </button>
                    </div>
                    <p class="muted" id="native-sent">
                        {move || if sent.get() { "Sent." } else { "Not sent yet." }}
                    </p>
                </form>
            },
        )}
        {state(
            "select-groups",
            view! {
                <Select
                    label="Voice"
                    options=vec![("auto".to_string(), "Automatic".to_string())]
                    groups=voices
                    bind=voice
                    id="voice-field"
                />
                <p class="muted" id="voice-value">{move || voice.get().unwrap_or_default()}</p>
            },
        )}
        {state(
            "select-hidden-label",
            view! {
                <p class="muted">"Results of the two tries (one heading names both selects):"</p>
                <div class="gallery-pair">
                    <Select
                        label="First try"
                        options=results()
                        bind=first
                        hide_label=true
                        id="first-try"
                    />
                    <Select
                        label="Second try"
                        options=results()
                        bind=second
                        hide_label=true
                        id="second-try"
                    />
                </div>
            },
        )}
        {state(
            "checkbox-label-view",
            view! {
                <Checkbox bind=point id="point-field">
                    "H"
                    <sub>"2"</sub>
                    "O boils at 100 °C"
                </Checkbox>
            },
        )}
        {state("label-aside", view! { <StepsEditor steps=steps /> })}
        {state(
            "on-change",
            view! {
                <div class="fields">
                    <TextField
                        label="Shop"
                        bind=shop
                        on_change=Callback::new(move |text: String| {
                            shop.set(text.trim().to_string());
                            commits.update(|c| c.push(format!("text: {}", text.trim())));
                        })
                        help="Trimmed when you leave the field."
                        id="commit-text"
                    />
                    <NumberField
                        label="Amount"
                        bind=amount
                        decimal=true
                        on_change=commit("number")
                        id="commit-number"
                    />
                    <TextArea label="Note" bind=note on_change=commit("area") id="commit-area" />
                    <TextField
                        label="Day"
                        bind=day
                        kind=TextKind::Date
                        on_change=commit("day")
                        id="commit-day"
                    />
                </div>
                <p class="muted" id="commits">{move || commits.get().join(" | ")}</p>
            },
        )}
        {state(
            "stack-spacing",
            view! {
                <div class="fields" id="stack">
                    <TextField
                        label="Title"
                        bind=title
                        help="As it shows in the list."
                        id="stack-title"
                    />
                    <TextField label="Place" bind=place id="stack-place" />
                    <Checkbox label="Remind me" bind=remind help="On this device." id="stack-remind" />
                    <TextField label="After that" bind=after id="stack-after" />
                </div>
            },
        )}
        {state(
            "page-class",
            view! {
                <Page class="gallery-own-screen">
                    <p>"This page frame carries the app's own class: div.page.gallery-own-screen."</p>
                </Page>
            },
        )}
    }
    .into_any()
}

fn toasts_top() -> AnyView {
    let toasts = Toasts::new();
    provide_context(toasts);
    view! {
        {state(
            "top-offset",
            view! {
                <p class="muted">
                    "An app with a sticky header of its own sets the header's height as --toasts-top on :root; here a wrapper sets 56 px, so the toasts at the top start 56 px lower than they would."
                </p>
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-show="top"
                        on:click=move |_| {
                            toasts.show("Saved, below the header.", Vec::new(), false, None, 0);
                        }
                    >
                        "Show a toast at the top"
                    </button>
                </div>
                <div style=("--toasts-top", "56px")>
                    <ToastArea place=ToastPlace::Top />
                </div>
            },
        )}
    }
    .into_any()
}

/// The page a shell link leads to: its `p` query value.
fn page_of(href: &str) -> Option<&str> {
    href.split("?p=")
        .nth(1)
        .and_then(|rest| rest.split('&').next())
}

/// The shell page's rule for the current entry: the link's `p` is the path.
fn on_page(href: &str, path: &str) -> bool {
    page_of(href).is_some_and(|p| path.strip_prefix('/') == Some(p))
}

fn shell() -> AnyView {
    let query = use_query_map();
    let page = Memo::new(move |_| {
        query
            .read()
            .get("p")
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| "today".to_string())
    });
    // The links keep the gallery's switches.
    let keep: String = {
        let q = query.read_untracked();
        ["scheme", "palette", "lang"]
            .into_iter()
            .filter_map(|key| q.get(key).map(|value| format!("&{key}={value}")))
            .collect()
    };
    let href = move |p: &str| format!("/existing/shell?p={p}{keep}");
    // `?long=1`: two labels longer than a tab of a small phone is wide. `?long=de` (0.5.1): an
    // app's German tab bar, whose "Einstellungen" broke as "Einstellung" / "en" at 320 and 360 px.
    // `?long=seven` (0.5.1): seven tabs with icons and short German words; the icon's pill made
    // every tab at least 52 px wide from 360 px up, so 7 x 52 px ran off a 360 px phone.
    let long = query.read_untracked().get("long");
    let seven = long.as_deref() == Some("seven");
    let [today, lists, notes, people, settings] = match long.as_deref() {
        Some("de") => ["Heute", "Workouts", "Übungen", "Verlauf", "Einstellungen"],
        Some("seven") => ["Woche", "Kauf", "Koch", "Plan", "Profil"],
        Some(_) => ["Today", "Lists", "Notes", "Notifications", "Achievements"],
        None => ["Today", "Lists", "Notes", "People", "Settings"],
    };
    let more = if seven {
        vec![
            NavLink::new(href("shake"), "Shake").with_icon(Icon::Bottle),
            NavLink::new(href("info"), "Infos").with_icon(Icon::Info),
        ]
    } else {
        Vec::new()
    };
    let mut nav = vec![
        NavLink::new(href("today"), today).with_icon(Icon::Calendar),
        NavLink::new(href("lists"), lists)
            .with_icon(Icon::Check)
            .with_heading("Planning"),
        NavLink::new(href("notes"), notes).with_icon(Icon::Edit),
        NavLink::new(href("people"), people).with_icon(Icon::People),
        NavLink::new(href("settings"), settings)
            .with_icon(Icon::Sliders)
            .with_separator(),
    ];
    nav.extend(more);
    let title = Signal::derive(move || {
        match page.get().as_str() {
            "lists" => "Lists",
            "notes" => "Notes",
            "people" => "People",
            "settings" => "Settings",
            _ => "Today",
        }
        .to_string()
    });
    let notes_link = href("notes");
    view! {
        <Shell
            app="Planner"
            nav=nav
            path=Signal::derive(move || format!("/{}", page.get()))
            current=on_page
            brand_icon=Icon::Book
            title=title
        >
            <Page>
                <h1>{move || title.get()}</h1>
                {state(
                    "content",
                    view! {
                        <p>
                            "The shell of an app: the skip link, the navigation (a tab bar on a phone, a side navigation with a section heading and a line from 900 px) and main. A link moves the focus to main and sets the document's title."
                        </p>
                        <p>
                            <a href=notes_link data-go="notes">
                                "Go to the notes"
                            </a>
                        </p>
                    },
                )}
            </Page>
        </Shell>
    }
    .into_any()
}

fn icons() -> AnyView {
    view! {
        {state(
            "all",
            view! {
                <dl class="kv">
                    {Icon::ALL
                        .into_iter()
                        .map(|which| {
                            view! {
                                <div>
                                    <dt>{format!("{which:?}")}</dt>
                                    <dd>{icon(which)}</dd>
                                </div>
                            }
                        })
                        .collect_view()}
                </dl>
            },
        )}
    }
    .into_any()
}

/// A form in a sheet that holds the sheet open while it has unsaved changes.
#[component]
fn GuardedForm(unsaved: RwSignal<bool>, told: RwSignal<bool>) -> impl IntoView {
    if let Some(guard) = use_context::<BackGuard>() {
        guard.set(move || unsaved.get_untracked(), move || told.set(true));
        on_cleanup(move || guard.clear());
    }
    view! {
        <Checkbox label="Unsaved changes" bind=unsaved />
        <Show when=move || told.get()>
            <p class="note" role="status">
                "Save or discard the changes first."
            </p>
        </Show>
    }
}

fn layers() -> AnyView {
    let panel = RwSignal::new(false);
    let picker = RwSignal::new(false);
    back_closes(panel);
    back_closes(picker);
    let form = RwSignal::new(false);
    let unsaved = RwSignal::new(false);
    let told = RwSignal::new(false);
    let then_open = RwSignal::new(false);
    back_closes(then_open);
    let after = RwSignal::new("Not yet.".to_string());
    view! {
        {state(
            "nested",
            view! {
                <button class="btn" type="button" data-open="panel" on:click=move |_| panel.set(true)>
                    "Open the panel"
                </button>
                <Show when=move || panel.get()>
                    <div class="card" data-layer="panel">
                        <p>"The panel. The back gesture closes what is on top first."</p>
                        <button
                            class="btn"
                            type="button"
                            data-open="picker"
                            on:click=move |_| picker.set(true)
                        >
                            "Open the picker"
                        </button>
                        <Show when=move || picker.get()>
                            <div class="card" data-layer="picker">
                                <p>"The picker, above the panel."</p>
                                <button
                                    class="btn"
                                    type="button"
                                    data-close="picker"
                                    on:click=move |_| picker.set(false)
                                >
                                    "Close the picker"
                                </button>
                            </div>
                        </Show>
                        <button
                            class="btn"
                            type="button"
                            data-close="panel"
                            on:click=move |_| panel.set(false)
                        >
                            "Close the panel"
                        </button>
                    </div>
                </Show>
            },
        )}
        {state(
            "guarded",
            view! {
                <button
                    class="btn"
                    type="button"
                    data-open="form"
                    on:click=move |_| {
                        told.set(false);
                        form.set(true);
                    }
                >
                    "Open a form"
                </button>
                <Sheet open=form title="A form" back_closes=true>
                    <GuardedForm unsaved told />
                </Sheet>
            },
        )}
        {state(
            "close-then",
            view! {
                <button class="btn" type="button" data-open="then" on:click=move |_| then_open.set(true)>
                    "Open a layer"
                </button>
                <Show when=move || then_open.get()>
                    <div class="card" data-layer="then">
                        <button
                            class="btn"
                            type="button"
                            data-close="then"
                            on:click=move |_| {
                                close_then(
                                    then_open,
                                    move || after.set("Ran after the step back.".to_string()),
                                )
                            }
                        >
                            "Close and go on"
                        </button>
                    </div>
                </Show>
                <p class="muted">{move || after.get()}</p>
            },
        )}
    }
    .into_any()
}
