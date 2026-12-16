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

use aba_core::fill;
use leptos::prelude::*;

use super::common::class_attr;
use crate::form::Bind;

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
    /// save) and writes the person's toggle back into it. Takes the place of `open`.
    #[prop(optional, into)]
    bind: Option<Bind<bool>>,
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
    let label = move || title.get();
    let summary_text = match heading.map(heading_level) {
        Some(3) => view! { <h3>{label}</h3> }.into_any(),
        Some(4) => view! { <h4>{label}</h4> }.into_any(),
        Some(5) => view! { <h5>{label}</h5> }.into_any(),
        Some(6) => view! { <h6>{label}</h6> }.into_any(),
        Some(_) => view! { <h2>{label}</h2> }.into_any(),
        None => view! { {label} }.into_any(),
    };
    view! {
        <details
            class=class_attr("disclosure", class)
            id=move || id.get()
            open=is_open_now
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
