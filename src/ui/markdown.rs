//! The maud twin of aba-ui's
//! `Markdown` flow: the same `div.md` block with the HTML of
//! `aba_core::markdown`, the renderer both twins share, so it matches the fixtures
//! `flows/markdown*` exactly as the Leptos flow does. A server-rendered page needs no script for
//! it: raw HTML in the source is shown as text, a link keeps only safe addresses, a table
//! column's alignment is a class (`md-left`, `md-center`, `md-right`), never a style attribute.

use aba_core::markdown::{AddressHook, MarkdownOptions, TextHook, to_html_with_ids};
use maud::{Markup, PreEscaped, Render, html};

use super::util::class_list;
use crate::Lang;

/// Markdown in a block (`div.md`) with the rules of 0.4: the twin of aba-ui's
/// `<Markdown text=.. />` (fixture `flows/markdown`). [`Markdown`] has the options of 0.5.0.
///
/// ```
/// use aba_kit::ui::markdown;
///
/// let html = markdown("Mix **well**. <b>raw</b>").into_string();
/// assert_eq!(
///     html,
///     "<div class=\"md\"><p>Mix <strong>well</strong>. &lt;b&gt;raw&lt;/b&gt;</p>\n</div>"
/// );
/// ```
pub fn markdown(source: &str) -> Markup {
    Markdown::new(Lang::default(), source).render()
}

/// Markdown in a block (`div.md`), with the options of 0.5.0 (heading ids, links to another site
/// in a new tab, task lists, the app's own pass over the text outside code) and of 0.7.0
/// (footnotes, HTML comments dropped, the app's check of every address). `lang` is the
/// page's language (the words a screen reader hears after a link that opens a new tab and before
/// a task item).
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::Markdown;
/// use maud::Render;
///
/// let page = Markdown::new(Lang::English, "## Steps\n\n- [x] Flour\n\n[Shop](https://example.org)")
///     .heading_ids()
///     .task_lists()
///     .external_links()
///     .render()
///     .into_string();
/// assert!(page.contains("<h2 id=\"md-steps\">Steps</h2>"));
/// assert!(page.contains(
///     "<input class=\"md-task\" type=\"checkbox\" disabled checked aria-hidden=\"true\">\
///      <span class=\"sr-only\">Done: </span>Flour"
/// ));
/// assert!(page.contains("target=\"_blank\" rel=\"noopener noreferrer\""));
/// assert!(page.contains("<span class=\"sr-only\"> (opens in a new tab)</span>"));
/// ```
#[derive(Clone)]
pub struct Markdown<'a> {
    source: String,
    options: MarkdownOptions,
    text_hook: Option<TextHook<'a>>,
    address_hook: Option<AddressHook<'a>>,
    content_lang: Option<String>,
    class: Option<String>,
    id_prefix: String,
}

impl<'a> Markdown<'a> {
    /// The Markdown `source` on a page in `lang`, with the rules of 0.4 until an option is set.
    pub fn new(lang: Lang, source: impl Into<String>) -> Markdown<'a> {
        Markdown {
            source: source.into(),
            options: MarkdownOptions::new().lang(lang),
            text_hook: None,
            address_hook: None,
            content_lang: None,
            class: None,
            id_prefix: String::new(),
        }
    }

    /// Headings get `md-` and GitHub's id (`## Next time` is `md-next-time`), unique in the
    /// block (`md-steps`, `md-steps-1`, `md-steps-2`); the prefix (0.7.0) keeps them apart from
    /// the page's own ids, and a link in the block to `#next-time` is pointed at its heading.
    pub fn heading_ids(mut self) -> Markdown<'a> {
        self.options = self.options.heading_ids(true);
        self
    }

    /// A link to another site (`http:`, `https:`, `//`) opens in a new tab
    /// (`target="_blank" rel="noopener noreferrer"`) and tells a screen reader so, in the page's
    /// language.
    pub fn external_links(mut self) -> Markdown<'a> {
        self.options = self.options.external_links(true);
        self
    }

    /// `- [x] done` and `- [ ] open` are task items with a disabled checkbox.
    pub fn task_lists(mut self) -> Markdown<'a> {
        self.options = self.options.task_lists(true);
        self
    }

    /// The app's own pass over the text outside code (`aba_core::markdown::TextHook`): it gets a
    /// run of text as written and returns the HTML for it (escaping what it keeps), or `None`.
    pub fn text_hook(mut self, hook: TextHook<'a>) -> Markdown<'a> {
        self.text_hook = Some(hook);
        self
    }

    /// Footnotes: `text[^a]` and `[^a]: the note`; the ids are `md-fn-1`, `md-fn-2`, ... in the
    /// order the labels appear.
    pub fn footnotes(mut self) -> Markdown<'a> {
        self.options = self.options.footnotes(true);
        self
    }

    /// HTML comments (`<!-- note -->`) are dropped instead of shown as text.
    pub fn drop_html_comments(mut self) -> Markdown<'a> {
        self.options = self.options.drop_html_comments(true);
        self
    }

    /// The app's check of every link's and picture's address
    /// (`aba_core::markdown::AddressHook`): it gets the address and whether it is a picture, and
    /// returns the address to use, or `None` to keep the link's text only (a picture's alt text).
    /// The kit's own rule comes first and applies again to what the hook returns.
    pub fn address_hook(mut self, hook: AddressHook<'a>) -> Markdown<'a> {
        self.address_hook = Some(hook);
        self
    }

    /// The first cell of each body row of a table names its row (0.11.0): `th[scope=row]`, and
    /// the first column keeps a readable width and its place while the others scroll.
    ///
    /// ```
    /// use aba_kit::Lang;
    /// use aba_kit::ui::Markdown;
    /// use maud::Render;
    ///
    /// let rules = Markdown::new(Lang::English, "| Case | A |\n|---|---|\n| Rain | yes |")
    ///     .row_headers()
    ///     .render()
    ///     .into_string();
    /// assert!(rules.contains("<th scope=\"row\">Rain</th><td>yes</td>"));
    /// ```
    pub fn row_headers(mut self) -> Markdown<'a> {
        self.options = self.options.row_headers(true);
        self
    }

    /// A prefix of the block's own for the ids of its headings and footnotes (0.11.0):
    /// `md-<prefix>-...`. Ids are unique within one block only, so a page with more than one
    /// footnoted block gives each its own.
    pub fn id_prefix(mut self, prefix: impl Into<String>) -> Markdown<'a> {
        self.id_prefix = prefix.into();
        self
    }

    /// The content's language (`de`, `en`) when it differs from the page's: the block's `lang`.
    pub fn content_lang(mut self, lang: impl Into<String>) -> Markdown<'a> {
        self.content_lang = Some(lang.into());
        self
    }

    /// More classes on the block, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Markdown<'a> {
        self.class = Some(class.into());
        self
    }
}

