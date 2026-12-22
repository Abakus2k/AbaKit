//! A Markdown block. The HTML comes from
//! `aba_core::markdown` (pulldown-cmark, CommonMark with tables and strikethrough), the one
//! renderer this flow and aba-kit's maud twin `ui::markdown` share, so both twins show the same
//! HTML; its module doc has the rules (raw HTML shown as text, safe addresses only) and what the
//! options of 0.5.0 do (heading ids, links to another site in a new tab, task lists, the text
//! hook) and of 0.7.0 (the address hook, footnotes, HTML comments dropped).
//!
//! Markup: docs/markup-contract.md, section 3 (Markdown; fixtures `flows/markdown*`).

use leptos::prelude::*;

pub use aba_core::markdown::{
    AddressHook, MarkdownOptions, TextHook, heading_id, safe_url, to_html, to_html_with,
    to_html_with_address, to_html_with_ids,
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
/// <Markdown text=rules row_headers=true />
/// <Markdown text=note footnotes=true id_prefix=format!("note-{id}") />
/// <Markdown text=file footnotes=true drop_html_comments=true
///     address_hook=Callback::new(|(url, image): (String, bool)| route(&url, image)) />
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
    /// block (`md-steps`, `md-steps-1`, `md-steps-2`); the prefix (0.7.0) keeps them apart from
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
    /// Footnotes: `text[^a]` and `[^a]: the note`; the ids are `md-fn-1`, `md-fn-2`, ... in the
    /// order the labels appear.
    #[prop(optional)]
    footnotes: bool,
    /// HTML comments (`<!-- note -->`) are dropped instead of shown as text.
    #[prop(optional)]
    drop_html_comments: bool,
    /// The app's check of every link's and picture's address: it gets the address and whether it
    /// is a picture, and returns the address to use, or `None` to keep the link's text only (a
    /// picture's alt text). The kit's own rule (`safe_url`) comes first and applies again to what
    /// the hook returns.
    #[prop(optional)]
    address_hook: Option<Callback<(String, bool), Option<String>>>,
    /// The first cell of each body row of a table names its row (0.11.0): `th[scope=row]`, and
    /// the first column keeps a readable width and its place while the others scroll.
    #[prop(optional)]
    row_headers: bool,
    /// A prefix of the block's own for the ids of its headings and footnotes (0.11.0):
    /// `md-<prefix>-...`. Ids are unique within one block only, so a page with more than one
    /// footnoted block gives each its own.
    #[prop(optional, into)]
    id_prefix: MaybeProp<String>,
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
            .footnotes(footnotes)
            .drop_html_comments(drop_html_comments)
            .row_headers(row_headers)
            .lang(page_lang.get());
        let prefix = id_prefix.get().unwrap_or_default();
        text.with(|source| {
            let pass = text_hook.map(|hook| move |words: &str| hook.run(words.to_string()));
            let route = address_hook
                .map(|hook| move |url: &str, image: bool| hook.run((url.to_string(), image)));
            to_html_with_ids(
                source,
                options,
                &prefix,
                pass.as_ref().map(|hook| hook as TextHook<'_>),
                route.as_ref().map(|hook| hook as AddressHook<'_>),
            )
        })
    });
    let class = move || match class.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("md {more}"),
        None => "md".to_string(),
    };
    view! { <div class=class lang=move || lang.get() inner_html=move || html.get()></div> }
}
