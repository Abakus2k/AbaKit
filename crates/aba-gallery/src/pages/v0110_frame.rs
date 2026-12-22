//! The gallery page of an `AppFrame` without `title`: the document is named by the navigation's
//! current entry. `pages(area)` returns the page this file adds to `area`; `mod.rs` appends it.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Flows => vec![PageDef {
            slug: "app-frame-title",
            title: "App frame: the title from the navigation",
            about: "0.6.0: without a title of its own the app frame names the document by the current navigation entry.",
            frame: Frame::Bare,
            view,
        }],
        _ => Vec::new(),
    }
}

fn view() -> AnyView {
    // A path of the page's own, so it moves without the router.
    let path = RwSignal::new("/tide".to_string());
    let log = RwSignal::new("Log book".to_string());
    let nav = Signal::derive(move || {
        vec![
            NavLink::new("/tide", "Tide table"),
            NavLink::new("/log", log.get()),
        ]
    });
    view! {
        <AppFrame app="Harbour" lang=use_lang() nav=nav path=path>
            <Page>
                <h1>"The title from the navigation"</h1>
                {state(
                    "frame-title",
                    view! {
                        <div class="btn-row">
                            <Button
                                id="frame-to-log"
                                label="Go to the log"
                                on_click=Callback::new(move |()| path.set("/log".to_string()))
                            />
                            <Button
                                id="frame-rename"
                                label="Rename the entry"
                                on_click=Callback::new(move |()| {
                                    log.set("Measurements".to_string())
                                })
                            />
                        </div>
                    },
                )}
            </Page>
        </AppFrame>
    }
    .into_any()
}
