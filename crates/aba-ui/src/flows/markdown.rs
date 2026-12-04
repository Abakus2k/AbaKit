//! Owner: blocks (the 0.5.0 wave; was W3). A Markdown block. The HTML comes from
//! `aba_core::markdown` (pulldown-cmark, CommonMark with tables and strikethrough), the one
//! renderer this flow and aba-kit's maud twin `ui::markdown` share, so both twins show the same
//! HTML; its module doc has the rules (raw HTML shown as text, safe addresses only) and what the
//! options of 0.5.0 do (heading ids, links to another site in a new tab, task lists, the text
//! hook).
//!
//! Markup: docs/markup-contract.md, section 3 (Markdown; fixtures `flows/markdown*`).

use leptos::prelude::*;

pub use aba_core::markdown::{
    MarkdownOptions, TextHook, heading_id, safe_url, to_html, to_html_with,
};

use crate::lang::use_lang;

/// Markdown in a block (`div.md`), styled by the theme (headings, lists, code, tables, quotes).
/// `lang` marks content in another language than the page. Without the options of 0.5.0 the HTML
/// is that of 0.4.
///
/// ```ignore
/// <Markdown text=notes />
/// <Markdown text=log heading_ids=true external_links=true task_lists=true />
/// <Markdown text=page text_hook=Callback::new(|text: String| symbols_html(&text)) />
/// ```
#[component]
pub fn Markdown(
    /// The Markdown source.
    #[prop(into)]
    text: Signal<String>,
    /// The content's language (`de`, `en`) when it differs from the page's.
    #[prop(optional, into)]
    lang: MaybeProp<String>,
    /// Headings get `md-` and GitHub's id (`## Next time` is `md-next-time`), unique in the
    /// block (`md-steps`, `md-steps-1`, `md-steps-2`); the prefix (0.5.1) keeps them apart from
    /// the page's own ids, and a link in the block to `#next-time` is pointed at its heading.
    #[prop(optional)]
    heading_ids: bool,
    /// A link to another site (`http:`, `https:`, `//`) opens in a new tab
    /// (`target="_blank" rel="noopener noreferrer"`) and tells a screen reader so, in the app's
    /// language (`flows.opens_in_new_tab`).
    #[prop(optional)]
    external_links: bool,
    /// `- [x] done` and `- [ ] open` are task items with a disabled checkbox.
    #[prop(optional)]
    task_lists: bool,
    /// The app's own pass over the text outside code (symbols, units): it gets a run of text as
    /// written and returns the HTML for it (escaping what it keeps of the text), or `None` to keep
    /// the text. Not called for code, a picture's alt text or raw HTML.
    #[prop(optional)]
    text_hook: Option<Callback<String, Option<String>>>,
    /// More classes on the block, for layout only.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let page_lang = use_lang();
    let html = Memo::new(move |_| {
        let options = MarkdownOptions::new()
            .heading_ids(heading_ids)
            .external_links(external_links)
            .task_lists(task_lists)
            .lang(page_lang.get());
        text.with(|source| match text_hook {
            Some(hook) => {
                let pass = move |words: &str| hook.run(words.to_string());
                to_html_with(source, options, Some(&pass))
            }
            None => to_html_with(source, options, None),
        })
    });
    let class = move || match class.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("md {more}"),
        None => "md".to_string(),
    };
    view! { <div class=class lang=move || lang.get() inner_html=move || html.get()></div> }
}
