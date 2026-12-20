//! Browsing a long list on a server-rendered page (markup contract, section 5f; 0.9.0): the twins
//! of aba-ui's `ScrollMore` and of the pager of its `Sheet`. A maud Sheet does not exist and is not
//! built (it needs a script and a dialog); the pager belongs on a detail page instead.
//!
//! Both are progressive. Without a script they are links, and a link is all a page needs: the
//! next page and the item before and after. With the kit's small scripts (external files, served
//! next to `aba-chart.js` by [`theme::router`](crate::theme::router)) they do more:
//!
//! - [`ScrollMore`] is a link to the next page of a list (`a.btn.ghost.scroll-more-btn`).
//!   `/aba/aba-more.js` ([`MORE_PATH`](crate::theme::MORE_PATH)) fetches that page when the element
//!   comes near the window or when the link is pressed, appends its list items to the list the
//!   element names ([`ScrollMore::list`]) and takes the next link from the new page; when there is
//!   none the element goes. A request that fails, or a page without the list, is followed as the
//!   normal link it is. A request in flight is stopped when the page goes away.
//! - [`Pager`] is two links and the position (`div.sheet-pager`, the markup of the Sheet's pager).
//!   `/aba/aba-pager.js` ([`PAGER_PATH`](crate::theme::PAGER_PATH)) follows the left and right arrow
//!   keys and a quick swipe sideways to the previous and the next item.

use aba_core::{Icon, Lang, fill, texts};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

// ---- ScrollMore ---------------------------------------------------------------------------

/// The end of a list that goes on on another page: a quiet button that is a link to the next page,
/// and with `/aba/aba-more.js` loads it into the list by itself.
///
/// The server renders page `n` of the list with its items in a container that has an id, and
/// this element after it; the next link is page `n + 1`. The last page renders no `ScrollMore`
/// (or the app leaves it out).
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::ScrollMore;
/// use maud::Render;
///
/// let more = ScrollMore::new(Lang::English, "/recipes?page=3")
///     .list("recipes")
///     .render()
///     .into_string();
/// assert!(more.starts_with(r#"<div class="scroll-more" data-list="recipes" data-loading="Loading"#));
/// assert!(more.contains(r#"<a class="btn ghost scroll-more-btn" href="/recipes?page=3"><span>Load more</span></a>"#));
/// ```
#[derive(Debug, Clone)]
pub struct ScrollMore {
    lang: Lang,
    href: String,
    list: Option<String>,
    label: Option<String>,
    busy: bool,
    margin_px: Option<u32>,
    class: Option<String>,
}

impl ScrollMore {
    /// An end-of-list element whose built-in texts ("Load more", "Loading …") are in `lang`;
    /// `next_href` is the address of the next page.
    pub fn new(lang: Lang, next_href: impl Into<String>) -> ScrollMore {
        ScrollMore {
            lang,
            href: next_href.into(),
            list: None,
            label: None,
            busy: false,
            margin_px: None,
            class: None,
        }
    }

    /// The `id` of the element that holds the list's items (`data-list`): the script appends the
    /// next page's children of the element with this id to this one. Without it the script has
    /// nowhere to put them, so the element stays the plain link it is.
    pub fn list(mut self, id: impl Into<String>) -> ScrollMore {
        self.list = Some(id.into());
        self
    }

    /// The link's text, in place of the built-in "Load more".
    pub fn label(mut self, label: impl Into<String>) -> ScrollMore {
        self.label = Some(label.into());
        self
    }

    /// Renders the busy state: a spinner and "Loading …", `aria-busy` and `aria-disabled`, as the
    /// script shows it while a page loads. A page rarely sends it.
    pub fn busy(mut self, busy: bool) -> ScrollMore {
        self.busy = busy;
        self
    }

    /// How far before the end of the window the next page is asked for, in px (800 without).
    pub fn margin_px(mut self, margin: u32) -> ScrollMore {
        self.margin_px = Some(margin);
        self
    }

    /// Extra classes of the app, for layout only, never to restyle.
    pub fn class(mut self, class: impl Into<String>) -> ScrollMore {
        self.class = Some(class.into());
        self
    }
}

impl Render for ScrollMore {
    fn render(&self) -> Markup {
        let t = texts(self.lang);
        let class = class_list("scroll-more", &[self.class.as_deref()]);
        let margin = self.margin_px.map(|m| m.to_string());
        let label = self.label.as_deref().unwrap_or(t.widgets.load_more);
        html! {
            div class=(class) data-list=[self.list.as_deref()] data-loading=(t.widgets.loading_more)
                data-margin=[margin.as_deref()] {
                a class="btn ghost scroll-more-btn" href=(self.href)
                    aria-busy=[self.busy.then_some("true")] aria-disabled=[self.busy.then_some("true")] {
                    @if self.busy {
                        span class="spinner small" aria-hidden="true" {}
                        span { (t.widgets.loading_more) }
                    } @else {
                        span { (label) }
                    }
                }
            }
        }
    }
}

// ---- Pager --------------------------------------------------------------------------------

/// The previous and next links of a detail page with the item's position between them: the
/// markup of the Sheet's pager (`div.sheet-pager`), as links. At an end the arrow is no link
/// (`aria-disabled`, no `href`, so it takes no focus). With `/aba/aba-pager.js` the left and right
/// arrow keys and a quick swipe sideways follow the links.
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::Pager;
/// use maud::Render;
///
/// let pager = Pager::new(Lang::English, None, Some("/leeks/4"))
///     .position(3, 40)
///     .render()
///     .into_string();
/// assert!(pager.contains(r#"<span class="sheet-position">3 of 40</span>"#));
/// assert!(pager.contains(r#"rel="next" href="/leeks/4""#));
/// assert!(pager.contains(r#"aria-disabled="true""#));
/// ```
#[derive(Debug, Clone)]
pub struct Pager {
    lang: Lang,
    previous: Option<String>,
    next: Option<String>,
    position: Option<(u32, u32)>,
    previous_label: Option<String>,
    next_label: Option<String>,
    label: Option<String>,
}

