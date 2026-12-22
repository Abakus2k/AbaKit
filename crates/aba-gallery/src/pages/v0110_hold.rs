//! The gallery page of the held button of 0.11.0: what it tells the page (`on_start`,
//! `on_release`), the key that holds it from anywhere, the gap, the large size and the rehearsal.
//! Each state with a log says in order what ran. `pages(area)` returns the page this file adds.

use std::time::Duration;

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![PageDef {
            slug: "hold",
            title: "Held button",
            about: "0.11.0: a held button that tells its start and its letting go, a key from anywhere, a gap, a large size and a rehearsal.",
            frame: Frame::Gallery,
            view: hold,
        }],
        _ => Vec::new(),
    }
}

/// What a button told the page, in order, and how long its last hold was.
#[derive(Clone, Copy)]
struct Log {
    said: RwSignal<Vec<&'static str>>,
    lasted: RwSignal<Option<Duration>>,
}

impl Log {
    fn new() -> Log {
        Log {
            said: RwSignal::new(Vec::new()),
            lasted: RwSignal::new(None),
        }
    }

    fn say(self, what: &'static str) -> Callback<()> {
        Callback::new(move |()| self.said.update(|all| all.push(what)))
    }

    fn released(self) -> Callback<Duration> {
        Callback::new(move |held| {
            self.lasted.set(Some(held));
            self.said.update(|all| all.push("release"));
        })
    }

    fn view(self, id: &'static str) -> impl IntoView {
        view! {
            <p class="hint">
                "Log: "
                <span
                    id=id
                    data-lasted=move || {
                        self.lasted.get().map(|held| held.as_millis().to_string())
                    }
                >
                    {move || self.said.with(|all| all.join(" "))}
                </span>
            </p>
        }
    }
}

fn flip(on: RwSignal<bool>) -> Callback<()> {
    Callback::new(move |()| on.update(|on| *on = !*on))
}

fn hold() -> AnyView {
    view! {
        {state("events", events())}
        {state("confirm", confirm())}
        {state("key", key())}
        {state("gap", gap())}
        {state("huge", huge())}
        {state("practice", practice())}
        {state("gone", gone())}
        {state("in-sheet", in_sheet())}
        {state("any", any())}
    }
    .into_any()
}

/// Every way a hold ends, with the switches a test or a person flips meanwhile.
fn events() -> impl IntoView {
    let log = Log::new();
    let (disabled, busy, fieldset) = (
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
    );
    let (shown, other) = (RwSignal::new(true), RwSignal::new(false));
    let label = Signal::derive(move || {
        if other.get() {
            "Close the valve"
        } else {
            "Open the valve"
        }
        .to_string()
    });
    view! {
        <fieldset disabled=move || fieldset.get()>
            <legend>"Valve"</legend>
            {move || {
                shown
                    .get()
                    .then(|| {
                        view! {
                            <HoldButton
                                id="ev"
                                label=label
                                hold_ms=1500
                                disabled=disabled
                                busy=busy
                                on_start=log.say("start")
                                on_hold=log.say("hold")
                                on_release=log.released()
                            />
                        }
                    })
            }}
        </fieldset>
        {log.view("ev-log")}
        <div class="btn-row">
            <Button id="ev-disabled" label="Off" on_click=flip(disabled) />
            <Button id="ev-busy" label="Busy" on_click=flip(busy) />
            <Button id="ev-fieldset" label="Fieldset off" on_click=flip(fieldset) />
            <Button id="ev-shown" label="Remove" on_click=flip(shown) />
            <Button id="ev-label" label="Other label" on_click=flip(other) />
        </div>
    }
}

fn confirm() -> impl IntoView {
    let log = Log::new();
    let disabled = RwSignal::new(false);
    view! {
        <HoldButton
            id="ask"
            label="Start the pump"
            kind=ButtonKind::Danger
            hold_ms=1500
            confirm="The pump starts at once and fills the tank."
            disabled=disabled
            on_start=log.say("start")
            on_hold=log.say("hold")
            on_release=log.released()
        />
        {log.view("ask-log")}
        <Button id="ask-disabled" label="Off" on_click=flip(disabled) />
    }
}

/// The page-wide key, with everything that may have the focus meanwhile.
fn key() -> impl IntoView {
    let log = Log::new();
    let reach = use_keys_reach();
    let sheet = RwSignal::new(false);
    let ticked = RwSignal::new(false);
    let speed = RwSignal::new(3.0_f64);
    let (escaped, crossed, went) = (
        RwSignal::new(0_u32),
        RwSignal::new(0_u32),
        RwSignal::new(0_u32),
    );
    let count = |n: RwSignal<u32>| {
        move || {
            n.update(|n| *n += 1);
            true
        }
    };
    let shortcuts = vec![
        Shortcut::key("Escape", "leave", count(escaped)),
        Shortcut::key("x", "mark", count(crossed)),
        Shortcut::go("go on", count(went)),
    ];
    view! {
        <KeyboardShortcuts shortcuts />
        <HoldButton
            id="key-hold"
            label="Open the gate"
            detail="The water runs into the lower basin"
            hold_ms=1500
            hold_key="KeyE"
            on_start=log.say("start")
            on_hold=log.say("hold")
            on_release=log.released()
        />
        {log.view("key-log")}
        <p class="hint">
            "Keys reach the page: " <span id="reach">{move || reach.get().to_string()}</span>
            ". Shortcuts (Escape, x, Space): "
            <span id="escaped">{move || escaped.get()}</span> " "
            <span id="crossed">{move || crossed.get()}</span> " "
            <span id="went">{move || went.get()}</span>
        </p>
        <div class="fields">
            <label>
                <input
                    id="key-box"
                    type="checkbox"
                    prop:checked=move || ticked.get()
                    on:change=move |_| ticked.update(|on| *on = !*on)
                />
                " A box"
            </label>
            <label><input id="key-radio" type="radio" name="key-radio" /> " A choice"</label>
            <input
                id="key-slider"
                type="range"
                min="0"
                max="10"
                aria-label="A slider"
                prop:value=move || speed.get()
                on:input=move |ev| speed.set(event_target_value(&ev).parse().unwrap_or(3.0))
            />
            <input id="key-text" class="input" type="text" aria-label="A text" />
            <input id="key-number" class="input" type="number" aria-label="A number" />
            <select id="key-select" class="input" aria-label="A list">
                <option>"East"</option>
                <option>"West"</option>
            </select>
            <div id="key-edit" class="input" contenteditable="true" role="textbox" aria-label="A note"></div>
        </div>
        <Button id="key-sheet" label="Open a sheet" on_click=Callback::new(move |()| sheet.set(true)) />
        <Sheet open=sheet title="A sheet">
            <p>"No key of the page works now."</p>
        </Sheet>
    }
}

