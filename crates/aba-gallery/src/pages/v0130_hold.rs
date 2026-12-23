//! The gallery page of the held button of 0.13.0: when the finger is off (`on_let_go`), a hold that the
//! program ends (`HoldControl`), and keys that pass an open sheet (`hold_key_over_sheets`,
//! `Shortcut::over_sheets`). Every button has a log of what it told the page. The switches have ids, so
//! a browser test can press them by script while a modal dialog covers them.

use std::time::Duration;

use aba_ui::*;
use leptos::html;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![PageDef {
            slug: "hold-keys",
            title: "Held button: let go, ended, and over a sheet",
            about: "0.13.0: a held button that says when the finger is off, that the program can end with a reason, and whose key passes an open sheet.",
            frame: Frame::Gallery,
            view: hold_keys,
        }],
        _ => Vec::new(),
    }
}

/// What a button told the page, in order, and what its last `end` answered.
#[derive(Clone, Copy)]
struct Log {
    said: RwSignal<Vec<&'static str>>,
}

impl Log {
    fn new() -> Log {
        Log {
            said: RwSignal::new(Vec::new()),
        }
    }

    fn say(self, what: &'static str) -> Callback<()> {
        Callback::new(move |()| self.said.update(|all| all.push(what)))
    }

    fn released(self) -> Callback<Duration> {
        Callback::new(move |_| self.said.update(|all| all.push("release")))
    }

    fn view(self, id: &'static str) -> impl IntoView {
        view! {
            <p class="hint">
                "Log: " <span id=id>{move || self.said.with(|all| all.join(" "))}</span>
            </p>
        }
    }
}

/// A button of the page that a test finds by its id.
fn act(id: &'static str, label: &'static str, run: impl Fn() + 'static) -> impl IntoView {
    view! {
        <button class="btn" type="button" id=id on:click=move |_| run()>
            {label}
        </button>
    }
}

fn flip(on: RwSignal<bool>) -> impl Fn() + 'static {
    move || on.update(|on| *on = !*on)
}

fn hold_keys() -> AnyView {
    view! {
        {state("let-go", let_go())}
        {state("ended", ended())}
        {state("refused", refused())}
        {state("over", over())}
        {state("one-key", one_key())}
        {state("cannot", cannot())}
        {state("escape", escape())}
        {state("folded", folded())}
        {state("any", any())}
    }
    .into_any()
}

/// When the finger is off.
fn let_go() -> AnyView {
    let (log, asked) = (Log::new(), Log::new());
    let (disabled, busy, other, shown) = (
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(true),
    );
    let label = Signal::derive(move || {
        if other.get() {
            "Close the valve"
        } else {
            "Open the valve"
        }
        .to_string()
    });
    view! {
        {move || {
            shown
                .get()
                .then(|| {
                    view! {
                        <HoldButton
                            id="lg"
                            label=label
                            hold_ms=800
                            hold_key="KeyL"
                            disabled=disabled
                            busy=busy
                            on_start=log.say("start")
                            on_hold=log.say("hold")
                            on_release=log.released()
                            on_let_go=log.say("off")
                        />
                    }
                })
        }}
        {log.view("lg-log")}
        <div class="btn-row">
            {act("lg-disabled", "Off", flip(disabled))}
            {act("lg-busy", "Busy", flip(busy))}
            {act("lg-label", "Other label", flip(other))}
            {act("lg-shown", "Remove", flip(shown))}
        </div>
        <HoldButton
            id="lc"
            label="Start the pump"
            hold_ms=600
            confirm="The pump starts at once and fills the tank."
            on_start=asked.say("start")
            on_hold=asked.say("hold")
            on_release=asked.released()
            on_let_go=asked.say("off")
        />
        {asked.view("lc-log")}
    }
    .into_any()
}

/// A reason of 200 letters.
fn long_reason() -> String {
    "The lower basin is still full and the drain has not answered since the last try. "
        .repeat(3)
        .chars()
        .take(199)
        .chain(['.'])
        .collect()
}

/// The presses a button told of, and what `end` answered for them.
#[derive(Clone, Copy)]
struct Presses {
    control: HoldControl,
    all: StoredValue<Vec<HoldPress>>,
    answers: RwSignal<Vec<bool>>,
}