impl Pager {
    /// A pager whose built-in texts ("Previous", "Next", "3 of 40") are in `lang`; `previous` and
    /// `next` are the addresses of the neighbouring items, `None` at an end.
    pub fn new(lang: Lang, previous: Option<&str>, next: Option<&str>) -> Pager {
        Pager {
            lang,
            previous: previous.map(str::to_owned),
            next: next.map(str::to_owned),
            position: None,
            previous_label: None,
            next_label: None,
            label: None,
        }
    }

    /// Where the item stands: `index` of `count`, both from 1 ("3 of 40").
    pub fn position(mut self, index: u32, count: u32) -> Pager {
        self.position = Some((index, count));
        self
    }

    /// The arrows' names (and tooltips) in place of "Previous" and "Next": "Previous recipe".
    pub fn labels(mut self, previous: impl Into<String>, next: impl Into<String>) -> Pager {
        self.previous_label = Some(previous.into());
        self.next_label = Some(next.into());
        self
    }

    /// Names the pager as a group for a screen reader ("Recipes"); without it the pager is a
    /// plain `div`.
    pub fn label(mut self, label: impl Into<String>) -> Pager {
        self.label = Some(label.into());
        self
    }

    fn arrow(&self, rel: &'static str, href: Option<&str>, name: &str, which: Icon) -> Markup {
        html! {
            @if let Some(href) = href {
                a class="icon-btn" rel=(rel) href=(href) aria-label=(name) title=(name) { (icon(which)) }
            } @else {
                a class="icon-btn" role="link" aria-label=(name) title=(name) aria-disabled="true" { (icon(which)) }
            }
        }
    }
}

impl Render for Pager {
    fn render(&self) -> Markup {
        let t = texts(self.lang);
        let previous = self.previous_label.as_deref().unwrap_or(t.widgets.previous);
        let next = self.next_label.as_deref().unwrap_or(t.widgets.next);
        let position = self.position.map(|(i, n)| {
            fill(
                t.widgets.position,
                &[("i", i.to_string().as_str()), ("n", n.to_string().as_str())],
            )
        });
        html! {
            div class="sheet-pager" role=[self.label.as_ref().map(|_| "group")] aria-label=[self.label.as_deref()] {
                (self.arrow("prev", self.previous.as_deref(), previous, Icon::ChevronLeft))
                span class="sheet-position" { (position.unwrap_or_default()) }
                (self.arrow("next", self.next.as_deref(), next, Icon::ChevronRight))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_more_names_its_list_and_writes_its_settings_only_when_set() {
        let plain = ScrollMore::new(Lang::German, "/x?page=2")
            .render()
            .into_string();
        assert!(
            !plain.contains("data-list") && !plain.contains("data-margin"),
            "{plain}"
        );
        assert!(
            plain.contains("data-loading=\"L\u{e4}dt \u{2026}\"") && plain.contains("Mehr laden"),
            "{plain}"
        );
        let full = ScrollMore::new(Lang::English, "/x?page=2")
            .list("rows")
            .margin_px(400)
            .class("wide")
            .render()
            .into_string();
        assert!(
            full.starts_with(r#"<div class="scroll-more wide" data-list="rows""#)
                && full.contains(r#"data-margin="400""#),
            "{full}"
        );
    }

    #[test]
    fn scroll_more_busy_is_the_leptos_busy_state() {
        let busy = ScrollMore::new(Lang::English, "/x?page=2")
            .busy(true)
            .render()
            .into_string();
        assert!(
            busy.contains(r#"aria-busy="true" aria-disabled="true"><span class="spinner small" aria-hidden="true"></span><span>Loading"#),
            "{busy}"
        );
        assert!(!busy.contains("Load more"), "{busy}");
    }

    #[test]
    fn a_text_in_the_link_is_escaped() {
        let more = ScrollMore::new(Lang::English, "/x?a=1&b=2")
            .label("<b>")
            .render()
            .into_string();
        assert!(
            more.contains("&lt;b&gt;") && more.contains("a=1&amp;b=2"),
            "{more}"
        );
    }

    #[test]
    fn a_pager_end_is_no_link() {
        let first = Pager::new(Lang::English, None, Some("/i/2"))
            .position(1, 5)
            .render()
            .into_string();
        assert!(!first.contains(r#"rel="prev""#), "{first}");
        assert_eq!(first.matches("href=").count(), 1, "{first}");
        assert!(first.contains(r#"role="link""#) && first.contains(r#"aria-disabled="true""#));
        let last = Pager::new(Lang::German, Some("/i/4"), None)
            .position(5, 5)
            .render()
            .into_string();
        assert!(
            last.contains("5 von 5") && last.contains("Vorheriger"),
            "{last}"
        );
        assert!(!last.contains(r#"rel="next""#), "{last}");
    }

    #[test]
    fn a_pager_without_a_position_has_an_empty_one_and_names_come_from_the_app() {
        let pager = Pager::new(Lang::English, Some("/a"), Some("/b"))
            .labels("Previous recipe", "Next recipe")
            .label("Recipes")
            .render()
            .into_string();
        assert!(
            pager.starts_with(r#"<div class="sheet-pager" role="group" aria-label="Recipes">"#),
            "{pager}"
        );
        assert!(
            pager.contains(r#"<span class="sheet-position"></span>"#),
            "{pager}"
        );
        assert!(
            pager.contains(r#"aria-label="Next recipe" title="Next recipe""#),
            "{pager}"
        );
    }
}