impl std::fmt::Debug for Markdown<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Markdown")
            .field("source", &self.source)
            .field("options", &self.options)
            .field("text_hook", &self.text_hook.is_some())
            .field("address_hook", &self.address_hook.is_some())
            .field("content_lang", &self.content_lang)
            .field("class", &self.class)
            .field("id_prefix", &self.id_prefix)
            .finish()
    }
}

impl Render for Markdown<'_> {
    fn render(&self) -> Markup {
        let inner = to_html_with_ids(
            &self.source,
            self.options,
            &self.id_prefix,
            self.text_hook,
            self.address_hook,
        );
        html! {
            div class=(class_list("md", &[self.class.as_deref()])) lang=[self.content_lang.as_deref()] {
                (PreEscaped(inner))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_block_takes_a_content_language_and_a_class() {
        let html = Markdown::new(Lang::English, "Hallo")
            .content_lang("de")
            .class("intro")
            .render()
            .into_string();
        assert_eq!(
            html,
            "<div class=\"md intro\" lang=\"de\"><p>Hallo</p>\n</div>"
        );
    }

    #[test]
    fn the_hint_after_an_outside_link_is_in_the_pages_language() {
        let de = Markdown::new(Lang::German, "[Laden](https://example.org)")
            .external_links()
            .render()
            .into_string();
        assert!(de.contains("(öffnet in einem neuen Tab)"), "{de}");
        let plain = markdown("[Shop](https://example.org)").into_string();
        assert!(!plain.contains("target"), "{plain}");
    }

    #[test]
    fn footnotes_comments_and_addresses_are_options_of_the_block() {
        let route = |url: &str, image: bool| -> Option<String> {
            (!url.contains(':'))
                .then(|| format!("{}?path={url}", if image { "/pic" } else { "/view" }))
        };
        let html = Markdown::new(
            Lang::English,
            "A[^1] <!-- hidden --> [x](a.md) ![y](b.png) [z](https://example.org)\n\n[^1]: Note.",
        )
        .footnotes()
        .drop_html_comments()
        .address_hook(&route)
        .render()
        .into_string();
        for part in [
            "<sup class=\"footnote-reference\"><a href=\"#md-fn-1\">1</a></sup>",
            "<div class=\"footnote-definition\" id=\"md-fn-1\">",
            "<a href=\"/view?path=a.md\">x</a>",
            "<img src=\"/pic?path=b.png\" alt=\"y\" />",
            " z",
        ] {
            assert!(html.contains(part), "{part} in {html}");
        }
        assert!(
            !html.contains("hidden") && !html.contains("example.org"),
            "{html}"
        );
        let plain = Markdown::new(Lang::English, "A[^1] <!-- c -->")
            .render()
            .into_string();
        assert!(
            plain.contains("[^1]") && plain.contains("&lt;!-- c --&gt;"),
            "{plain}"
        );
        assert!(
            format!(
                "{:?}",
                Markdown::new(Lang::English, "x").address_hook(&route)
            )
            .contains("address_hook: true")
        );
    }

    #[test]
    fn the_text_hook_runs_outside_code() {
        let hook = |text: &str| Some(text.to_uppercase());
        let html = Markdown::new(Lang::English, "abc `def`")
            .text_hook(&hook)
            .render()
            .into_string();
        assert!(html.contains("<p>ABC <code>def</code></p>"), "{html}");
        assert!(
            format!("{:?}", Markdown::new(Lang::English, "x").text_hook(&hook))
                .contains("text_hook: true")
        );
    }
}
