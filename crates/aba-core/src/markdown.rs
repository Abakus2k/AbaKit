//! The one Markdown renderer of
//! both twins: aba-ui's `Markdown` flow and aba-kit's maud twin `ui::markdown` call it, so a
//! server-rendered page and a client-rendered page show the same HTML for the same source.
//! Feature `markdown` (pulldown-cmark, CommonMark with tables and strikethrough). Moved here from
//! aba-ui's `flows/markdown.rs` in 0.5.0; `aba_ui::flows::markdown::{to_html, safe_url}`
//! re-export it.
//!
//! The source is the app's data, often typed by a person, so the HTML never runs or loads
//! anything the CSP would refuse: raw HTML in the source is shown as text (an HTML block as a
//! paragraph of text); a link keeps only `http`, `https`, `mailto` and addresses without a
//! scheme (anything else, `javascript:` above all, shows as its plain text); a picture keeps only
//! same-origin addresses and `data:image/` (the CSP's `img-src 'self' data:`), anything else
//! shows as its alt text. A table column's alignment is a class (`md-left`, `md-center`,
//! `md-right`), never a style attribute.
//!
//! What 0.5.0 adds, each switched on in [`MarkdownOptions`] (all off: exactly the HTML of 0.4,
//! [`to_html`]):
//!
//! - heading ids: `md-` and the id GitHub makes (`## Next time (B2)` is `md-next-time-b2`), made
//!   unique in the document with `-1`, `-2`; the prefix (0.7.0) keeps them apart from the page's
//!   own ids, and a link inside the document to `#steps` is pointed at `#md-steps`;
//! - links to another site (`http`, `https`, `//`) open in a new tab
//!   (`target="_blank" rel="noopener noreferrer"`) and say so to a screen reader in the page's
//!   language (`span.sr-only` with `texts.flows.opens_in_new_tab` at the end of the link);
//! - task lists (`- [x] done`, `- [ ] open`): a disabled checkbox `input.md-task` at the start of
//!   the item, hidden from a screen reader (`aria-hidden`), which hears the state as a word in
//!   the page's language instead (`span.sr-only` with `texts.flows.task_done` or `task_open`);
//! - a text hook ([`to_html_with`]'s `text`): the app's own pass over the text outside code
//!   (symbols, units), on whole runs of text.
//!
//! What 0.7.0 adds, for an app that renders its own files:
//!
//! - an address hook ([`to_html_with_address`]'s `address`, [`AddressHook`]): the app checks and
//!   rewrites the address of every link and picture; `None` keeps a link's text only (a
//!   picture's alt text);
//! - footnotes ([`MarkdownOptions::footnotes`]): `[^a]` and `[^a]: text`, written as pulldown-cmark
//!   writes them, with the ids in the `md-fn-` namespace and no inline style;
//! - HTML comments dropped ([`MarkdownOptions::drop_html_comments`]) instead of shown as text.
//!
//! What 0.11.0 adds:
//!
//! - row headers ([`MarkdownOptions::row_headers`]): the first cell of each body row of a table is
//!   a `th[scope=row]`, so a screen reader names the row while it moves along it, and the whole
//!   first column keeps a readable width;
//! - an id prefix ([`to_html_with_ids`]): the ids of one block's headings and footnotes are kept
//!   apart from those of another block on the same page (`md-<prefix>-...`).
//!
//! Markup: docs/markup-contract.md, section 3 (Markdown; fixtures `flows/markdown*`).

use std::collections::HashSet;

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, TextMergeStream, html};

use crate::{Lang, texts};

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

/// What the renderer does beyond the rules of 0.4. [`MarkdownOptions::new`] (the `Default`)
/// switches everything off and renders exactly what [`to_html`] renders; [`MarkdownOptions::all`]
/// switches everything on.
///
/// ```
/// use aba_core::Lang;
/// use aba_core::markdown::{MarkdownOptions, to_html_with};
///
/// let options = MarkdownOptions::new().heading_ids(true).lang(Lang::English);
/// assert_eq!(to_html_with("## Steps", options, None), "<h2 id=\"md-steps\">Steps</h2>\n");
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MarkdownOptions {
    heading_ids: bool,
    external_links: bool,
    task_lists: bool,
    footnotes: bool,
    drop_html_comments: bool,
    row_headers: bool,
    lang: Lang,
}

impl MarkdownOptions {
    /// Everything off: the HTML of [`to_html`] (German for the one text it could write).
    pub const fn new() -> Self {
        MarkdownOptions {
            heading_ids: false,
            external_links: false,
            task_lists: false,
            footnotes: false,
            drop_html_comments: false,
            row_headers: false,
            lang: Lang::German,
        }
    }

    /// Everything on: heading ids, links to another site in a new tab, task lists, footnotes,
    /// HTML comments dropped. (The address hook is a function, not an option. Row headers are not
    /// part of it: whether a table's first column names its rows depends on the content.)
    pub const fn all() -> Self {
        MarkdownOptions::new()
            .heading_ids(true)
            .external_links(true)
            .task_lists(true)
            .footnotes(true)
            .drop_html_comments(true)
    }

    /// Headings get ids in a namespace of their own: `md-` and GitHub's id of the heading
    /// ([`heading_id`]: `## Next time (B2)` is `md-next-time-b2`), unique in the document (a
    /// second `## Steps` is `md-steps-1`, a third `md-steps-2`). The prefix keeps them apart from
    /// every id of the page around the Markdown: the shell's `main` ([`RESERVED_IDS`]), a
    /// field's, a widget's (0.7.0; before, a heading "Title" took the id `title` and could
    /// collide with a field's). A link inside the document to a heading as GitHub writes it
    /// (`[see](#next-time-b2)`) is pointed at the heading's id (`#md-next-time-b2`); a link from
    /// another page names the id with its prefix (`/log/b2#md-next-time-b2`). A heading without
    /// a letter or a digit gets none.
    pub const fn heading_ids(mut self, on: bool) -> Self {
        self.heading_ids = on;
        self
    }

