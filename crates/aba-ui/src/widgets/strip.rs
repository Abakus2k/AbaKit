//! A strip of live values that stays in view (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixture `live/strip`, which the maud twin
//! (`aba_kit::ui::StatusStrip`) matches.
//!
//! [`StatusStrip`] holds four to eight [`Readout`](super::live::Readout)s in the compact size, in
//! one row where there is room and in two lines on a phone, and a control at its end. In an app it
//! goes into the frame ([`AppFrame`](crate::AppFrame)'s `strip`), which keeps it at the top of the
//! window on every page.

use leptos::prelude::*;

use super::common::class_attr;

/// A named row of compact values with a control at its end.
///
/// ```ignore
/// <AppFrame app="Plant" nav path strip=move || view! {
///     <StatusStrip label="Plant status" end=|| view! { <Button label="Stop" on_click=stop /> }>
///         <Readout label="Level" value=level unit="m" size=ReadoutSize::Compact />
///         <Readout label="Flow" value=flow unit="l/s" state=flow_state size=ReadoutSize::Compact />
///     </StatusStrip>
/// }>...</AppFrame>
/// ```
#[component]
pub fn StatusStrip(
    /// What the values are about; it names the region.
    #[prop(into)]
    label: Signal<String>,
    /// A control at the end of the strip (a button), as high as the strip.
    #[prop(optional, into)]
    end: Option<ViewFn>,
    #[prop(optional, into)] class: MaybeProp<String>,
    /// The values: `Readout`s with `size=ReadoutSize::Compact`.
    children: Children,
) -> impl IntoView {
    view! {
        <div class=class_attr("strip", class) role="region" aria-label=move || label.get()>
            <div class="strip-values">{children()}</div>
            {end.map(|end| view! { <div class="strip-end">{end.run()}</div> })}
        </div>
    }
}
