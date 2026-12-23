//! The gallery page of `widest_of` and of the fixed QR code (`/widgets/kept-size`): badges and
//! buttons that keep the room of their widest word while the word changes, the busy spinner, and a
//! code drawn at a given size. Everything changes with the buttons at the top; the browser tests
//! watch that nothing moves.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "kept-size",
            title: "Kept size of words and codes",
            about: "widest_of on Badge and Button, and a QR code of a fixed size: nothing moves as the content changes.",
            frame: Frame::Gallery,
            view: page,
        }],
        _ => Vec::new(),
    }
}

const BADGES: [&str; 3] = ["ok", "caution", "warning"];
const COPIES: [&str; 2] = ["Copy", "Copied"];
const GERMAN: [&str; 2] = ["In die Ablage kopieren", "Kopiert"];
const RUNS: [&str; 2] = ["Start", "Stop the countdown and close the valve"];

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

/// The word of `list` that stands at step `at`.
fn word(list: &'static [&'static str], at: RwSignal<usize>) -> Signal<String> {
    Signal::derive(move || list[at.get() % list.len()].to_string())
}

fn page() -> AnyView {
    let step = RwSignal::new(0_usize);
    let busy = RwSignal::new(false);
    view! {
        <div class="btn-row">
            <Button id="next" label="Next word" on_click=Callback::new(move |()| step.update(|n| *n += 1)) />
            <Button id="busy" label="Busy" pressed=busy on_click=Callback::new(move |()| busy.update(|b| *b = !*b)) />
        </div>
        {state("words", kept(step, busy))}
        {state("plain", plain(step, busy))}
        {state("language", language(step))}
        {state("qr", codes())}
        <p id="below">"Below everything"</p>
    }
    .into_any()
}

/// Everything with the prop: a row of each, a neighbour after it.
fn kept(step: RwSignal<usize>, busy: RwSignal<bool>) -> impl IntoView {
    let badge = word(&BADGES, step);
    let copy = word(&COPIES, step);
    let run = word(&RUNS, step);
    let copy_icon = Signal::derive(move || {
        Some(if step.get().is_multiple_of(2) {
            Icon::Copy
        } else {
            Icon::Check
        })
    });
    let kind = move || match step.get() % 3 {
        0 => BadgeKind::Ok,
        1 => BadgeKind::Warn,
        _ => BadgeKind::Danger,
    };
    view! {
        <div class="btn-row" data-row="badge">
            // Made anew for each word, with an icon, and one whose text changes in place.
            {move || {
                view! {
                    <Badge kind=kind() icon=Icon::Info widest_of=words(&BADGES)>
                        {badge.get()}
                    </Badge>
                }
            }}
            <Badge widest_of=words(&BADGES)>{move || badge.get()}</Badge>
            <Button label="After the badges" />
        </div>
        <div class="btn-row" data-row="icon">
            <Button id="copy" label=copy icon=copy_icon busy=busy widest_of=words(&COPIES) />
            <Button label="After the button" />
        </div>
        <div class="btn-row" data-row="no-icon">
            <Button id="bare" label=copy busy=busy widest_of=words(&COPIES) />
            <Button label="After the button" />
        </div>
        <div data-row="huge">
            <Button id="huge" label=run size=ButtonSize::Huge kind=ButtonKind::Primary busy=busy widest_of=words(&RUNS) />
            <p>"After the huge button"</p>
        </div>
        <p id="after-words">"After the words"</p>
    }
}

/// What moves without the prop, a word the list does not hold, and a busy button with an icon.
fn plain(step: RwSignal<usize>, busy: RwSignal<bool>) -> impl IntoView {
    let copy = word(&COPIES, step);
    let odd = Signal::derive(move || {
        if step.get().is_multiple_of(2) {
            "on".to_string()
        } else {
            "unavailable for now".to_string()
        }
    });
    view! {
        <div class="btn-row" data-row="spinner">
            <Button id="spinning" label="Save" icon=Icon::Check busy=busy />
            <Button label="After the spinner" />
        </div>
        <div class="btn-row" data-row="moves">
            <Button id="moving" label=copy />
            <Button label="It moves" />
        </div>
        <div class="btn-row" data-row="outside">
            <Button id="odd" label=odd widest_of=words(&["on", "off"]) />
            <Button label="After the odd one" />
        </div>
    }
}

/// A badge and a button whose words, and the list of them, follow the language of the app's own.
fn language(step: RwSignal<usize>) -> impl IntoView {
    let german = RwSignal::new(false);
    let list = move || if german.get() { &GERMAN } else { &COPIES };
    let kept = Signal::derive(move || words(list()));
    let shown = Signal::derive(move || list()[step.get() % 2].to_string());
    view! {
        <Button id="language" label="Other language" on_click=Callback::new(move |()| german.update(|g| *g = !*g)) />
        <div class="btn-row" data-row="language">
            <Badge widest_of=kept>{move || shown.get()}</Badge>
            <Button label=shown widest_of=kept />
            <Button label="After them" />
        </div>
    }
}

/// A code of 224 px whatever its text, one wider than a phone, and one with its copy button.
fn codes() -> impl IntoView {
    let turn = RwSignal::new(0_usize);
    let text = Signal::derive(move || match turn.get() % 4 {
        0 => "a.b/c".to_string(),
        1 => "https://example.org/".to_string() + &"a".repeat(280),
        2 => String::new(),
        _ => "x".repeat(4000),
    });
    view! {
        <Button id="qr-next" label="Next text" on_click=Callback::new(move |()| turn.update(|n| *n += 1)) />
        <div data-row="sized" data-turn=move || (turn.get() % 4).to_string()>
            <QrCode label="The place" text=text size=224.0 show_text=false />
            <p id="after-code">"After the code"</p>
        </div>
        <div data-row="wide">
            <QrCode label="A wide one" text=text size=480.0 show_text=false />
        </div>
        <div data-row="copy">
            <QrCode label="To copy" text="https://example.org/a" size=160.0 />
            <p id="after-copy">"After the copy button"</p>
        </div>
    }
}
