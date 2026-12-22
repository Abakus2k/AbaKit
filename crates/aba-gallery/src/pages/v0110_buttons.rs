//! The gallery pages of 0.11.0 for buttons, menus and loading more: the count on an icon button,
//! a link with a face of its own, busy buttons and file pickers (`/widgets/buttons-v0110`), the
//! menu's links, choices and history (`/widgets/menu-v0110`) and a list whose next page fails to
//! load (`/widgets/load-failed`). What the demos did is written into `data-*` attributes, which the
//! browser tests read.

use std::time::Duration;

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![
            PageDef {
                slug: "buttons-v0110",
                title: "Count badge, link face, busy buttons",
                about: "0.11.0: a count on an icon button, a description, a link with markup as its face; busy buttons and file pickers that keep the focus.",
                frame: Frame::Gallery,
                view: buttons,
            },
            PageDef {
                slug: "menu-v0110",
                title: "Menu links, choices and back",
                about: "0.11.0: a menu with a link and one choice of several; an item that navigates or opens a sheet; a menu with nothing to choose.",
                frame: Frame::Gallery,
                view: menus,
            },
            PageDef {
                slug: "load-failed",
                title: "A next page that does not load",
                about: "0.11.0: after a failed load nothing is asked for by itself and the button offers another try.",
                frame: Frame::Gallery,
                view: load_failed,
            },
        ],
        _ => Vec::new(),
    }
}

fn count(n: RwSignal<u32>) -> Callback<()> {
    Callback::new(move |()| n.update(|n| *n += 1))
}

fn buttons() -> AnyView {
    view! {
        {state("badge", badge())}
        {state("face", face())}
        {state("busy", busy())}
        {state("gone", gone())}
    }
    .into_any()
}

/// A count that grows with each press and is emptied by the hold.
fn badge() -> impl IntoView {
    let waiting = RwSignal::new(0_u32);
    let held = RwSignal::new(0_u32);
    let many = RwSignal::new(120_u32);
    view! {
        <div class="btn-row">
            <IconButton
                id="make"
                icon=Icon::Image
                label="Make a picture"
                badge=waiting
                description="Hold for the settings."
                on_click=count(waiting)
                on_long_press=Callback::new(move |()| held.update(|n| *n += 1))
                haspopup=Haspopup::Dialog
            />
            <IconButton
                id="many"
                icon=Icon::Image
                label="Pictures"
                badge=many
                badge_label="{n} pictures to come"
                on_click=count(many)
            />
            <Button label="Empty it" on_click=Callback::new(move |()| waiting.set(0)) id="empty" />
        </div>
        <p data-held=move || held.get().to_string()>"Held: " {move || held.get()}</p>
    }
}

fn face() -> impl IntoView {
    let to = RwSignal::new("#one".to_string());
    view! {
        <LinkButton
            id="face"
            href=to
            label="Centre of mass l SP of a long calculation with a name that does not fit"
            kind=ButtonKind::Primary
            size=ButtonSize::Big
            icon=Icon::ChevronRight
        >
            "Centre of mass l"
            <sub>"SP"</sub>
            " of a long calculation with a name that does not fit on one line of a small phone"
        </LinkButton>
        <p>
            <Button id="turn" label="Another address" on_click=Callback::new(move |()| to.set("#two".to_string())) />
        </p>
    }
}

/// Everything that can be busy, held by one signal. A form counts what reaches it; the test ends
/// the work through `#finish`.
fn busy() -> impl IntoView {
    let busy = RwSignal::new(false);
    let presses = RwSignal::new(0_u32);
    let sent = RwSignal::new(0_u32);
    let holds = RwSignal::new(0_u32);
    let picked = RwSignal::new(0_u32);
    let save = Callback::new(move |()| {
        presses.update(|n| *n += 1);
    });
    view! {
        <form
            on:submit=move |ev| {
                ev.prevent_default();
                sent.update(|n| *n += 1);
                busy.set(true);
            }
        >
            <label class="field" for="name">"Name"</label>
            <input class="input" id="name" name="name" type="text" />
            <div class="btn-row">
                <Button
                    id="save"
                    label="Save"
                    kind=ButtonKind::Primary
                    icon=Icon::Check
                    submit=true
                    busy=busy
                    on_click=save
                />
            </div>
        </form>
        <div class="btn-row">
            <IconButton
                id="upload"
                icon=Icon::ArrowUp
                label="Upload"
                busy=busy
                on_click=save
                on_long_press=Callback::new(move |()| holds.update(|n| *n += 1))
            />
            <FilePicker
                label="Choose a picture"
                busy=busy
                on_files=Callback::new(move |_: Vec<web_sys::File>| picked.update(|n| *n += 1))
            />
            <FileButton
                label="Import"
                busy=busy
                on_file=Callback::new(move |_: ImportedFile| picked.update(|n| *n += 1))
            />
        </div>
        <FileDrop
            busy=busy
            on_files=Callback::new(move |_: Vec<PickedFile>| picked.update(|n| *n += 1))
        />
        <p>
            <Button id="start" label="Start the work" on_click=Callback::new(move |()| busy.set(true)) />
            <Button id="finish" label="End the work" on_click=Callback::new(move |()| busy.set(false)) />
        </p>
        <p
            id="busy-log"
            data-presses=move || presses.get().to_string()
            data-sent=move || sent.get().to_string()
            data-holds=move || holds.get().to_string()
            data-picked=move || picked.get().to_string()
        >
            {move || format!("Presses {}, sent {}", presses.get(), sent.get())}
        </p>
    }
}