    /// A link to another site (`http:`, `https:` or `//`) opens in a new tab
    /// (`target="_blank" rel="noopener noreferrer"`) and ends with a `span.sr-only` that tells a
    /// screen reader so, in [`lang`](Self::lang). The app's own addresses (`/x`, `#x`, `x`) and
    /// `mailto:` stay as they are.
    pub const fn external_links(mut self, on: bool) -> Self {
        self.external_links = on;
        self
    }

    /// `- [x] done` and `- [ ] open` are task items: a disabled checkbox (`input.md-task`,
    /// `aria-hidden`) at the start of the item, then the state for a screen reader
    /// (`span.sr-only`, "Done: " or "Open: " in [`lang`](Self::lang)).
    pub const fn task_lists(mut self, on: bool) -> Self {
        self.task_lists = on;
        self
    }

    /// Footnotes: `text[^a]` and `[^a]: the note` (pulldown-cmark's footnotes). The reference is
    /// `sup.footnote-reference > a[href=#md-fn-1]` with the note's number, the note
    /// `div.footnote-definition#md-fn-1` with `sup.footnote-definition-label`, both without an
    /// inline style. The ids are numbered in the order the labels first appear and start with
    /// `md-fn-`, so a label never takes an id of the page (`[^main]` is no `main`).
    pub const fn footnotes(mut self, on: bool) -> Self {
        self.footnotes = on;
        self
    }

    /// HTML comments (`<!-- note -->`, one line or several, as a block or inside a line) are
    /// dropped instead of shown as text: a file that keeps notes to itself in comments does not
    /// show them. Other raw HTML stays text.
    pub const fn drop_html_comments(mut self, on: bool) -> Self {
        self.drop_html_comments = on;
        self
    }

    /// The first cell of each body row of a table names its row: it is a `th[scope=row]`
    /// instead of a `td` (0.11.0), and the theme gives the whole first column, its head
    /// included, a readable width; it stays in view while the other columns scroll inside the
    /// table's frame.
    /// For tables whose first column says what a row is (a condition, a state, a name).
    pub const fn row_headers(mut self, on: bool) -> Self {
        self.row_headers = on;
        self
    }

    /// The page's language, for the words a screen reader hears after a link that opens a new
    /// tab and before a task item (German by default, as every built-in text).
    pub const fn lang(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }
}

/// The app's pass over the text outside code: it gets a run of text as the person wrote it
/// (unescaped; the runs pulldown-cmark splits at `_` or `*` are joined first) and returns the HTML
/// to put in its place, or `None` to keep the text as it is. What it returns goes into the page
/// unchanged: it must escape what it keeps of the text (`&`, `<`, `>`, `"`) and stay inside the
/// CSP (no `style` attribute, no script). It is not called for code (blocks and inline), for the
/// alt text of a picture, or for raw HTML (which is shown as text).
pub type TextHook<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The app's check of an address (0.7.0): it gets the address of a link or a picture as written
/// (`is_image` tells which) and returns the address to use, or `None` to keep the link's text
/// only (a picture: its alt text). The kit's own rule ([`safe_url`]) comes first (an address it
/// refuses is dropped and the hook is not asked) and applies again to what the hook returns, so a
/// hook cannot let `javascript:` in. It sees an in-document link too (`#steps`): return it as it
/// is to keep it. What it returns is escaped as every address is.
pub type AddressHook<'a> = &'a dyn Fn(&str, bool) -> Option<String>;

/// Markdown to HTML with the rules of this module (raw HTML as text, safe addresses only): the
/// HTML of 0.4, unchanged. [`to_html_with`] has the options of 0.5.0.
pub fn to_html(src: &str) -> String {
    to_html_with(src, MarkdownOptions::new(), None)
}

/// The ids of the page around the Markdown that a heading id must not repeat: the shell's
/// `main#main` (both shells; the skip link's target). Since 0.7.0 every heading id starts with
/// `md-` (a heading "Main" is `md-main`), so none can be one of these, nor any other id of the
/// page.
pub const RESERVED_IDS: &[&str] = &["main"];

/// The namespace of the heading ids (0.7.0): `md-` and the heading's GitHub id.
const ID_PREFIX: &str = "md-";

/// What an open link or picture became.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    /// Not a safe address: its tags are left out, its text stays.
    Dropped,
    /// A link as pulldown-cmark writes it.
    Link,
    /// A link to another site, written with `target` and `rel` and the screen reader's hint.
    External,
    /// A picture (its alt text is an attribute: no hook in it).
    Image,
}

/// Markdown to HTML with `options`, and `text` (when given) over every run of text outside code:
/// see [`TextHook`]. With [`MarkdownOptions::new`] and no hook it is [`to_html`].
///
/// ```
/// use aba_core::markdown::{MarkdownOptions, to_html_with};
///
/// // An app's symbols: m_m is an m with a lowered m.
/// let symbols = |text: &str| -> Option<String> {
///     text.contains("m_m").then(|| text.replace("m_m", "m<sub>m</sub>"))
/// };
/// let html = to_html_with("Set m_m, not `m_m`.", MarkdownOptions::new(), Some(&symbols));
/// assert_eq!(html, "<p>Set m<sub>m</sub>, not <code>m_m</code>.</p>\n");
/// ```
pub fn to_html_with(src: &str, options: MarkdownOptions, text: Option<TextHook<'_>>) -> String {
    to_html_with_address(src, options, text, None)
}

/// [`to_html_with`] and an address hook (0.7.0): `address` (when given) checks and rewrites the
/// address of every link and picture, see [`AddressHook`]. With `None` it is [`to_html_with`].
///
/// ```
/// use aba_core::markdown::{MarkdownOptions, to_html_with_address};
///
/// // Links go into /view?path=, pictures through /pic?path=; anything with a scheme is dropped.
/// let route = |url: &str, image: bool| -> Option<String> {
///     if url.contains(':') {
///         return None;
///     }
///     let page = if image { "/pic" } else { "/view" };
///     Some(format!("{page}?path={url}"))
/// };
/// let html = to_html_with_address(
///     "[a](notes/b.md) ![c](c.png) [d](https://example.org)",
///     MarkdownOptions::new(),
///     None,
///     Some(&route),
/// );
/// assert_eq!(
///     html,
///     "<p><a href=\"/view?path=notes/b.md\">a</a> <img src=\"/pic?path=c.png\" alt=\"c\" /> d</p>\n"
/// );
/// ```
pub fn to_html_with_address(
    src: &str,
    options: MarkdownOptions,
    text: Option<TextHook<'_>>,
    address: Option<AddressHook<'_>>,
) -> String {
    to_html_with_ids(src, options, "", text, address)
}

