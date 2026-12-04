//! Owner: W2. A disclosure: a native `<details>` with its summary.
//!
//! Markup: docs/markup-contract.md, section 2 (Disclosure): `details.disclosure > summary +
//! div.disclosure-body`. The body is in the document whether the disclosure is open or not (a
//! search of the page finds it, a form inside it is posted). The browser gives the keyboard
//! (Enter and Space on the summary) and the screen reader its expanded state, so the widget adds
//! nothing to them.

use leptos::prelude::*;

use super::common::class_attr;

/// Whether `details` is open now, read from the event's target. `HtmlDetailsElement` is not in
/// aba-ui's web-sys features, so the property is read by name.
fn is_open(ev: &web_sys::Event) -> bool {
    ev.target()
        .and_then(|target| js_sys::Reflect::get(&target, &"open".into()).ok())
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

/// A collapsible section: a title the person taps and a body that shows below it.
///
/// ```ignore
/// <Disclosure title="Nutrition" count=3 on_toggle=Callback::new(move |open| remember(open))>
///     <p>"Per serving."</p>
/// </Disclosure>
/// ```
#[component]
pub fn Disclosure(
    /// The summary's text.
    #[prop(into)]
    title: Signal<String>,
    /// Starts open.
    #[prop(optional)]
    open: bool,
    /// A count after the title (a number of items inside), as a badge.
    #[prop(optional, into)]
    count: MaybeProp<u32>,
    /// Runs after the person opened or closed it, with the new state.
    #[prop(optional)]
    on_toggle: Option<Callback<bool>>,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    // The browser also fires `toggle` for a details that starts open: only a change is news.
    let known = RwSignal::new(open);
    view! {
        <details
            class=class_attr("disclosure", class)
            open=open
            on:toggle=move |ev| {
                let now = is_open(&ev);
                if known.get_untracked() != now {
                    known.set(now);
                    if let Some(callback) = on_toggle {
                        callback.run(now);
                    }
                }
            }
        >
            <summary>
                {move || title.get()}
                {move || count.get().map(|n| view! { <span class="badge">{n}</span> })}
            </summary>
            <div class="disclosure-body">{children()}</div>
        </details>
    }
}