/// File controls inside a part of the page that can be closed while they read.
fn gone() -> impl IntoView {
    let open = RwSignal::new(true);
    let got = RwSignal::new(0_u32);
    view! {
        <Show when=move || open.get()>
            <div id="closing">
                <FileDrop on_files=Callback::new(move |_: Vec<PickedFile>| got.update(|n| *n += 1)) />
                <FileButton
                    label="Import a file"
                    on_file=Callback::new(move |_: ImportedFile| got.update(|n| *n += 1))
                />
            </div>
        </Show>
        <p>
            <Button id="close-part" label="Close" on_click=Callback::new(move |()| open.set(false)) />
            <Button id="open-part" label="Open" on_click=Callback::new(move |()| open.set(true)) />
        </p>
        <p id="got" data-got=move || got.get().to_string()>{move || format!("Got {}", got.get())}</p>
    }
}

fn menus() -> AnyView {
    let chosen = RwSignal::new(String::new());
    let by_name = RwSignal::new(true);
    let sheet = RwSignal::new(false);
    // Something the items read, so that the page can have them made again.
    let version = RwSignal::new(0_u32);
    let second = RwSignal::new(false);
    let pick = move |what: &'static str| Callback::new(move |()| chosen.set(what.to_string()));
    let items = Signal::derive(move || {
        version.track();
        vec![
            MenuItem::new("Edit", pick("edit")).icon(Icon::Edit),
            MenuItem::new("Copy", pick("copy")).at_once(),
            MenuItem::link("All buttons", "/widgets/buttons-v0110"),
            MenuItem::link("Old buttons", "/widgets/buttons-v090").disabled(true),
            MenuItem::new("By name", Callback::new(move |()| by_name.set(true)))
                .checked(by_name.get()),
            MenuItem::new("By date", Callback::new(move |()| by_name.set(false)))
                .checked(!by_name.get()),
            // A choice that changes the address at once, as a router's navigation does.
            MenuItem::new(
                "Next page",
                Callback::new(move |()| {
                    if let Ok(history) = window().history() {
                        let _ = history.push_state_with_url(
                            &wasm_bindgen::JsValue::NULL,
                            "",
                            Some("/widgets/menu-v0110?page=2"),
                        );
                    }
                    chosen.set("next".to_string());
                }),
            ),
            // A choice that opens a sheet: a layer of the history of its own.
            MenuItem::new("Delete", Callback::new(move |()| sheet.set(true))).danger(),
        ]
    });
    let off = vec![
        MenuItem::new("Share", pick("share")).disabled(true),
        MenuItem::new("Print", pick("print")).disabled(true),
    ];
    view! {
        {state(
            "chosen",
            view! { <p data-chosen=move || chosen.get()>{move || format!("Chosen: {}", chosen.get())}</p> },
        )}
        // What stands outside the menus: a link the router follows, a button that opens a sheet.
        {state(
            "outside",
            view! {
                <p>
                    <a id="outside-link" href="/widgets/buttons-v0110">"To the buttons"</a>
                </p>
                <div class="btn-row">
                    <Button
                        id="outside-sheet"
                        label="Open a sheet from here"
                        on_click=Callback::new(move |()| sheet.set(true))
                    />
                    <Button
                        id="rebuild"
                        label="Make the items again"
                        on_click=Callback::new(move |()| version.update(|n| *n += 1))
                    />
                </div>
            },
        )}
        {state(
            "menu-all",
            view! {
                <div class="btn-row">
                    <ActionMenu trigger_label="Recipe actions" items=items />
                </div>
            },
        )}
        {state(
            "menu-off",
            view! {
                <div class="btn-row">
                    <ActionMenu trigger_label="Nothing to choose" items=off />
                    <Button id="after" label="After the menu" />
                </div>
            },
        )}
        <Sheet open=sheet title="Delete the recipe?" back_closes=true>
            <p>"The sheet a menu item opened."</p>
        </Sheet>
        {state(
            "menu-in-sheet",
            view! {
                <Button label="Open the sheet" on_click=Callback::new(move |()| second.set(true)) />
                <Sheet open=second title="A sheet with a menu" back_closes=true>
                    <ActionMenu
                        trigger_label="Sheet menu"
                        items=vec![MenuItem::new("Share", pick("share"))]
                    />
                </Sheet>
            },
        )}
    }
    .into_any()
}

fn load_failed() -> AnyView {
    let rows = RwSignal::new(3_u32);
    let calls = RwSignal::new(0_u32);
    let loading = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let broken = RwSignal::new(true);
    let load = Callback::new(move |()| {
        calls.update(|n| *n += 1);
        failed.set(false);
        loading.set(true);
        set_timeout(
            move || {
                if broken.get_untracked() {
                    failed.try_set(true);
                } else {
                    rows.try_update(|n| *n += 30);
                }
                loading.try_set(false);
            },
            Duration::from_millis(60),
        );
    });
    view! {
        <div class="btn-row">
            <Button id="mend" label="The network is back" on_click=Callback::new(move |()| broken.set(false)) />
            <Button id="forget" label="Forget the failure" on_click=Callback::new(move |()| failed.set(false)) />
        </div>
        <p id="load-log" data-calls=move || calls.get().to_string() data-rows=move || rows.get().to_string()>
            {move || format!("Asked {} times", calls.get())}
        </p>
        <ul class="rows">
            {move || {
                (1..=rows.get()).map(|n| view! { <li class="row">"Row " {n}</li> }).collect_view()
            }}
        </ul>
        <ScrollMore
            on_more=load
            busy=loading
            failed=failed
            done=Signal::derive(move || rows.get() > 90)
        />
    }
    .into_any()
}
