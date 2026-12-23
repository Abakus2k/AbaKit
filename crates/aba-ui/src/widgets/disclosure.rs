//! A disclosure: a native `<details>` with its
//! summary.
//!
//! Markup: docs/markup-contract.md, section 2 (Disclosure): `details.disclosure > summary +
//! div.disclosure-body`. The body is in the document whether the disclosure is open or not (a
//! search of the page finds it, a form inside it is posted). The browser gives the keyboard
//! (Enter and Space on the summary) and the screen reader its expanded state, so the widget adds
//! nothing to them.
//!
//! 0.5.0: the title as a heading inside the summary (`summary > h3`, so the page's
//! outline and a screen reader's list of headings hold it), an `id` on the `details` (an anchor),
//! and an open state the app controls (`bind`: the app closes it after a save). Fixture
//! `widgets/disclosure-heading`; the maud twin is `aba_kit::ui::Disclosure`.
//!
//! 0.7.0: `count_label`, what the count means for a screen reader ("{n} active filters"); the
//! number in the badge is then for the eye only. Fixture `widgets/disclosure-count-label`.
//!
//! 0.11.0: `summary_line`, a line under the title that shows closed and open
//! (`span.disclosure-line`, after the title and the count, outside the heading element; fixture
//! `widgets/disclosure-line`); and when the app closes it through `bind` while the focus is inside
//! it, the focus goes to the summary instead of being lost.
//!
//! 0.13.0: `title_view`, markup of the app's own as the summary's line in place of the title's
//! text: a lamp without its box ([`StatusLight`](crate::StatusLight) `bare`; fixture
//! `widgets/disclosure-lamp`). The maud twin's `Disclosure::new` takes any `Render` as it is.

use aba_core::fill;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::common::class_attr;
use crate::form::Bind;
use crate::util::{active_element, in_browser};