/// [`to_html_with_address`] for a block that shares its page with other Markdown (0.11.0): the
/// ids of its headings are `md-<id_prefix>-next-time`, those of its footnotes
/// `md-<id_prefix>-fn-1`, and its own links to them follow. Ids are unique within one block only,
/// so give each block of a list or a chat a prefix of its own (a message's number). Letters,
/// digits, `-` and `_` of the prefix are kept, every run of other characters becomes one `-`
/// between them; an empty prefix is none. It matters only with [`MarkdownOptions::heading_ids`] or [`MarkdownOptions::footnotes`].
///
/// ```
/// use aba_core::markdown::{MarkdownOptions, to_html_with_ids};
///
/// let options = MarkdownOptions::new().heading_ids(true);
/// assert_eq!(
///     to_html_with_ids("## Steps", options, "note-7", None, None),
///     "<h2 id=\"md-note-7-steps\">Steps</h2>\n"
/// );
/// ```
pub fn to_html_with_ids(
    src: &str,
    options: MarkdownOptions,
    id_prefix: &str,
    text: Option<TextHook<'_>>,
    address: Option<AddressHook<'_>>,
) -> String {
    let own = id_part(id_prefix);
    let headings = format!("{ID_PREFIX}{own}");
    let footnotes = format!("{ID_PREFIX}{own}fn-");
    // In a table body: whether the next cell is its row's first, and whether that one is open.
    let mut first_cell = false;
    let mut row_head = false;
    let mut parse = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    if options.task_lists {
        parse |= Options::ENABLE_TASKLISTS;
    }
    if options.footnotes {
        parse |= Options::ENABLE_FOOTNOTES;
    }
    let mut events: Vec<Event<'_>> = Vec::new();
    // Every open link or picture, innermost last.
    let mut open: Vec<Open> = Vec::new();
    // The heading being read: where its start is in `events`, and its text so far.
    let mut heading: Option<(usize, String)> = None;
    // The headings' GitHub ids so far (without the prefix): a second "Steps" is "steps-1".
    let mut ids: HashSet<String> = HashSet::new();
    // The footnote labels in the order they first appear: a label's id is `md-fn-` and its place.
    let mut notes: Vec<String> = Vec::new();
    // Dropping HTML comments: inside a comment that goes on in the next piece of raw HTML, and
    // where the paragraph that stands for the current HTML block starts in `events`.
    let mut in_comment = false;
    let mut html_block: Option<usize> = None;
    let mut in_code_block = 0_usize;
    let in_picture = |open: &[Open]| open.contains(&Open::Image);

    for event in TextMergeStream::new(Parser::new_ext(src, parse)) {
        match event {
            Event::Html(raw) | Event::InlineHtml(raw) => {
                let raw = if options.drop_html_comments {
                    // A comment inside a line is one piece; one of a block may run over lines.
                    if html_block.is_none() {
                        in_comment = false;
                    }
                    CowStr::from(without_comments(&raw, &mut in_comment))
                } else {
                    raw
                };
                if !raw.is_empty() {
                    if let Some((_, words)) = heading.as_mut() {
                        words.push_str(&raw);
                    }
                    events.push(Event::Text(raw));
                }
            }
            Event::Start(Tag::HtmlBlock) => {
                html_block = Some(events.len());
                in_comment = false;
                events.push(Event::Start(Tag::Paragraph));
            }
            Event::End(TagEnd::HtmlBlock) => {
                match html_block.take() {
                    // A block that was only comments leaves nothing, not an empty paragraph.
                    Some(at) if options.drop_html_comments && events.len() == at + 1 => {
                        events.truncate(at);
                    }
                    _ => events.push(Event::End(TagEnd::Paragraph)),
                }
            }
            Event::Start(Tag::FootnoteDefinition(label)) => {
                let id = footnote_id(&footnotes, &label, &mut notes);
                events.push(Event::Start(Tag::FootnoteDefinition(CowStr::from(id))));
            }
            Event::FootnoteReference(label) => {
                let id = footnote_id(&footnotes, &label, &mut notes);
                events.push(Event::FootnoteReference(CowStr::from(id)));
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let Some(dest_url) = routed(dest_url, false, address) else {
                    open.push(Open::Dropped);
                    continue;
                };
                if options.external_links && !in_picture(&open) && is_external(&dest_url) {
                    // pulldown-cmark's own start tag (its escaping), with the two attributes.
                    let mut tag = String::new();
                    html::push_html(
                        &mut tag,
                        std::iter::once(Event::Start(Tag::Link {
                            link_type,
                            dest_url,
                            title,
                            id,
                        })),
                    );
                    if tag.ends_with('>') {
                        tag.pop();
                    }
                    tag.push_str(" target=\"_blank\" rel=\"noopener noreferrer\">");
                    events.push(Event::InlineHtml(CowStr::from(tag)));
                    open.push(Open::External);
                } else {
                    events.push(Event::Start(Tag::Link {
                        link_type,
                        dest_url,
                        title,
                        id,
                    }));
                    open.push(Open::Link);
                }
            }
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => match routed(dest_url, true, address) {
                Some(dest_url) => {
                    open.push(Open::Image);
                    events.push(Event::Start(Tag::Image {
                        link_type,
                        dest_url,
                        title,
                        id,
                    }));
                }
                None => open.push(Open::Dropped),
            },
            Event::End(TagEnd::Link) | Event::End(TagEnd::Image) => match open.pop() {
                Some(Open::Dropped) => {}
                Some(Open::External) => {
                    let hint = escape_text(texts(options.lang).flows.opens_in_new_tab);
                    events.push(Event::InlineHtml(CowStr::from(format!(
                        "<span class=\"sr-only\"> {hint}</span></a>"
                    ))));
                }
                _ => events.push(event),
            },
            Event::Start(Tag::CodeBlock(_)) => {
                in_code_block += 1;
                events.push(event);
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = in_code_block.saturating_sub(1);
                events.push(event);
            }
            Event::Start(Tag::Heading { .. }) => {
                if options.heading_ids {
                    heading = Some((events.len(), String::new()));
                }
                events.push(event);
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((at, words)) = heading.take() {
                    let id = unique_id(&heading_id(&words), &mut ids);
                    if let (Some(id), Event::Start(Tag::Heading { id: slot, .. })) =
                        (id, &mut events[at])
                    {
                        *slot = Some(CowStr::from(format!("{headings}{id}")));
                    }
                }
                events.push(event);
            }
            Event::Code(ref code) => {
                if let Some((_, words)) = heading.as_mut() {
                    words.push_str(code);
                }
                events.push(event);
            }
            Event::Text(words) => {
                if let Some((_, heading_words)) = heading.as_mut() {
                    heading_words.push_str(&words);
                }
                let replaced = match text {
                    Some(hook) if in_code_block == 0 && !in_picture(&open) => hook(&words),
                    _ => None,
                };
                match replaced {
                    Some(own) => events.push(Event::InlineHtml(CowStr::from(own))),
                    None => events.push(Event::Text(words)),
                }
            }
            Event::Start(Tag::TableRow) => {
                first_cell = options.row_headers;
                events.push(event);
            }
            // The writer knows a `td` only, so the row's first cell is marked inside and turned
            // into a `th` once it is written; a text cannot hold the mark (its `<` is escaped).
            Event::Start(Tag::TableCell) => {
                events.push(event);
                if first_cell {
                    first_cell = false;
                    row_head = true;
                    events.push(Event::InlineHtml(CowStr::from(ROW_HEAD)));
                }
            }
            Event::End(TagEnd::TableCell) => {
                if row_head {
                    row_head = false;
                    events.push(Event::InlineHtml(CowStr::from(ROW_HEAD_END)));
                }
                events.push(event);
            }
            Event::TaskListMarker(done) => {
                // The checkbox is drawn only: a screen reader hears the state as a word.
                let flows = &texts(options.lang).flows;
                let (checked, state) = if done {
                    (" checked", flows.task_done)
                } else {
                    ("", flows.task_open)
                };
                let state = escape_text(state);
                events.push(Event::InlineHtml(CowStr::from(format!(
                    "<input class=\"md-task\" type=\"checkbox\" disabled{checked} \
                     aria-hidden=\"true\"><span class=\"sr-only\">{state} </span>"
                ))));
            }
            other => events.push(other),
        }
    }

    // A link to a heading of this document as GitHub writes it (`#steps`, or `#%C3%BCber` for
    // "Über") goes to the heading's id in the namespace (`#md-steps`).
    if options.heading_ids {
        for event in &mut events {
            if let Event::Start(Tag::Link { dest_url, .. }) = event {
                let target = dest_url
                    .strip_prefix('#')
                    .filter(|fragment| ids.contains(&percent_decoded(fragment)))
                    .map(|fragment| format!("#{headings}{fragment}"));
                if let Some(target) = target {
                    *dest_url = CowStr::from(target);
                }
            }
        }
    }

    let mut out = String::with_capacity(src.len() * 3 / 2);
    html::push_html(&mut out, events.into_iter());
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
    if options.row_headers {
        out = with_row_headers(&out);
    }
    out
}

