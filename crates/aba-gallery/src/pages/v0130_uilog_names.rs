//! The gallery page of what a widget tells the usage log (0.13.0), `/flows/uilog-tellers`: buttons with a
//! name, every widget that tells, and the list of what was heard. Each teller comes by a press, so a
//! test sees it come and go. Invented texts.

use std::cell::Cell;
use std::rc::Rc;
use std::task::{Poll, Waker};
use std::time::Duration;

use aba_ui::uilog::probe;
use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Flows => vec![PageDef {
            slug: "uilog-tellers",
            title: "What widgets tell the usage log",
            about: "0.13.0: a name on a button, and the waits and notes a widget tells: no words, only kinds.",
            frame: Frame::Gallery,
            view: tellers,
        }],
        _ => Vec::new(),
    }
}

thread_local! {
    /// The list of the page that is shown now: the probe is set once for the whole gallery.
    static HEARD: Cell<Option<RwSignal<Vec<String>>>> = const { Cell::new(None) };
}

/// One line of the list: what, the wait's number, the word and the element's tag and first class.
fn line(what: &str, number: u64, word: &str, at: Option<web_sys::Element>) -> String {
    let at = at.map_or_else(
        || "page".to_string(),
        |element| {
            format!(
                "{}.{}",
                element.tag_name().to_lowercase(),
                element.class_name().split(' ').next().unwrap_or_default()
            )
        },
    );
    format!("{what} {number} {word} {at}")
}

fn tellers() -> AnyView {
    let heard = RwSignal::new(Vec::<String>::new());
    HEARD.set(Some(heard));
    // Before any widget of the page is built: a widget built earlier is not told.
    probe(|what, number, word, at| {
        if let Some(heard) = HEARD.get() {
            heard.try_update(|all| all.push(line(what, number, word, at)));
        }
    });
    let toasts = Toasts::new();
    provide_context(toasts);
    view! {
        {state("named", named())}
        {state("busy", busy())}
        {state("spinner", spinner())}
        {state("suspense", suspense())}
        {state("error", error())}
        {state("notices", notices())}
        {state("toasts", toast_buttons())}
        {state("offline", offline())}
        {state("messages", messages())}
        <ol data-heard>
            {move || heard.get().into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}
        </ol>
        <ToastArea />
    }
    .into_any()
}

fn named() -> impl IntoView {
    view! {
        <div class="btn-row">
            <Button id="named" label="Save" ui=ui_name!("save-week") />
            <Button id="unnamed" label="Save" />
            <IconButton id="named-icon" icon=Icon::Edit label="Edit" ui=ui_name!("edit-dish") />
            <LinkButton id="named-link" href="/flows/uilog-tellers" label="Recipes" ui=ui_name!("open-recipes") />
            <IconLinkButton
                id="named-icon-link"
                href="/flows/uilog-tellers"
                icon=Icon::Back
                label="Back"
                ui=ui_name!("back-list")
            />
        </div>
    }
}

/// Sets `busy` for 400 ms.
fn start(busy: RwSignal<bool>) -> Callback<()> {
    Callback::new(move |()| {
        busy.set(true);
        set_timeout(
            move || {
                busy.try_set(false);
            },
            Duration::from_millis(400),
        );
    })
}

fn busy() -> impl IntoView {
    let button = RwSignal::new(false);
    let icon_button = RwSignal::new(false);
    let gone = RwSignal::new(false);
    let row = RwSignal::new(true);
    view! {
        <div class="btn-row">
            <Button id="busy-button" label="Send" busy=button on_click=start(button) />
            <IconButton
                id="busy-icon"
                icon=Icon::Send
                label="Send now"
                busy=icon_button
                on_click=start(icon_button)
            />
            // A button that stays busy and goes with its row: the wait ends with the view.
            <Show when=move || row.get()>
                <Button id="busy-row" label="Move" busy=gone on_click=Callback::new(move |()| gone.set(true)) />
            </Show>
            <Button id="drop-row" label="Drop the row" on_click=Callback::new(move |()| row.set(false)) />
        </div>
    }
}

fn spinner() -> impl IntoView {
    let shown = RwSignal::new(false);
    view! {
        <Button id="spinner-toggle" label="Loading" on_click=Callback::new(move |()| shown.update(|s| *s = !*s)) />
        <Show when=move || shown.get()>
            <Spinner />
        </Show>
    }
}

