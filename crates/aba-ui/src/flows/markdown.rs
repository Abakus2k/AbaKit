//! Owner: blocks (the 0.5.0 wave; was W3). A Markdown block. The HTML comes from
//! `aba_core::markdown` (pulldown-cmark, CommonMark with tables and strikethrough), the one
//! renderer this flow and aba-kit's maud twin `ui::markdown` share, so both twins show the same
//! HTML; its module doc has the rules (raw HTML shown as text, safe addresses only).
//!
//! Markup: docs/markup-contract.md, section 3 (Markdown; fixture `flows/markdown`).

use leptos::prelude::*;

pub use aba_core::markdown::{safe_url, to_html};

/// Markdown in a block (`div.md`), styled by the theme (headings, lists, code, tables, quotes).
/// `lang` marks content in another language than the page.
#[component]
pub fn Markdown(
    /// The Markdown source.
    #[prop(into)]
    text: Signal<String>,
    /// The content's language (`de`, `en`) when it differs from the page's.
    #[prop(optional, into)]
    lang: MaybeProp<String>,
    /// More classes on the block, for layout only.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let html = Memo::new(move |_| to_html(&text.get()));
    let class = move || match class.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("md {more}"),
        None => "md".to_string(),
    };
    view! { <div class=class lang=move || lang.get() inner_html=move || html.get()></div> }
}