/// The marks around the content of a body row's first cell while it is written.
const ROW_HEAD: &str = "<md-row-head>";
const ROW_HEAD_END: &str = "</md-row-head>";

/// `html` with every marked `td` as a `th[scope=row]`, and the marks gone.
fn with_row_headers(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(ROW_HEAD) {
        let before = &rest[..at];
        match before.rfind("<td") {
            Some(cell) => {
                out.push_str(&before[..cell]);
                out.push_str("<th scope=\"row\"");
                out.push_str(&before[cell + 3..]);
            }
            None => out.push_str(before),
        }
        rest = &rest[at + ROW_HEAD.len()..];
    }
    out.push_str(rest);
    out.replace(&format!("{ROW_HEAD_END}</td>"), "</th>")
}

/// The part of an id an app's prefix adds: its letters, digits, `-` and `_`, every run of other
/// characters as one `-` between them (so `1.11` and `11.1` stay apart), and a `-` after them;
/// nothing for a prefix without a character to keep.
fn id_part(prefix: &str) -> String {
    let mut part = prefix
        .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if !part.is_empty() {
        part.push('-');
    }
    part
}

/// The address of a link or picture after the rules: `None` when the kit refuses it or the app's
/// hook (when given) drops it or returns an address the kit refuses; else the address to write.
fn routed<'a>(
    url: CowStr<'a>,
    image: bool,
    address: Option<AddressHook<'_>>,
) -> Option<CowStr<'a>> {
    if !safe_url(&url, image) {
        return None;
    }
    let Some(hook) = address else {
        return Some(url);
    };
    hook(&url, image)
        .filter(|own| safe_url(own, image))
        .map(CowStr::from)
}

/// The id of footnote `label`: `namespace` (`md-fn-`, with a block's own prefix) and its place
/// among the labels so far (a label's number is the order it first appears, as pulldown-cmark
/// counts), so it holds only safe characters.
fn footnote_id(namespace: &str, label: &str, notes: &mut Vec<String>) -> String {
    let place = match notes.iter().position(|known| known == label) {
        Some(at) => at,
        None => {
            notes.push(label.to_string());
            notes.len() - 1
        }
    };
    format!("{namespace}{}", place + 1)
}

