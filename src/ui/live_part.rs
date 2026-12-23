//! Parts of a server-rendered page that refresh in place (0.13.0): [`LivePage`] once on the page,
//! a [`LivePart`] around each piece that changes, and `/aba/aba-live.js`
//! ([`LIVE_PATH`](crate::theme::LIVE_PATH)). Maud only: a Leptos app has signals. Fixtures
//! `maud/live-page` and `maud/live-part`, docs/markup-contract.md section 5n.
//!
//! The script asks for the page's own address again and again and puts what changed into the
//! parts. Without it the page is complete and stands still. A page that a job writes into a file
//! works too, served by any web server: the job writes [`LIVE_JS`](crate::theme::LIVE_JS) beside it
//! as `/aba/aba-live.js`, and `made_at` says when it wrote the page.
//!
//! ```
//! use aba_kit::{Lang, theme::LIVE_PATH, ui::{LivePage, LivePart}};
//! use maud::html;
//!
//! let made_at = 1_766_000_000; // now, as Unix seconds
//! let page = html! {
//!     (LivePage::new(Lang::English, made_at))
//!     (LivePart::new("checks", html! { p { "3 of 12 checks fail" } }).say("3 of 12 checks fail"))
//!     (LivePart::new("host", html! { p { "Load 0.4" } }))
//!     script src=(LIVE_PATH) defer {}
//! };
//! assert!(page.into_string().contains(r#"data-live="checks""#));
//! ```

use aba_core::{Icon, Lang, texts};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::{class_list, rendered};

/// The shortest wait between two rounds, in seconds (the script holds it too).
const LEAST_EVERY: u32 = 5;
/// The youngest age at which a page may be called old, in seconds: the line says whole minutes,
/// and "for 1 minutes" is no text (the script holds it too).
const LEAST_STALE: u32 = 120;

/// One piece of the page that `/aba/aba-live.js` puts in again when the server's version of it
/// changed: `div.live-part[data-live=KEY][data-say?]` around `content`.
///
/// The key is a short word, unique on the page (two parts with one key: the script does not start
/// and says so in the console). A part is a block, so it stands neither inside a `p` nor inside
/// another part. Give the folds and tables inside it ids of your own, the same at every rendering
/// ([`Disclosure::id`](super::Disclosure::id), [`Table::id`](super::Table::id)): a fold with an id
/// keeps what the person opened or closed, one without takes the server's. The ids the kit counts
/// by itself (a gauge's, a readout's, a table's without `.id`) differ at every rendering; the
/// script does not take that for a change. So an id of your own must not look like one (`t-12`,
/// `s-3`, `m-4`, `p-80`, `f-2`, `chart-3`, `row-value-1`): a change of it alone would not be seen.
/// And `uid` with a prefix of your own does not belong in a part: it would look changed in every
/// round.
///
/// The script holds a part back, and tries again in the next round, while it holds the focus, a
/// selected text, an open dialog or popover, a pressed pointer, or a field the person has changed.
/// A changed field holds nothing back any more once the server's page shows it as the person left
/// it (found by its id or name), or when the person puts it back. A field that the server never
/// shows so (a filter of the browser's own) holds its part and a reload as long as it differs: keep
/// it outside a part, or let the page's script set its `defaultValue` after it has saved it.
/// The kit's own scripted pieces ([`ScrollMore`](super::ScrollMore), [`Pager`](super::Pager),
/// charts with a script) stay outside a part; a script of the page's own binds again on the
/// `aba:live` event (it bubbles from the part; its `detail` is the key). Scripts inside new
/// content are taken out, not run.
#[derive(Debug, Clone)]
pub struct LivePart {
    key: String,
    content: Markup,
    say: Option<String>,
    class: Option<String>,
}

impl LivePart {
    /// The part `key` holding `content`.
    pub fn new(key: impl Into<String>, content: impl Render) -> LivePart {
        LivePart {
            key: key.into(),
            content: rendered(content),
            say: None,
            class: None,
        }
    }

    /// A short sentence on what the part shows now. A screen reader hears it when it differs from
    /// the one before ("3 of 12 checks fail"); a part without it is silent. A part is no live
    /// region itself and never moves the focus.
    pub fn say(mut self, text: impl Into<String>) -> LivePart {
        self.say = Some(text.into());
        self
    }

    /// Extra classes on the part, for layout only (margins, grid place).
    pub fn class(mut self, class: impl Into<String>) -> LivePart {
        self.class = Some(class.into());
        self
    }
}

