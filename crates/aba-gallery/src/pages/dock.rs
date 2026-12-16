//! The gallery page of 0.7.0 for what stays in a corner of the window: a floating button and a
//! dock (`/widgets/floating-dock`). The page is a bare page with its own app frame, so the tab bar
//! below 900 px and the side navigation from 900 px are the real ones the placement is measured
//! against.
//!
//! The switches at the top of the page add and remove the pieces, so a browser test sees each
//! state in turn: the floating button (icon only or extended, in either corner), a dock in either
//! corner (also a tall one, which scrolls inside), a discard bar in the page (it sticks over the
//! bottom) and a toast. The texts and names of the pieces in their first state are the fixtures'
//! (tests/contract/dock/), so a test can compare the live markup. `pages(area)` returns the page
//! this file adds to `area`; `mod.rs` appends it to the area's own pages.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

mod demo {
    aba_ui::strings! {
        /// The words of the demo app: its own texts, as an app has them.
        Demo {
            app: "Gallery app", "Galerie-App";
            start: "Start", "Start";
            intro: "A floating button and a docked panel stay over the page while it scrolls. Switch the pieces on and off, scroll, and add a toast: the toast stands above the button.", "Ein schwebender Knopf und ein angedocktes Panel bleiben über der Seite stehen, während sie scrollt. Die Teile lassen sich ein- und ausschalten; eine Meldung steht über dem Knopf.";
            add: "New recipe", "Neues Rezept";
            given: "Given values", "Gegebene Werte";
            show_button: "Floating button", "Schwebender Knopf";
            extended: "With its label", "Mit Beschriftung";
            button_start: "Button at the start", "Knopf am Anfang";
            dock_end: "Dock at the end", "Dock am Ende";
            dock_start: "Dock at the start", "Dock am Anfang";
            dock_tall: "Tall dock", "Hohes Dock";
            discard: "Discard bar", "Verwerfen-Leiste";
            toast: "Show a toast", "Meldung zeigen";
            toast_text: "Recipe saved.", "Rezept gespeichert.";
            line: "A line of the page, long enough that the page scrolls under the corner pieces.", "Eine Zeile der Seite, lang genug, dass die Seite unter den Eckteilen scrollt.";
            end: "The end of the page.", "Das Ende der Seite.";
        }
    }
}

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "floating-dock",
            title: "Floating button and dock",
            about: "0.7.0: a button and a panel that stay in a corner, above the tab bar and beside the side navigation, under the toasts.",
            frame: Frame::Bare,
            view: floating_dock,
        }],
        _ => Vec::new(),
    }
}

/// A word of the demo in the gallery's language.
fn say(pick: fn(&'static demo::Demo) -> &'static str) -> Signal<String> {
    let lang = use_lang();
    Signal::derive(move || {
        let table = match lang.get() {
            Lang::German => &demo::DE,
            Lang::English => &demo::EN,
        };
        pick(table).to_string()
    })
}

fn floating_dock() -> AnyView {
    let nav = vec![NavLink::new("/widgets/floating-dock", say(|d| d.start))];
    let location = leptos_router::hooks::use_location();
    // `?density=compact` (the gallery's own switch) is the frame's compact density: its narrower
    // side bar moves the start corner.
    let query = leptos_router::hooks::use_query_map();
    let density = Signal::derive(move || {
        if query.read().get("density").as_deref() == Some("compact") {
            Density::Compact
        } else {
            Density::Comfortable
        }
    });
    view! {
        <AppFrame
            app=say(|d| d.app)
            nav=nav
            path=Signal::derive(move || location.pathname.get())
            lang=use_lang()
            density
            palette=aba_core::theme::Palette::Ocean
        >
            <FloatingContent />
        </AppFrame>
    }
    .into_any()
}

/// A switch: a toggle button the test clicks by its id.
#[component]
fn PageSwitch(id: &'static str, label: Signal<String>, on: RwSignal<bool>) -> impl IntoView {
    view! {
        <Button
            id=id
            label=label
            pressed=on
            on_click=Callback::new(move |()| on.update(|value| *value = !*value))
        />
    }
}

/// The page inside the frame (a component of its own, so it runs inside the frame and finds its
/// toasts).
#[component]
fn FloatingContent() -> impl IntoView {
    let toasts = use_toasts();
    let button = RwSignal::new(true);
    let extended = RwSignal::new(false);
    let button_start = RwSignal::new(false);
    let dock_end = RwSignal::new(true);
    let dock_start = RwSignal::new(false);
    let tall = RwSignal::new(false);
    let discard = RwSignal::new(false);
    let toast_text = say(|d| d.toast_text);
    let show_toast = Callback::new(move |()| {
        toasts.info(toast_text.get_untracked());
    });
    let side = move || {
        if button_start.get() {
            DockSide::Start
        } else {
            DockSide::End
        }
    };
    let lines = (1..=40)
        .map(|n| view! { <p>{n}". " {say(|d| d.line)}</p> })
        .collect_view();
    view! {
        <Page>
            <h1>"Floating button and dock"</h1>
            <p>{say(|d| d.intro)}</p>
            {state(
                "switches",
                view! {
                    <div class="btn-row">
                        <PageSwitch id="t-button" label=say(|d| d.show_button) on=button />
                        <PageSwitch id="t-extended" label=say(|d| d.extended) on=extended />
                        <PageSwitch id="t-button-start" label=say(|d| d.button_start) on=button_start />
                        <PageSwitch id="t-dock-end" label=say(|d| d.dock_end) on=dock_end />
                        <PageSwitch id="t-dock-start" label=say(|d| d.dock_start) on=dock_start />
                        <PageSwitch id="t-dock-tall" label=say(|d| d.dock_tall) on=tall />
                        <PageSwitch id="t-discard" label=say(|d| d.discard) on=discard />
                        <Button id="t-toast" label=say(|d| d.toast) on_click=show_toast />
                    </div>
                },
            )}
            {lines}
            {move || {
                discard
                    .get()
                    .then(|| {
                        view! {
                            <DiscardBar on_discard=Callback::new(move |()| discard.set(false)) />
                        }
                    })
            }}
            <p id="page-end">{say(|d| d.end)}</p>
        </Page>
        {move || {
            button
                .get()
                .then(|| {
                    view! {
                        <FloatingButton
                            label=say(|d| d.add)
                            icon=Icon::Plus
                            extended
                            side=side()
                            on_click=Callback::new(move |()| {
                                toasts.info("Pressed");
                            })
                        />
                    }
                })
        }}
        {move || {
            dock_end
                .get()
                .then(|| {
                    view! {
                        <Dock label=say(|d| d.given)>
                            <p>"x = 3"</p>
                            {move || {
                                tall.get()
                                    .then(|| {
                                        (1..=30)
                                            .map(|n| view! { <p>"y" {n} " = " {n * 2}</p> })
                                            .collect_view()
                                    })
                            }}
                        </Dock>
                    }
                })
        }}
        {move || {
            dock_start
                .get()
                .then(|| {
                    view! {
                        <Dock side=DockSide::Start id="values">
                            <p>"x = 3"</p>
                        </Dock>
                    }
                })
        }}
    }
}