/// `raw` HTML without its comments (`<!-- .. -->`); `in_comment` carries a comment that is still
/// open at the end of this piece into the next one. Nothing is left when only whitespace is.
fn without_comments(raw: &str, in_comment: &mut bool) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    let mut removed = false;
    loop {
        if *in_comment {
            removed = true;
            match rest.find("-->") {
                Some(end) => {
                    rest = &rest[end + 3..];
                    *in_comment = false;
                }
                None => break,
            }
        } else {
            match rest.find("<!--") {
                Some(start) => {
                    out.push_str(&rest[..start]);
                    rest = &rest[start + 4..];
                    *in_comment = true;
                }
                None => {
                    out.push_str(rest);
                    break;
                }
            }
        }
    }
    if removed && out.trim().is_empty() {
        out.clear();
    }
    out
}

/// A link to another site: `http:`, `https:` (any case) or `//` (another host, no scheme).
fn is_external(url: &str) -> bool {
    let url = url.trim();
    let starts = |prefix: &str| {
        url.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    };
    url.starts_with("//") || starts("http://") || starts("https://")
}

/// A heading's id the way GitHub makes it: lower case, a space is `-`, letters, digits, `-` and
/// `_` stay, everything else goes ("Next time (B2)" is "next-time-b2"). The id on the page is
/// `md-` and this (`md-next-time-b2`, since 0.7.0), made unique in the document: this is what a
/// link inside the document names (`#next-time-b2`) and what the renderer points at the prefixed
/// id; a link from another page names the prefix.
pub fn heading_id(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// `base`, or `base-1`, `base-2`, ... when the document has it already; `None` for an empty base.
fn unique_id(base: &str, ids: &mut HashSet<String>) -> Option<String> {
    if base.is_empty() {
        return None;
    }
    let mut id = base.to_string();
    let mut n = 1;
    while !ids.insert(id.clone()) {
        id = format!("{base}-{n}");
        n += 1;
    }
    Some(id)
}

/// `text` with its `%XX` escapes decoded as UTF-8 (a fragment as a browser compares it with an
/// id); `text` as written when the escapes are not UTF-8.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| bytes.get(i + 1..i + 3))
            .flatten()
            .filter(|hex| hex.iter().all(u8::is_ascii_hexdigit))
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

/// A built-in text for the HTML body.
fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The renderer of 0.4, as it was (a filter over the parser's events): [`to_html`] must give
    /// the same bytes for every source.
    fn to_html_0_4(src: &str) -> String {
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
        let mut out = String::new();
        html::push_html(&mut out, events);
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

    const SOURCES: &[&str] = &[
        "## Steps\n\nMix **well**.\n\n<b>raw</b>",
        "a <script>x()</script> **b** m_m and a_b_c *x*y_z_",
        "<div onclick=\"x()\">\nhello\n</div>\n\nafter",
        "| a | b | c |\n|:--|:-:|--:|\n| 1 | 2 | 3 |",
        "- one\n- two\n  - three\n\n1. a\n2. b\n\n> quote\n\n---\n\n~~old~~",
        "```rust\nfn main() { let a = 1 < 2; }\n```\n\n    indented <code>\n",
        "[bad](javascript:alert(1)) [good](https://example.org \"T\") [mail](mailto:a@b.c)",
        "![a cat](https://elsewhere.example/cat.png) ![dot](/dot.png) [![x](/x.png)](/to)",
        "- [ ] open\n- [x] done\n\n# One\n# One\n## Two & three `code`",
        "line one  \nline two\\\nthree & four < five > six \"seven\" 'eight'",
    ];

    #[test]
    fn without_options_the_html_is_the_html_of_0_4() {
        for src in SOURCES {
            assert_eq!(to_html(src), to_html_0_4(src), "{src:?}");
            assert_eq!(
                to_html_with(src, MarkdownOptions::new(), None),
                to_html_0_4(src),
                "{src:?}"
            );
        }
    }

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

    #[test]
    fn prefixes_that_differ_give_ids_that_differ() {
        assert_eq!(id_part("1.11"), "1-11-");
        assert_eq!(id_part("11.1"), "11-1-");
        assert_eq!(id_part(" my note "), "my-note-");
        assert_eq!(id_part("a:b"), "a-b-");
        assert_eq!(id_part(""), "");
    }

    #[test]
    fn heading_ids_are_githubs_and_unique() {
        assert_eq!(heading_id("Next time (B002 ideas)"), "next-time-b002-ideas");
        assert_eq!(heading_id(" Über uns "), "über-uns");
        assert_eq!(heading_id("a_b-c d"), "a_b-c-d");
        assert_eq!(heading_id("?!"), "");
        let ids = MarkdownOptions::new().heading_ids(true);
        let h = to_html_with(
            "# Steps\n\n## Steps\n\n### Steps\n\n## Steps-1\n\n## `x < y` & *z*\n\n## ?!",
            ids,
            None,
        );
        for part in [
            "<h1 id=\"md-steps\">Steps</h1>",
            "<h2 id=\"md-steps-1\">Steps</h2>",
            "<h3 id=\"md-steps-2\">Steps</h3>",
            // A heading that reads like a made id gets a number of its own.
            "<h2 id=\"md-steps-1-1\">Steps-1</h2>",
            "<h2 id=\"md-x--y--z\"><code>x &lt; y</code> &amp; <em>z</em></h2>",
            "<h2>?!</h2>",
        ] {
            assert!(h.contains(part), "{part} in {h}");
        }
        // Raw HTML in a heading is its text, and part of its id.
        let raw = to_html_with("## A <b>bold</b> move", ids, None);
        assert!(
            raw.contains("<h2 id=\"md-a-bboldb-move\">A &lt;b&gt;bold&lt;/b&gt; move</h2>"),
            "{raw}"
        );
        // Each document counts on its own.
        assert_eq!(
            to_html_with("## Steps", ids, None),
            to_html_with("## Steps", ids, None)
        );
    }

    #[test]
    fn a_heading_never_takes_an_id_of_the_page_around_it() {
        let ids = MarkdownOptions::new().heading_ids(true);
        // The shell's main, a field's and a widget's id: a heading of the same words gets its own
        // namespace (0.7.0; before, "Title" was `title`, a field's id).
        let h = to_html_with("# Main\n\n## main\n\n## Title\n\n## Main-1", ids, None);
        for part in [
            "<h1 id=\"md-main\">Main</h1>",
            "<h2 id=\"md-main-1\">main</h2>",
            "<h2 id=\"md-title\">Title</h2>",
            "<h2 id=\"md-main-1-1\">Main-1</h2>",
        ] {
            assert!(h.contains(part), "{part} in {h}");
        }
        for id in RESERVED_IDS.iter().chain(&["title"]) {
            assert!(!h.contains(&format!("id=\"{id}\"")), "{id} in {h}");
        }
        // Only with heading ids on: no id at all without them.
        assert_eq!(to_html("# Main"), "<h1>Main</h1>\n");
    }

    #[test]
    fn a_link_to_a_heading_of_the_document_finds_its_namespaced_id() {
        let ids = MarkdownOptions::new().heading_ids(true);
        let h = to_html_with(
            "[Steps](#steps) [second](#steps-1) [Über](#%C3%BCber-uns) [raw](#über-uns) \
             [none](#nowhere) [other page](/log/b2#steps) [main](#main)\n\n\
             ## Steps\n\n## Steps\n\n## Über uns",
            ids,
            None,
        );
        for part in [
            "<a href=\"#md-steps\">Steps</a>",
            "<a href=\"#md-steps-1\">second</a>",
            "<a href=\"#md-%C3%BCber-uns\">Über</a>",
            // Not a heading of the document, or another page: as written.
            "<a href=\"#nowhere\">none</a>",
            "<a href=\"/log/b2#steps\">other page</a>",
            // The shell's main is no heading here: the skip link's target stays.
            "<a href=\"#main\">main</a>",
            "<h2 id=\"md-steps\">Steps</h2>",
            "<h2 id=\"md-steps-1\">Steps</h2>",
            "<h2 id=\"md-über-uns\">Über uns</h2>",
        ] {
            assert!(h.contains(part), "{part} in {h}");
        }
        // pulldown-cmark escapes the raw "ü" in the address; it still finds the heading.
        assert!(h.contains("<a href=\"#md-%C3%BCber-uns\">raw</a>"), "{h}");
        // Without heading ids no link changes.
        assert_eq!(
            to_html("[Steps](#steps)\n\n## Steps"),
            "<p><a href=\"#steps\">Steps</a></p>\n<h2>Steps</h2>\n"
        );
        assert_eq!(percent_decoded("%C3%BCber%2"), "über%2");
        assert_eq!(percent_decoded("%+1%zz"), "%+1%zz");
        assert_eq!(percent_decoded("%FF"), "%FF");
    }

    #[test]
    fn links_to_another_site_open_in_a_new_tab_and_say_so() {
        let options = MarkdownOptions::new()
            .external_links(true)
            .lang(Lang::English);
        let h = to_html_with(
            "[Docs](https://example.org/a?b=1&c=2 \"The docs\") [Up](HTTP://example.org) \
             [Far](//example.org/x) [Home](/home) [Part](#steps) [Mail](mailto:a@example.org) \
             [Bad](javascript:x())",
            options,
            None,
        );
        assert!(
            h.contains(
                "<a href=\"https://example.org/a?b=1&amp;c=2\" title=\"The docs\" \
                 target=\"_blank\" rel=\"noopener noreferrer\">Docs<span class=\"sr-only\"> \
                 (opens in a new tab)</span></a>"
            ),
            "{h}"
        );
        assert!(
            h.contains("<a href=\"HTTP://example.org\" target=\"_blank\""),
            "{h}"
        );
        assert!(
            h.contains("<a href=\"//example.org/x\" target=\"_blank\""),
            "{h}"
        );
        for own in [
            "<a href=\"/home\">Home</a>",
            "<a href=\"#steps\">Part</a>",
            "<a href=\"mailto:a@example.org\">Mail</a>",
        ] {
            assert!(h.contains(own), "{own} in {h}");
        }
        assert!(!h.contains("javascript"), "{h}");
        assert_eq!(h.matches("target=\"_blank\"").count(), 3, "{h}");
        assert_eq!(h.matches("sr-only").count(), 3, "{h}");
        // German by default; the hint is in the page's language.
        let de = to_html_with(
            "[Doku](https://example.org)",
            MarkdownOptions::new().external_links(true),
            None,
        );
        assert!(de.contains("(öffnet in einem neuen Tab)"), "{de}");
        // A picture inside an outside link keeps its alt text plain.
        let pic = to_html_with("[![dot](/dot.png)](https://example.org)", options, None);
        assert!(
            pic.contains("<img src=\"/dot.png\" alt=\"dot\" />"),
            "{pic}"
        );
        assert!(pic.contains("target=\"_blank\""), "{pic}");
    }

    #[test]
    fn task_lists_are_disabled_checkboxes() {
        let src = "- [x] Flour\n- [ ] Sugar\n- plain";
        let off = to_html(src);
        assert!(!off.contains("<input"), "{off}");
        assert!(off.contains("<li>[x] Flour</li>"), "{off}");
        let on = to_html_with(
            src,
            MarkdownOptions::new().task_lists(true).lang(Lang::English),
            None,
        );
        // The checkbox is drawn only; a screen reader hears the state as a word.
        assert!(
            on.contains(
                "<li><input class=\"md-task\" type=\"checkbox\" disabled checked \
                 aria-hidden=\"true\"><span class=\"sr-only\">Done: </span>Flour</li>"
            ),
            "{on}"
        );
        assert!(
            on.contains(
                "<li><input class=\"md-task\" type=\"checkbox\" disabled aria-hidden=\"true\">\
                 <span class=\"sr-only\">Open: </span>Sugar</li>"
            ),
            "{on}"
        );
        assert!(on.contains("<li>plain</li>"), "{on}");
        // German by default.
        let de = to_html_with(src, MarkdownOptions::new().task_lists(true), None);
        assert!(
            de.contains("<span class=\"sr-only\">Erledigt: </span>Flour")
                && de.contains("<span class=\"sr-only\">Offen: </span>Sugar"),
            "{de}"
        );
    }

    #[test]
    fn the_text_hook_sees_whole_runs_of_text_outside_code() {
        let seen = std::cell::RefCell::new(Vec::<String>::new());
        let hook = |text: &str| -> Option<String> {
            seen.borrow_mut().push(text.to_string());
            text.contains("m_m")
                .then(|| escape_text(text).replace("m_m", "m<sub>m</sub>"))
        };
        let h = to_html_with(
            "Set m_m & <b>x</b>, not `m_m`.\n\n```\nm_m\n```\n\n![m_m](/m.png) [m_m](/m)\n\n## m_m",
            MarkdownOptions::new().heading_ids(true),
            Some(&hook),
        );
        assert!(h.contains("<p>Set m<sub>m</sub> &amp; "), "{h}");
        // Raw HTML stays text, and the hook is not asked about it.
        assert!(h.contains("&lt;b&gt;x&lt;/b&gt;"), "{h}");
        assert!(h.contains("<code>m_m</code>"), "{h}");
        assert!(h.contains("<pre><code>m_m\n</code></pre>"), "{h}");
        assert!(h.contains("alt=\"m_m\""), "{h}");
        assert!(h.contains("<a href=\"/m\">m<sub>m</sub></a>"), "{h}");
        // The heading's id comes from the text as written.
        assert!(h.contains("<h2 id=\"md-m_m\">m<sub>m</sub></h2>"), "{h}");
        let seen = seen.into_inner();
        // A run that pulldown-cmark splits at `_` comes joined.
        assert!(seen.contains(&"Set m_m & ".to_string()), "{seen:?}");
        assert!(!seen.iter().any(|t| t.contains("<b>")), "{seen:?}");
        assert!(!seen.iter().any(|t| t.contains("m_m\n")), "{seen:?}");
    }

    #[test]
    fn the_address_hook_checks_and_rewrites_every_link_and_picture() {
        let seen = std::cell::RefCell::new(Vec::<(String, bool)>::new());
        let route = |url: &str, image: bool| -> Option<String> {
            seen.borrow_mut().push((url.to_string(), image));
            if url.starts_with("https:") || url.starts_with("secret") {
                return None;
            }
            if url == "evil" {
                return Some("javascript:alert(1)".to_string());
            }
            let page = if image { "/md/image" } else { "/md" };
            Some(format!("{page}?path={url}"))
        };
        let h = to_html_with_address(
            "[a](notes/b.md \"T\") ![c](c.png) [out](https://example.org) [no](secret.md) \
             ![gone](secret.png) [js](evil) [bad](javascript:x()) [![p](p.png)](q.md)",
            MarkdownOptions::new(),
            None,
            Some(&route),
        );
        for part in [
            "<a href=\"/md?path=notes/b.md\" title=\"T\">a</a>",
            "<img src=\"/md/image?path=c.png\" alt=\"c\" />",
            // None keeps the text only: a link its words, a picture its alt text.
            " out ",
            " no ",
            " gone ",
            // The kit's rule applies again to what the hook returns.
            " js ",
            "<a href=\"/md?path=q.md\"><img src=\"/md/image?path=p.png\" alt=\"p\" /></a>",
        ] {
            assert!(h.contains(part), "{part} in {h}");
        }
        assert!(
            !h.contains("javascript") && !h.contains("example.org"),
            "{h}"
        );
        assert!(!h.contains("secret"), "{h}");
        // The kit refuses first: the hook is not asked about `javascript:`.
        let seen = seen.into_inner();
        assert!(seen.contains(&("c.png".to_string(), true)), "{seen:?}");
        assert!(
            seen.contains(&("notes/b.md".to_string(), false)),
            "{seen:?}"
        );
        assert!(
            !seen.iter().any(|(url, _)| url.starts_with("javascript")),
            "{seen:?}"
        );
        // No hook: to_html_with.
        let plain = to_html_with("[a](x.md)", MarkdownOptions::new(), None);
        assert_eq!(
            plain,
            to_html_with_address("[a](x.md)", MarkdownOptions::new(), None, None)
        );
        // The hook's address is the one that counts for the other options.
        let outside = |url: &str, _: bool| Some(format!("https://example.org/{url}"));
        let ext = to_html_with_address(
            "[a](x.md)",
            MarkdownOptions::new()
                .external_links(true)
                .lang(Lang::English),
            None,
            Some(&outside),
        );
        assert!(
            ext.contains("href=\"https://example.org/x.md\" target=\"_blank\""),
            "{ext}"
        );
        let anchors = to_html_with_address(
            "[s](#steps)\n\n## Steps",
            MarkdownOptions::new().heading_ids(true),
            None,
            Some(&|url: &str, _: bool| Some(url.to_string())),
        );
        assert!(anchors.contains("<a href=\"#md-steps\">s</a>"), "{anchors}");
    }

    #[test]
    fn footnotes_are_references_and_notes_in_their_own_namespace() {
        let src =
            "One[^b] two[^a] again[^b].\n\n[^a]: Note A.\n[^b]: Note **B**.\n\nNo[^main] one.";
        let off = to_html(src);
        assert!(!off.contains("footnote"), "{off}");
        assert!(off.contains("[^b]"), "{off}");
        let on = to_html_with(src, MarkdownOptions::new().footnotes(true), None);
        for part in [
            "<sup class=\"footnote-reference\"><a href=\"#md-fn-1\">1</a></sup>",
            "<sup class=\"footnote-reference\"><a href=\"#md-fn-2\">2</a></sup>",
            "<div class=\"footnote-definition\" id=\"md-fn-1\"><sup class=\"footnote-definition-label\">1</sup>",
            "<div class=\"footnote-definition\" id=\"md-fn-2\"><sup class=\"footnote-definition-label\">2</sup>",
            "Note <strong>B</strong>.",
        ] {
            assert!(on.contains(part), "{part} in {on}");
        }
        // A label is never an id of the page, and nothing is styled inline.
        assert!(
            !on.contains("id=\"main\"") && !on.contains("href=\"#main\""),
            "{on}"
        );
        assert!(!on.contains("style="), "{on}");
        // A label with odd characters still makes a safe id.
        let odd = to_html_with(
            "x[^a b\"<]\n\n[^a b\"<]: n",
            MarkdownOptions::new().footnotes(true),
            None,
        );
        assert!(!odd.contains('<') || !odd.contains("a b"), "{odd}");
        assert!(odd.contains("id=\"md-fn-1\""), "{odd}");
    }

    #[test]
    fn html_comments_are_dropped_when_asked() {
        let src = "Before <!-- inline --> after.\n\n<!-- one line -->\n\n<!--\nmany\nlines\n-->\n\n\
                   <b>kept</b>\n\n## Head <!-- x --> ing\n\nEnd";
        let off = to_html(src);
        assert!(off.contains("&lt;!-- inline --&gt;"), "{off}");
        assert!(off.contains("&lt;!-- one line --&gt;"), "{off}");
        let on = to_html_with(
            src,
            MarkdownOptions::new()
                .drop_html_comments(true)
                .heading_ids(true),
            None,
        );
        assert!(!on.contains("&lt;!--") && !on.contains("--&gt;"), "{on}");
        assert!(
            !on.contains("one line") && !on.contains("many") && !on.contains("lines"),
            "{on}"
        );
        assert!(on.contains("<p>Before  after.</p>"), "{on}");
        // A block of only comments leaves no empty paragraph; other raw HTML stays text.
        assert!(!on.contains("<p></p>"), "{on}");
        assert!(on.contains("<p>&lt;b&gt;kept&lt;/b&gt;</p>"), "{on}");
        // A heading's id comes from what is shown.
        assert!(
            on.contains("<h2 id=\"md-head--ing\">Head  ing</h2>"),
            "{on}"
        );
        assert!(on.ends_with("<p>End</p>\n"), "{on}");
        // A comment inside code is code.
        let code = to_html_with(
            "`<!-- x -->`\n\n```\n<!-- y -->\n```",
            MarkdownOptions::new().drop_html_comments(true),
            None,
        );
        assert!(code.contains("<code>&lt;!-- x --&gt;</code>"), "{code}");
        assert!(code.contains("&lt;!-- y --&gt;"), "{code}");
        // Text after a comment on the same line stays.
        let tail = to_html_with(
            "<!-- a --> tail",
            MarkdownOptions::new().drop_html_comments(true),
            None,
        );
        assert_eq!(tail, "<p> tail</p>\n");
    }

    #[test]
    fn every_option_at_once() {
        let h = to_html_with(
            "# A\n\n- [x] [B](https://example.org)\n\n# A",
            MarkdownOptions::all().lang(Lang::English),
            None,
        );
        assert!(h.contains("<h1 id=\"md-a\">A</h1>"), "{h}");
        assert!(h.contains("<h1 id=\"md-a-1\">A</h1>"), "{h}");
        assert!(h.contains("class=\"md-task\""), "{h}");
        assert!(h.contains("rel=\"noopener noreferrer\""), "{h}");
        assert_eq!(MarkdownOptions::default(), MarkdownOptions::new());
        let all = to_html_with(
            "<!-- c -->\n\n# A[^n]\n\n[^n]: Note.",
            MarkdownOptions::all(),
            None,
        );
        assert!(all.contains("md-fn-1") && !all.contains("&lt;!--"), "{all}");
    }

    #[test]
    fn row_headers_are_the_first_cell_of_each_body_row() {
        let src = "| Case | T | F |\n|:--:|---|--:|\n| A *one* | x | y |\n| | z |";
        let on = to_html_with(src, MarkdownOptions::new().row_headers(true), None);
        assert!(
            on.contains("<thead><tr><th class=\"md-center\">Case</th>"),
            "{on}"
        );
        assert!(
            on.contains(
                "<tr><th scope=\"row\" class=\"md-center\">A <em>one</em></th><td>x</td><td class=\"md-right\">y</td></tr>"
            ),
            "{on}"
        );
        // An empty first cell is still its row's header, so the column keeps its width.
        assert!(
            on.contains("<th scope=\"row\" class=\"md-center\"></th><td>z</td>"),
            "{on}"
        );
        assert!(!on.contains("md-row-head"), "{on}");
        assert_eq!(on.matches("scope=\"row\"").count(), 2, "{on}");
        // Off, and with `all()`, the cells are as they were.
        assert_eq!(
            to_html_with(src, MarkdownOptions::new(), None),
            to_html(src)
        );
        assert!(!to_html_with(src, MarkdownOptions::all(), None).contains("scope="));
    }

    #[test]
    fn a_text_cannot_forge_a_row_header() {
        let src = "<md-row-head> `</md-row-head>`\n\n| a |\n|---|\n| <md-row-head> |";
        let html = to_html_with(src, MarkdownOptions::new().row_headers(true), None);
        assert!(html.contains("&lt;md-row-head&gt;"), "{html}");
        assert_eq!(html.matches("<th scope=\"row\">").count(), 1, "{html}");
        assert!(html.contains("<p>&lt;md-row-head&gt;"), "{html}");
    }

    #[test]
    fn two_blocks_with_prefixes_have_ids_of_their_own() {
        let src = "## Mix\n\nText[^a], see [above](#mix).\n\n[^a]: Note.";
        let options = MarkdownOptions::new().heading_ids(true).footnotes(true);
        let one = to_html_with_ids(src, options, "7", None, None);
        let two = to_html_with_ids(src, options, "a \"b\"<", None, None);
        for part in [
            "<h2 id=\"md-7-mix\">",
            "<a href=\"#md-7-mix\">above</a>",
            "<a href=\"#md-7-fn-1\">1</a>",
            "id=\"md-7-fn-1\"",
        ] {
            assert!(one.contains(part), "{part} in {one}");
        }
        assert!(
            two.contains("id=\"md-a-b-mix\"") && two.contains("href=\"#md-a-b-fn-1\""),
            "{two}"
        );
        // No prefix, or one with nothing to keep: the ids of 0.7.0.
        let plain = to_html_with(src, options, None);
        assert_eq!(to_html_with_ids(src, options, "", None, None), plain);
        assert_eq!(to_html_with_ids(src, options, " \"< ", None, None), plain);
        assert!(plain.contains("id=\"md-fn-1\""), "{plain}");
    }
}
