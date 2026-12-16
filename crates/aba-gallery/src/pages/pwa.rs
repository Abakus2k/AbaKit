//! The gallery page of the installable-app module (0.7.0): the offline page of the kit's service
//! worker in its wordings (a tailnet app, a public site, the line a form sent offline adds), as
//! the worker serves it at `/aba/offline.html`, with the words of the page's language. The worker,
//! the manifest and the push handlers are server-side and have no widgets; their tests are
//! `aba_kit::pwa`'s. `pages(area)` returns the pages this file adds to `area`; `mod.rs`
//! appends them to the area's own pages.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Flows => vec![PageDef {
            slug: "pwa-offline",
            title: "Offline page",
            about: "0.7.0: what an installed app shows when its server cannot be reached: the tailnet wording, the public wording and the line a form sent offline adds.",
            frame: Frame::Gallery,
            view: offline,
        }],
        _ => Vec::new(),
    }
}

/// The page's body as the worker serves it: the title, the wording, the hidden "Not saved" line
/// (shown here when `unsaved`) and the reload link. The heading is a level-three heading here;
/// the real page is a page of its own, with the level-one heading.
fn offline_card(wording: Signal<String>, unsaved: bool) -> impl IntoView {
    let lang = use_lang();
    let texts = move || aba_core::texts(lang.get()).maud;
    view! {
        <div class="empty">
            <h3 class="empty-title">{move || texts().offline_title}</h3>
            <p class="empty-text">{move || wording.get()}</p>
            {unsaved.then(|| view! { <p class="empty-text">{move || texts().not_saved}</p> })}
            <a class="btn primary" href="">{move || texts().reload}</a>
        </div>
    }
}

fn offline() -> AnyView {
    let lang = use_lang();
    let tailnet = Signal::derive(move || {
        aba_core::fill(
            aba_core::texts(lang.get()).maud.offline_tailnet,
            &[("app", "Planner")],
        )
    });
    let public =
        Signal::derive(move || aba_core::texts(lang.get()).maud.offline_public.to_string());
    view! {
        {state("offline-tailnet", offline_card(tailnet, false))}
        {state("offline-public", offline_card(public, false))}
        {state("offline-not-saved", offline_card(tailnet, true))}
    }
    .into_any()
}