impl Render for LivePart {
    fn render(&self) -> Markup {
        let say = self.say.as_deref().filter(|text| !text.trim().is_empty());
        html! {
            div class=(class_list("live-part", &[self.class.as_deref()]))
                data-live=(self.key) data-say=[say] {
                (self.content)
            }
        }
    }
}

/// What a page with [`LivePart`]s holds once, where the line about its age is to stand:
/// `div.live-page[data-made][data-every][data-stale][data-stale-text]` with
/// `p.live-page-line` (the room of one line from the start, empty while the page is fresh) and the
/// screen reader's `span.sr-only[role=status]`.
///
/// `made_at` is when the server (or the job) made this page, as Unix seconds. The script reads it
/// from every answer: a job that stopped keeps sending an old stamp, and after `stale_after`
/// seconds the page says "Not updated for 5 minutes", counting on.
#[derive(Debug, Clone)]
pub struct LivePage {
    lang: Lang,
    made_at: i64,
    every: u32,
    stale_after: u32,
    class: Option<String>,
}

impl LivePage {
    /// A page made at `made_at` (Unix seconds), asked again every 30 s and old after 180 s.
    pub fn new(lang: Lang, made_at: i64) -> LivePage {
        LivePage {
            lang,
            made_at,
            every: 30,
            stale_after: 180,
            class: None,
        }
    }

    /// The seconds between the end of one round and the start of the next; at least 5.
    pub fn every(mut self, seconds: u32) -> LivePage {
        self.every = seconds.max(LEAST_EVERY);
        self
    }

    /// The age in seconds from which the page says it is old; at least 120, as the line counts in
    /// whole minutes.
    pub fn stale_after(mut self, seconds: u32) -> LivePage {
        self.stale_after = seconds.max(LEAST_STALE);
        self
    }

    /// Extra classes, for layout only (margins, grid place).
    pub fn class(mut self, class: impl Into<String>) -> LivePage {
        self.class = Some(class.into());
        self
    }
}

impl Render for LivePage {
    fn render(&self) -> Markup {
        html! {
            div class=(class_list("live-page", &[self.class.as_deref()]))
                data-made=(self.made_at) data-every=(self.every) data-stale=(self.stale_after)
                data-stale-text=(texts(self.lang).maud.page_stale) {
                p class="live-page-line" {
                    (icon(Icon::Warning))
                    span class="live-page-text" {}
                }
                span class="sr-only" role="status" {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_without_words_has_no_attribute_for_them() {
        for part in [
            LivePart::new("host", "up"),
            LivePart::new("host", "up").say(""),
            LivePart::new("host", "up").say("  "),
        ] {
            let html = part.render().into_string();
            assert_eq!(html, r#"<div class="live-part" data-live="host">up</div>"#);
        }
    }

    #[test]
    fn a_key_and_its_words_are_escaped() {
        let html = LivePart::new(r#"a"b"#, "x")
            .say("<b>")
            .class("wide")
            .render()
            .into_string();
        assert!(
            html.starts_with(
                r#"<div class="live-part wide" data-live="a&quot;b" data-say="&lt;b&gt;">"#
            ),
            "{html}"
        );
    }

    #[test]
    fn the_script_knows_every_prefix_of_a_counted_id() {
        let script = crate::theme::LIVE_JS;
        let line = script
            .lines()
            .find(|line| line.trim_start().starts_with("var KIT_ID"))
            .expect("the script's pattern of counted ids");
        let known: Vec<&str> = line
            .split_once("((?:")
            .and_then(|(_, rest)| rest.split_once(")-)"))
            .expect("the prefixes")
            .0
            .split('|')
            .collect();
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut found = 0;
        for entry in std::fs::read_dir(folder).expect("src/ui") {
            let source = std::fs::read_to_string(entry.expect("a file").path()).expect("its text");
            for call in source.split("uid(\"").skip(1) {
                let prefix = call.split('"').next().unwrap_or_default();
                if prefix.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
                    assert!(
                        known.contains(&prefix),
                        "aba-live.js does not know {prefix}-N"
                    );
                    found += 1;
                }
            }
        }
        assert!(found > 10, "{found}");
    }

    #[test]
    fn a_page_holds_its_times_within_their_least() {
        let html = LivePage::new(Lang::English, 100).render().into_string();
        assert!(
            html.contains(r#"data-made="100" data-every="30" data-stale="180""#),
            "{html}"
        );
        let html = LivePage::new(Lang::German, 100)
            .every(1)
            .stale_after(30)
            .render()
            .into_string();
        assert!(
            html.contains(r#"data-every="5" data-stale="120""#),
            "{html}"
        );
        assert!(
            html.contains(r#"data-stale-text="Seit {n} Minuten nicht aktualisiert""#),
            "{html}"
        );
    }
}