impl Presses {
    fn new() -> Presses {
        Presses {
            control: HoldControl::new(),
            all: StoredValue::new(Vec::new()),
            answers: RwSignal::new(Vec::new()),
        }
    }

    /// `on_start`: the press that has just begun is kept.
    fn keep(self, log: Log) -> Callback<()> {
        Callback::new(move |()| {
            let press = self.control.press();
            self.all.update_value(|all| all.push(press));
            log.said.update(|all| all.push("start"));
        })
    }

    /// Ends the press `back` presses before the last one.
    fn end(self, back: usize, why: impl Into<String>) {
        let press = self
            .all
            .with_value(|all| all.iter().rev().nth(back).copied());
        if let Some(press) = press {
            let ended = press.end(why);
            self.answers.update(|all| all.push(ended));
        }
    }

    fn view(self, id: &'static str) -> impl IntoView {
        let said = move || {
            let all = self.answers.get();
            all.iter()
                .map(bool::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        };
        view! { <p class="hint">"Ended: " <span id=id>{said}</span></p> }
    }
}

/// A hold that the program ends, with a short reason, a long one and none.
fn ended() -> AnyView {
    let (log, asked) = (Log::new(), Log::new());
    let (presses, questions) = (Presses::new(), Presses::new());
    let shown = RwSignal::new(true);
    view! {
        <div id="pr-place">
            {move || {
                shown
                    .get()
                    .then(|| {
                        view! {
                            <HoldButton
                                id="pr"
                                label="Fill the upper basin"
                                hold_ms=1000
                                gap_ms=500
                                hold_key="KeyP"
                                control=presses.control
                                on_start=presses.keep(log)
                                on_hold=log.say("hold")
                                on_release=log.released()
                                on_let_go=log.say("off")
                            />
                        }
                    })
            }}
            <p id="pr-after">"What stands after the button."</p>
        </div>
        {log.view("pr-log")}
        {presses.view("pr-ended")}
        <div class="btn-row">
            {act("pr-end", "End it", move || presses.end(0, "The drain is open"))}
            {act("pr-long", "End it with a long reason", move || presses.end(0, long_reason()))}
            {act("pr-empty", "End it without a reason", move || presses.end(0, ""))}
            {act("pr-old", "End the press before", move || presses.end(1, "Too late"))}
            {act("pr-shown", "Remove", flip(shown))}
        </div>
        <HoldButton
            id="pa"
            label="Empty the upper basin"
            kind=ButtonKind::Danger
            hold_ms=400
            confirm="The water runs out within a minute."
            control=questions.control
            on_start=questions.keep(asked)
            on_hold=asked.say("hold")
            on_release=asked.released()
            on_let_go=asked.say("off")
        />
        {asked.view("pa-log")}
        {questions.view("pa-ended")}
        {act("pa-end", "End the question", move || questions.end(0, "The drain is open"))}
    }
    .into_any()
}

/// As an app has it: the program answers a moment after the start, and says no.
fn refused() -> AnyView {
    let control = HoldControl::new();
    let begun = move |()| {
        let press = control.press();
        set_timeout(
            move || {
                press.end("The gate is locked: the lower basin is full.");
            },
            Duration::from_millis(400),
        );
    };
    view! {
        <HoldButton
            id="no"
            label="Open the gate"
            detail="The water runs into the lower basin"
            size=ButtonSize::Huge
            hold_ms=1500
            control=control
            on_start=begun
            on_hold=|()| {}
        />
    }
    .into_any()
}

/// Keys with everything of the kit's, and an app's own dialog, to open over them.
fn over() -> AnyView {
    let logs = [(); 5].map(|()| Log::new());
    let [danger, plain, practice, behind, program] = logs;
    let presses = Presses::new();
    let (reach, reach_over) = (use_keys_reach(), use_keys_reach_over_sheets());
    let (sheet, upper, asks, choice, pictures, paged) = (
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
    );
    let page = RwSignal::new(1_u32);
    let own = NodeRef::<html::Dialog>::new();
    let open_own = move || {
        if let Some(dialog) = own.get_untracked() {
            let _ = dialog.show_modal();
        }
    };
    let shut_own = move || {
        if let Some(dialog) = own.get_untracked() {
            dialog.close();
        }
    };
    let ran = RwSignal::new(Vec::<&'static str>::new());
    let count = move |what: &'static str| {
        move || {
            ran.update(|all| all.push(what));
            true
        }
    };
    let shortcuts = vec![
        Shortcut::key("s", "behind a sheet", count("behind")),
        Shortcut::key("s", "stop", count("stop")).over_sheets(),
        Shortcut::key("x", "mark", count("mark")),
        Shortcut::digits(1, 3, "pick", move |i| count(["one", "two", "three"][i])()).over_sheets(),
        Shortcut::key("Escape", "leave", count("escape")).over_sheets(),
        Shortcut::key("ArrowRight", "on", count("right")).over_sheets(),
        Shortcut::key("+", "more", count("plus")).over_sheets(),
        Shortcut::go("go on", count("go")).over_sheets(),
    ];
    let water = vec![Picture::new(
        "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='40' height='30'/%3E",
        "An empty frame",
    )];
    // In parts: one view of all of it is more than the stack of a debug build holds.
    let buttons = view! {
        <KeyboardShortcuts shortcuts />
        <div class="btn-row">
            <div>
                <HoldButton
                    id="kd"
                    label="Stop the turbine"
                    kind=ButtonKind::Danger
                    hold_ms=1000
                    gap_ms=500
                    hold_key="KeyE"
                    hold_key_over_sheets=true
                    on_start=danger.say("start")
                    on_hold=danger.say("hold")
                    on_release=danger.released()
                    on_let_go=danger.say("off")
                />
                {danger.view("kd-log")}
            </div>
            <div>
                <HoldButton
                    id="kn"
                    label="Ring the bell"
                    hold_ms=1000
                    hold_key="KeyN"
                    on_start=plain.say("start")
                    on_hold=plain.say("hold")
                    on_release=plain.released()
                    on_let_go=plain.say("off")
                />
                {plain.view("kn-log")}
            </div>
            <div>
                <HoldButton
                    id="kr"
                    label="Practice: stop the turbine"
                    kind=ButtonKind::Practice
                    hold_ms=1000
                    hold_key="KeyR"
                    hold_key_over_sheets=true
                    confirm="Nothing is stopped."
                    on_start=practice.say("start")
                    on_hold=practice.say("hold")
                    on_release=practice.released()
                    on_let_go=practice.say("off")
                />
                {practice.view("kr-log")}
            </div>
            <div>
                <HoldButton
                    id="kc"
                    label="Close the gate"
                    hold_ms=1000
                    hold_key="KeyG"
                    hold_key_over_sheets=true
                    control=presses.control
                    on_start=presses.keep(program)
                    on_hold=program.say("hold")
                    on_release=program.released()
                    on_let_go=program.say("off")
                />
                {program.view("kc-log")}
            </div>
            <div>
                <HoldButton
                    id="ka"
                    label="Go on"
                    hold_ms=1000
                    hold_key="Space"
                    hold_key_over_sheets=true
                    on_start=behind.say("start")
                    on_hold=behind.say("hold")
                    on_release=behind.released()
                    on_let_go=behind.say("off")
                />
                {behind.view("ka-log")}
            </div>
        </div>
    }
    .into_any();
    let switches = view! {
        <p class="hint">
            "Keys reach the page: " <span id="reach">{move || reach.get().to_string()}</span>
            ", over a sheet: " <span id="reach-over">{move || reach_over.get().to_string()}</span>
            ". Shortcuts that ran: " <span id="ran">{move || ran.with(|all| all.join(" "))}</span>
        </p>
        <div class="btn-row">
            {act("open-sheet", "Open a sheet", move || sheet.set(true))}
            {act("shut-sheet", "Shut the sheet", move || sheet.set(false))}
            {act("open-upper", "Open a sheet over it", move || upper.set(true))}
            {act("open-asks", "Ask a question", move || asks.set(true))}
            {act("open-choice", "Ask for a choice", move || choice.set(true))}
            {act("open-pictures", "Open the pictures", move || pictures.set(true))}
            {act("open-paged", "Open a sheet with pages", move || paged.set(true))}
            {act("open-own", "Open a dialog of the app's own", open_own)}
            {act("shut-own", "Shut that dialog", shut_own)}
            {act("kc-end", "End the gate's hold", move || presses.end(0, "The drain is open"))}
        </div>
    }
    .into_any();
    let sheets = view! {
        <Sheet open=sheet title="Water levels">
            <p>"The keys E, R and G hold their buttons behind this sheet."</p>
            <TextField label="Remark" bind=RwSignal::new(String::new()) id="remark" />
        </Sheet>
        <Sheet open=upper title="The last hour">
            <p>"It lies over the other one."</p>
        </Sheet>
        <Sheet
            open=paged
            title=Signal::derive(move || format!("Page {}", page.get()))
            on_prev=Callback::new(move |()| page.update(|n| *n -= 1))
            on_next=Callback::new(move |()| page.update(|n| *n += 1))
            has_prev=Signal::derive(move || page.get() > 1)
            has_next=Signal::derive(move || page.get() < 9)
        >
            <p>"The arrows step."</p>
        </Sheet>
    }
    .into_any();
    let questions = view! {
        <ConfirmSheet
            open=asks
            title="Delete the log?"
            text="It cannot be brought back."
            on_confirm=Callback::new(move |()| asks.set(false))
        />
        <ChoiceSheet
            open=choice
            title="Leave this page?"
            text="The values go on."
            choices=vec![
                ("Stay".into(), ButtonKind::Default, Callback::new(move |()| choice.set(false))),
                ("Leave".into(), ButtonKind::Primary, Callback::new(move |()| choice.set(false))),
                ("Discard".into(), ButtonKind::Danger, Callback::new(move |()| choice.set(false))),
            ]
        />
        <FullScreenPictures open=pictures label="Pictures of the gate" pictures=water />
        <dialog id="own" node_ref=own aria-label="A dialog of the app's own">
            <p>"The kit does not know this one: no key passes it."</p>
            {act("own-close", "Close", shut_own)}
        </dialog>
    }
    .into_any();
    view! {
        {buttons}
        {switches}
        {sheets}
        {questions}
    }
    .into_any()
}

/// Several buttons with one key.
fn one_key() -> AnyView {
    let logs = [(); 3].map(|()| Log::new());
    let [first, second, inside] = logs;
    let off = [(); 3].map(|()| RwSignal::new(false));
    let sheet = RwSignal::new(false);
    let silent = Log::new();
    let silent_sheet = RwSignal::new(false);
    view! {
        <div class="btn-row">
            <HoldButton
                id="t1"
                label="Left pump"
                hold_ms=500
                hold_key="KeyT"
                hold_key_over_sheets=true
                disabled=off[0]
                on_start=first.say("start")
                on_hold=first.say("hold")
                on_release=first.released()
                on_let_go=first.say("off")
            />
            <HoldButton
                id="t2"
                label="Right pump"
                hold_ms=500
                hold_key="KeyT"
                hold_key_over_sheets=true
                disabled=off[1]
                on_start=second.say("start")
                on_hold=second.say("hold")
                on_release=second.released()
                on_let_go=second.say("off")
            />
        </div>
        {first.view("t1-log")}
        {second.view("t2-log")}
        {inside.view("t3-log")}
        <div class="btn-row">
            {act("t1-off", "Left off", flip(off[0]))}
            {act("t2-off", "Right off", flip(off[1]))}
            {act("t3-off", "The sheet's off", flip(off[2]))}
            {act("t-sheet", "Open the sheet", move || sheet.set(true))}
            {act("t-silent", "Open the sheet without the key", move || silent_sheet.set(true))}
        </div>
        {silent.view("t4-log")}
        // Its button names the same key, but may not be held from under a sheet: the key is nobody's,
        // also not that of the covered buttons which may.
        <Sheet open=silent_sheet title="Pumps, without the key">
            <HoldButton
                id="t4"
                label="Drain both"
                hold_ms=500
                hold_key="KeyT"
                on_start=silent.say("start")
                on_hold=silent.say("hold")
                on_release=silent.released()
                on_let_go=silent.say("off")
            />
        </Sheet>
        <Sheet open=sheet title="Pumps">
            <HoldButton
                id="t3"
                label="Both pumps"
                hold_ms=500
                hold_key="KeyT"
                hold_key_over_sheets=true
                disabled=off[2]
                on_start=inside.say("start")
                on_hold=inside.say("hold")
                on_release=inside.released()
                on_let_go=inside.say("off")
            />
        </Sheet>
    }
    .into_any()
}

/// A button behind a sheet that cannot be held for one reason or another.
fn cannot() -> AnyView {
    let log = Log::new();
    let (disabled, busy, fieldset, shown) = (
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(true),
    );
    view! {
        <fieldset id="cn-place" disabled=move || fieldset.get()>
            <legend>"Crane"</legend>
            {move || {
                shown
                    .get()
                    .then(|| {
                        view! {
                            <HoldButton
                                id="cn"
                                label="Lower the crane"
                                hold_ms=600
                                hold_key="KeyC"
                                hold_key_over_sheets=true
                                disabled=disabled
                                busy=busy
                                on_start=log.say("start")
                                on_hold=log.say("hold")
                                on_release=log.released()
                                on_let_go=log.say("off")
                            />
                        }
                    })
            }}
        </fieldset>
        {log.view("cn-log")}
        <div class="btn-row">
            {act("cn-disabled", "Off", flip(disabled))}
            {act("cn-busy", "Busy", flip(busy))}
            {act("cn-fieldset", "Fieldset off", flip(fieldset))}
            {act("cn-shown", "Remove", flip(shown))}
        </div>
    }
    .into_any()
}

/// A button in a closed fold is not seen, so its key is for the one that is.
fn folded() -> AnyView {
    let (inside, outside) = (Log::new(), Log::new());
    view! {
        <Disclosure title="The second crane">
            <HoldButton
                id="fd"
                label="Lower the second crane"
                hold_ms=500
                hold_key="KeyJ"
                on_start=inside.say("start")
                on_hold=inside.say("hold")
                on_release=inside.released()
                on_let_go=inside.say("off")
            />
        </Disclosure>
        <HoldButton
            id="fs"
            label="Lower the first crane"
            hold_ms=500
            hold_key="KeyJ"
            on_start=outside.say("start")
            on_hold=outside.say("hold")
            on_release=outside.released()
            on_let_go=outside.say("off")
        />
        {inside.view("fd-log")}
        {outside.view("fs-log")}
    }
    .into_any()
}

/// Escape ends a hold, so it is no key for one.
fn escape() -> AnyView {
    let log = Log::new();
    view! {
        <HoldButton
            id="es"
            label="Lock the door"
            hold_ms=300
            hold_key="Escape"
            hold_key_over_sheets=true
            on_start=log.say("start")
            on_hold=log.say("hold")
            on_release=log.released()
            on_let_go=log.say("off")
        />
        {log.view("es-log")}
    }
    .into_any()
}

/// A quick one with every switch at once, for the test that does everything in any order.
fn any() -> AnyView {
    let log = Log::new();
    let presses = Presses::new();
    let (disabled, shown, asks, sheet) = (
        RwSignal::new(false),
        RwSignal::new(true),
        RwSignal::new(false),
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
                            hold_key_over_sheets=true
                            control=presses.control
                            confirm=Signal::derive(move || {
                                if asks.get() { "It is loud." } else { "" }.to_string()
                            })
                            disabled=disabled
                            on_start=presses.keep(log)
                            on_hold=log.say("hold")
                            on_release=log.released()
                            on_let_go=log.say("off")
                        />
                    }
                })
        }}
        {log.view("any-log")}
        {presses.view("any-ended")}
        <div class="btn-row">
            {act("any-disabled", "Off", flip(disabled))}
            {act("any-shown", "Remove", flip(shown))}
            {act("any-asks", "Second step", flip(asks))}
            {act("any-end", "End it", move || presses.end(0, "The tower is closed"))}
            {act("any-old", "End the one before", move || presses.end(1, "Too late"))}
            {act("any-sheet", "A sheet", flip(sheet))}
        </div>
        <Sheet open=sheet title="The tower">
            <p>"The key Q rings behind it."</p>
        </Sheet>
    }
    .into_any()
}