/// Done `ms` from now: what the resource of a `<Suspense>` waits for.
fn later(ms: u64) -> impl Future<Output = ()> {
    let done = Rc::new(Cell::new(false));
    let waker = Rc::new(Cell::new(None::<Waker>));
    let (set, wake) = (Rc::clone(&done), Rc::clone(&waker));
    set_timeout(
        move || {
            set.set(true);
            if let Some(waker) = wake.take() {
                waker.wake();
            }
        },
        Duration::from_millis(ms),
    );
    std::future::poll_fn(move |cx| {
        if done.get() {
            Poll::Ready(())
        } else {
            waker.set(Some(cx.waker().clone()));
            Poll::Pending
        }
    })
}

/// A spinner as a `<Suspense>` fallback: one that is shown until the data came, again when they are
/// loaded anew, and one that is built and never shown, with the page staying as it is.
fn suspense() -> impl IntoView {
    let slow = RwSignal::new(false);
    let ready = RwSignal::new(false);
    view! {
        <div class="btn-row">
            <Button id="suspense-slow" label="Load slowly" on_click=Callback::new(move |()| slow.set(true)) />
            <Button id="suspense-ready" label="Load at once" on_click=Callback::new(move |()| ready.set(true)) />
        </div>
        <Show when=move || slow.get()>
            <Slow />
        </Show>
        <Show when=move || ready.get()>
            <Suspense fallback=|| view! { <Spinner /> }>
                <p id="suspense-ready-done">"Nothing to wait for."</p>
            </Suspense>
        </Show>
    }
}

#[component]
fn Slow() -> impl IntoView {
    let data = LocalResource::new(|| later(600));
    view! {
        <Button id="suspense-again" label="Load anew" on_click=Callback::new(move |()| data.refetch()) />
        <Suspense fallback=|| view! { <Spinner /> }>
            {move || data.get().map(|()| view! { <p id="suspense-slow-done">"Loaded."</p> })}
        </Suspense>
    }
}

fn error() -> impl IntoView {
    let shown = RwSignal::new(false);
    view! {
        <Button id="error-toggle" label="Fail" on_click=Callback::new(move |()| shown.update(|s| *s = !*s)) />
        <Show when=move || shown.get()>
            <ErrorBox message="The list could not be loaded." />
        </Show>
    }
}

fn notices() -> impl IntoView {
    let shown = RwSignal::new(false);
    let flash = RwSignal::new(0u32);
    view! {
        <div class="btn-row">
            <Button id="notices-toggle" label="Notices" on_click=Callback::new(move |()| shown.update(|s| *s = !*s)) />
            <Button id="flash" label="Saved again" on_click=Callback::new(move |()| flash.update(|n| *n += 1)) />
        </div>
        <Show when=move || shown.get()>
            <Notice kind=NoticeKind::Error announce=true text="Not saved." />
            <Notice kind=NoticeKind::Warn announce=true text="Almost full." />
            <Notice kind=NoticeKind::Ok announce=true text="Stored." />
            <Notice announce=true text="A note." />
            <Notice kind=NoticeKind::Error text="In the page from the start." />
            <Notice kind=NoticeKind::Warn over=true text="Held, no word to the log." />
        </Show>
        <Show when=move || { flash.get() > 0 }>
            <Notice
                kind=NoticeKind::Ok
                announce=true
                flash=true
                text=Signal::derive(move || format!("Saved ({}).", flash.get()))
            />
        </Show>
    }
}

fn toast_buttons() -> impl IntoView {
    let toasts = use_toasts();
    view! {
        <div class="btn-row">
            <Button id="toast-info" label="Toast" on_click=Callback::new(move |()| {
                toasts.info("Saved.");
            }) />
            <Button id="toast-error" label="Toast an error" on_click=Callback::new(move |()| {
                toasts.error("Not saved.");
            }) />
        </div>
    }
}

fn offline() -> impl IntoView {
    let offline = RwSignal::new(false);
    view! {
        <Button id="offline-toggle" label="Offline" on_click=Callback::new(move |()| offline.update(|o| *o = !*o)) />
        <OfflineNote offline=offline on_retry=Callback::new(|()| ()) />
        <OfflineNote offline=offline on_retry=Callback::new(|()| ()) one_line=true />
    }
}

fn messages() -> impl IntoView {
    let kind = RwSignal::new(None::<MessageKind>);
    view! {
        <div class="btn-row">
            <Button id="message-not-found" label="Not found" on_click=Callback::new(move |()| kind.set(Some(MessageKind::NotFound))) />
            <Button id="message-fault" label="Fault" on_click=Callback::new(move |()| kind.set(Some(MessageKind::Fault))) />
            <Button id="message-no-access" label="No access" on_click=Callback::new(move |()| kind.set(Some(MessageKind::NoAccess))) />
        </div>
        {move || kind.get().map(|kind| view! { <MessagePage kind no_home=true /> })}
    }
}