fn gap() -> impl IntoView {
    let log = Log::new();
    view! {
        <HoldButton
            id="gap-hold"
            label="Lower the crane"
            hold_ms=1500
            gap_ms=700
            hold_key="KeyG"
            on_start=log.say("start")
            on_hold=log.say("hold")
            on_release=log.released()
        />
        {log.view("gap-log")}
    }
}

fn huge() -> impl IntoView {
    let done = RwSignal::new(false);
    let label = Signal::derive(move || {
        if done.get() {
            "Open the gate again"
        } else {
            "Open the gate"
        }
        .to_string()
    });
    view! {
        <div id="huge-wide">
            <HoldButton
                id="huge"
                label=label
                detail="The water runs into the lower basin"
                holding_label="Keep holding"
                kind=ButtonKind::Danger
                size=ButtonSize::Huge
                on_hold=move |()| done.set(true)
            />
        </div>
        <div id="huge-third" style:width="34%" style:min-width="14rem">
            <HoldButton
                label="Stop"
                kind=ButtonKind::Primary
                size=ButtonSize::Huge
                on_hold=|()| {}
            />
        </div>
        <Button label="A plain button" size=ButtonSize::Huge />
    }
}

fn practice() -> impl IntoView {
    view! {
        <div class="btn-row">
            <HoldButton
                id="as-practice"
                label="Practice: start"
                kind=ButtonKind::Practice
                on_hold=|()| {}
            />
            <HoldButton id="as-danger" label="Start" kind=ButtonKind::Danger on_hold=|()| {} />
            <HoldButton id="as-off" label="Start" disabled=true on_hold=|()| {} />
            <Button label="Practice" kind=ButtonKind::Practice />
            <Button label="Practice, off" kind=ButtonKind::Practice disabled=true />
        </div>
        <div id="practice-area" class="practice-area">
            <p>"A rehearsal: nothing is started."</p>
            <HoldButton
                label="Practice: open the gate"
                detail="Nothing happens"
                holding_label="Keep holding"
                kind=ButtonKind::Practice
                size=ButtonSize::Huge
                on_hold=|()| {}
            />
        </div>
    }
}

/// A button that is gone once it acted; the focus goes to one that counts its clicks.
fn gone() -> impl IntoView {
    let shown = RwSignal::new(true);
    let clicks = RwSignal::new(0_u32);
    let next = move |()| {
        shown.set(false);
        if let Some(el) = document().get_element_by_id("next") {
            use leptos::wasm_bindgen::JsCast;
            let _ = el.unchecked_into::<leptos::web_sys::HtmlElement>().focus();
        }
    };
    view! {
        {move || {
            shown
                .get()
                .then(|| view! { <HoldButton id="gone" label="Finish" hold_ms=400 on_hold=next /> })
        }}
        <Button
            id="next"
            label="Next"
            on_click=Callback::new(move |()| clicks.update(|n| *n += 1))
        />
        <p class="hint">"Clicks: " <span id="next-clicks">{move || clicks.get()}</span></p>
    }
}

fn in_sheet() -> impl IntoView {
    let log = Log::new();
    let open = RwSignal::new(false);
    view! {
        <Button id="open-sheet" label="Open" on_click=Callback::new(move |()| open.set(true)) />
        {log.view("sheet-log")}
        <Sheet open=open title="The gate">
            <HoldButton
                id="sheet-hold"
                label="Open the gate"
                hold_ms=1500
                sheet_text="The water runs into the lower basin."
                on_start=log.say("start")
                on_hold=log.say("hold")
                on_release=log.released()
            />
        </Sheet>
    }
}

/// A quick one with every switch at once, for the test that does everything in any order.
fn any() -> impl IntoView {
    let log = Log::new();
    let (disabled, shown, asks) = (
        RwSignal::new(false),
        RwSignal::new(true),
        RwSignal::new(false),
    );
    view! {
        {move || {
            shown
                .get()
                .then(|| {
                    view! {
                        <HoldButton
                            id="any"
                            label="Ring the bell"
                            hold_ms=200
                            gap_ms=60
                            hold_key="KeyQ"
                            confirm=Signal::derive(move || {
                                if asks.get() { "It is loud." } else { "" }.to_string()
                            })
                            disabled=disabled
                            on_start=log.say("start")
                            on_hold=log.say("hold")
                            on_release=log.released()
                        />
                    }
                })
        }}
        {log.view("any-log")}
        <div class="btn-row">
            <Button id="any-disabled" label="Off" on_click=flip(disabled) />
            <Button id="any-shown" label="Remove" on_click=flip(shown) />
            <Button id="any-asks" label="Second step" on_click=flip(asks) />
        </div>
    }
}