/// Whether `details` is open now, read from the event's target (by name, through `Reflect`, as
/// in 0.4).
fn is_open(ev: &web_sys::Event) -> bool {
    ev.target()
        .and_then(|target| js_sys::Reflect::get(&target, &"open".into()).ok())
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

/// The heading level the summary's title gets: 2 to 6, anything else is 2 (as `card_head_level`).
pub(crate) fn heading_level(level: u8) -> u8 {
    if (2..=6).contains(&level) { level } else { 2 }
}

/// The app is about to close `details`: a control in its body would take the focus with it to
/// the page, so the summary gets it (nothing when the focus is elsewhere or on the summary).
fn keep_focus(details: &web_sys::Element) {
    let Some(active) = active_element() else {
        return;
    };
    if !details.contains(Some(&active)) {
        return;
    }
    let Ok(Some(summary)) = details.query_selector(":scope > summary") else {
        return;
    };
    if summary != active
        && let Ok(summary) = summary.dyn_into::<web_sys::HtmlElement>()
    {
        let _ = summary.focus();
    }
}

/// A collapsible section: a title the person taps and a body that shows below it.
///
/// ```ignore
/// <Disclosure title="Nutrition" count=3 on_toggle=Callback::new(move |open| remember(open))>
///     <p>"Per serving."</p>
/// </Disclosure>
/// // A count a screen reader hears with its meaning ("Filters, 2 active filters"):
/// <Disclosure title="Filters" count=2_u32 count_label="{n} active filters">
///     <FilterForm />
/// </Disclosure>
/// // A lamp as the line of the fold (0.13.0):
/// <Disclosure title="Backup" id="backup"
///     title_view=move || view! { <StatusLight label="Backup" state=state bare=true /> }>
///     <Checks />
/// </Disclosure>
/// // What is inside, on a second line that shows while it is closed:
/// <Disclosure title="Nutrients" summary_line=summary>
///     <NutrientTable />
/// </Disclosure>
/// // A heading, an anchor and an open state the app closes after a save:
/// <Disclosure title="Rename" heading=3 id="rename" bind=editing>
///     <RenameForm on_saved=move || editing.set(false) />
/// </Disclosure>
/// ```
#[component]
pub fn Disclosure(
    /// The summary's text.
    #[prop(into)]
    title: Signal<String>,
    /// Drawn in the summary in place of the title's text (0.13.0; inside the heading with
    /// `heading`): a lamp without its box. It must be phrasing content with nothing to click or
    /// focus (it stands in the `summary`), and no live region. `title` stays what the widget
    /// uses where it needs words.
    #[prop(optional, into)]
    title_view: Option<ViewFn>,
    /// Starts open (without `bind`).
    #[prop(optional)]
    open: bool,
    /// A count after the title (a number of items inside), as a badge.
    #[prop(optional, into)]
    count: MaybeProp<u32>,
    /// What the count means, for a screen reader (0.7.0): a text with `{n}` where the number
    /// goes ("{n} active filters"). The badge then shows the number to the eye only
    /// (`aria-hidden`) and the text follows it in `.sr-only`, so the summary reads "Filters, 2
    /// active filters" and not "Filters 2". Pass the singular or plural text the count needs; it
    /// follows a signal. Without it the badge is the bare number, as before.
    #[prop(optional, into)]
    count_label: MaybeProp<String>,
    /// Runs after the person opened or closed it, with the new state (not when `bind` changed
    /// it).
    #[prop(optional)]
    on_toggle: Option<Callback<bool>>,
    /// The title is a heading of this level (2 to 6) inside the summary: `summary > h3`. It looks
    /// like the summary's text; it puts the section into the page's outline.
    #[prop(optional)]
    heading: Option<u8>,
    /// The `id` of the `details`: an anchor a link can point to.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Open or closed as the app says: it follows `bind`'s value (the app closes it after a
    /// save) and writes the person's toggle back into it. Takes the place of `open`. When it
    /// closes while the focus is inside, the summary gets the focus (0.11.0).
    #[prop(optional, into)]
    bind: Option<Bind<bool>>,
    /// A line under the title, inside the summary but outside the heading: what is inside, or
    /// what stands out ("2 too little, 1 too much"). Shown closed and open, read after the
    /// title (and the count), follows its signal; an empty one is no line (0.11.0).
    #[prop(optional, into)]
    summary_line: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    // The browser also fires `toggle` for a details that starts open, and for an open state the
    // app set: only a change the person made is news.
    let known = RwSignal::new(open);
    let is_open_now = move || match bind {
        Some(bind) => bind.value.get(),
        None => open,
    };
    let label = move || match &title_view {
        // Drawn in a place of its own, so what it reads redraws it and not the summary.
        Some(view) => view.run(),
        None => title.get().into_any(),
    };
    let summary_text = match heading.map(heading_level) {
        Some(3) => view! { <h3>{label}</h3> }.into_any(),
        Some(4) => view! { <h4>{label}</h4> }.into_any(),
        Some(5) => view! { <h5>{label}</h5> }.into_any(),
        Some(6) => view! { <h6>{label}</h6> }.into_any(),
        Some(_) => view! { <h2>{label}</h2> }.into_any(),
        None => view! { {label} }.into_any(),
    };
    let node = NodeRef::<leptos::html::Details>::new();
    let open_attr = move || {
        let now = is_open_now();
        // Before the attribute goes: afterwards the browser may already have dropped the focus.
        if !now
            && in_browser()
            && let Some(details) = node.get_untracked()
        {
            keep_focus(&details);
        }
        now
    };
    view! {
        <details
            node_ref=node
            class=class_attr("disclosure", class)
            id=move || id.get()
            open=open_attr
            on:toggle=move |ev| {
                let now = is_open(&ev);
                let before = match bind {
                    Some(bind) => bind.value.get_untracked(),
                    None => known.get_untracked(),
                };
                if before != now {
                    known.set(now);
                    if let Some(bind) = bind {
                        bind.set.run(now);
                    }
                    if let Some(callback) = on_toggle {
                        callback.run(now);
                    }
                }
            }
        >
            <summary>
                {summary_text}
                {move || {
                    count
                        .get()
                        .map(|n| match count_label.get() {
                            Some(template) => {
                                let said = fill(&template, &[("n", &n.to_string())]);
                                view! {
                                    <span class="badge">
                                        <span aria-hidden="true">{n}</span>
                                        <span class="sr-only">{said}</span>
                                    </span>
                                }
                                    .into_any()
                            }
                            None => view! { <span class="badge">{n}</span> }.into_any(),
                        })
                }}
                {move || {
                    summary_line
                        .get()
                        .filter(|line| !line.is_empty())
                        .map(|line| view! { <span class="disclosure-line">{line}</span> })
                }}
            </summary>
            <div class="disclosure-body">{children()}</div>
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_level_is_two_to_six() {
        for (asked, given) in [(2, 2), (3, 3), (6, 6), (0, 2), (1, 2), (7, 2)] {
            assert_eq!(heading_level(asked), given, "{asked}");
        }
    }
}
