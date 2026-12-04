//! Owner: W3. A Markdown block (pulldown-cmark, CommonMark with tables and strikethrough).
//!
//! The source is the app's data, often typed by a person, so the block never runs or loads
//! anything the CSP would refuse: raw HTML in the source is shown as text (an HTML block as a
//! paragraph of text); a link keeps only `http`, `https`, `mailto` and addresses without a
//! scheme (anything else, `javascript:` above all, shows as its plain text); a picture keeps only
//! same-origin addresses and `data:image/` (the CSP's `img-src 'self' data:`), anything else
//! shows as its alt text.
//!
//! Markup: docs/markup-contract.md, section 3 (Markdown; fixture `flows/markdown`).

use leptos::prelude::*;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};

/// Whether `url` may stay a link (`image == false`) or a picture's source (`image == true`).
pub fn safe_url(url: &str, image: bool) -> bool {
    let url = url.trim();
    if image && url.starts_with("//") {
        // Another host without a scheme: the CSP refuses it.
        return false;
    }
    let Some(colon) = url.find(':') else {
        return true;
    };
    let before = &url[..colon];
    if before.contains(['/', '?', '#']) {
        // A colon in a path, query or fragment: no scheme.
        return true;
    }
    let scheme = before.to_ascii_lowercase();
    if image {
        scheme == "data"
            && url[colon + 1..]
                .trim_start()
                .to_ascii_lowercase()
                .starts_with("image/")
    } else {
        matches!(scheme.as_str(), "http" | "https" | "mailto")
    }
}

/// Markdown to HTML with the rules of this module (raw HTML as text, safe addresses only).
pub fn to_html(src: &str) -> String {
    // For every open link or picture: whether its tags were left out.
    let mut dropped: Vec<bool> = Vec::new();
    let events = Parser::new_ext(src, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH)
        .filter_map(move |event| match event {
            Event::Html(raw) | Event::InlineHtml(raw) => Some(Event::Text(raw)),
            Event::Start(Tag::HtmlBlock) => Some(Event::Start(Tag::Paragraph)),
            Event::End(TagEnd::HtmlBlock) => Some(Event::End(TagEnd::Paragraph)),
            Event::Start(Tag::Link { ref dest_url, .. }) => {
                let keep = safe_url(dest_url, false);
                dropped.push(!keep);
                keep.then_some(event)
            }
            Event::Start(Tag::Image { ref dest_url, .. }) => {
                let keep = safe_url(dest_url, true);
                dropped.push(!keep);
                keep.then_some(event)
            }
            Event::End(TagEnd::Link) | Event::End(TagEnd::Image) => {
                let was_dropped = dropped.pop().unwrap_or(false);
                (!was_dropped).then_some(event)
            }
            other => Some(other),
        });
    let mut out = String::with_capacity(src.len() * 3 / 2);
    html::push_html(&mut out, events);
    // A table column's alignment comes as a style attribute, which the CSP refuses: a class of
    // the theme instead. A text cannot hold the pattern (its `>` is written `&gt;`).
    for (side, class) in [
        ("left", "md-left"),
        ("center", "md-center"),
        ("right", "md-right"),
    ] {
        out = out.replace(
            &format!(" style=\"text-align: {side}\">"),
            &format!(" class=\"{class}\">"),
        );
    }
    out
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_html_is_text() {
        let h = to_html("a <script>x()</script> **b**");
        assert!(!h.contains("<script>"), "{h}");
        assert!(h.contains("&lt;script&gt;"), "{h}");
        assert!(h.contains("<strong>b</strong>"), "{h}");
        let block = to_html("<div onclick=\"x()\">\nhello\n</div>\n\nafter");
        assert!(!block.contains("<div"), "{block}");
        assert!(block.starts_with("<p>&lt;div"), "{block}");
        assert!(block.contains("<p>after</p>"), "{block}");
    }

    #[test]
    fn tables_lists_code_and_strikethrough_render() {
        let h = to_html("| a | b |\n|---|---|\n| 1 | 2 |\n\n- one\n- two\n\n`x < y`\n\n~~old~~");
        assert!(h.contains("<table>"), "{h}");
        assert!(h.contains("<li>one</li>"), "{h}");
        assert!(h.contains("<code>x &lt; y</code>"), "{h}");
        assert!(h.contains("<del>old</del>"), "{h}");
    }

    #[test]
    fn a_column_alignment_is_a_class_not_a_style() {
        let h = to_html(
            "| a | b | c |\n|:--|:-:|--:|\n| 1 | 2 | 3 |\n\nA text: style=\"text-align: right\">",
        );
        assert!(!h.contains("<th style") && !h.contains("<td style"), "{h}");
        assert!(h.contains("<th class=\"md-left\">a</th>"), "{h}");
        assert!(h.contains("<td class=\"md-center\">2</td>"), "{h}");
        assert!(h.contains("<td class=\"md-right\">3</td>"), "{h}");
        // The same words in a text stay text.
        assert!(h.contains("right\"&gt;</p>"), "{h}");
    }

    #[test]
    fn only_safe_addresses_stay_links_and_pictures() {
        assert!(safe_url("https://example.org/a", false));
        assert!(safe_url("mailto:someone@example.org", false));
        assert!(safe_url("/recipes/3", false));
        assert!(safe_url("#steps", false));
        assert!(safe_url("notes/a:b", false));
        assert!(!safe_url("javascript:alert(1)", false));
        assert!(!safe_url(" JavaScript:alert(1)", false));
        assert!(!safe_url("java\tscript:alert(1)", false));
        assert!(!safe_url("data:text/html,x", false));
        assert!(safe_url("/img/a.png", true));
        assert!(safe_url("data:image/png;base64,AAAA", true));
        assert!(!safe_url("https://elsewhere.example/a.png", true));
        assert!(!safe_url("//elsewhere.example/a.png", true));

        let h = to_html("[bad](javascript:alert(1)) and [good](https://example.org)");
        assert!(!h.contains("javascript"), "{h}");
        assert!(h.contains("bad and"), "{h}");
        assert!(
            h.contains("<a href=\"https://example.org\">good</a>"),
            "{h}"
        );
        let img = to_html("![a cat](https://elsewhere.example/cat.png) ![dot](/dot.png)");
        assert!(!img.contains("elsewhere"), "{img}");
        assert!(img.contains("a cat"), "{img}");
        assert!(img.contains("<img src=\"/dot.png\" alt=\"dot\""), "{img}");
        // A picture inside a link: both rules apply, the nesting holds.
        let nested = to_html("[![x](https://elsewhere.example/x.png)](/to)");
        assert!(nested.contains("<a href=\"/to\">x</a>"), "{nested}");
    }
}
