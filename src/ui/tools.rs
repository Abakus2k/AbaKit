//! The tools around live values that a page without a script can have (0.10.0): a QR code, the last
//! lines of a log and a check list that posts its ticks.

use aba_core::checklist::{Press, left, press};
use aba_core::qr::{fixed_px, qr};
use aba_core::{Icon, Lang, fill, plural, texts};
use maud::{Markup, Render, html};

use super::icon;
use super::util::class_list;

/// A text or an address as a QR code, with the text itself beside it: the twin of aba-ui's
/// `QrCode` without the button that copies (a press selects the whole text).
///
/// ```
/// use aba_kit::{Lang, ui::QrCode};
/// use maud::Render;
///
/// let html = QrCode::new(Lang::English, "This page", "https://example.org/a").render().into_string();
/// assert!(html.contains(r#"aria-label="QR code: This page""#));
/// ```
#[derive(Debug, Clone)]
pub struct QrCode {
    lang: Lang,
    label: String,
    text: String,
    caption: Option<String>,
    least: f64,
    size: Option<f64>,
    show_text: bool,
    class: Option<String>,
}

impl QrCode {
    /// `label` says what the code leads to; `text` is what it holds (up to about 2,300 bytes,
    /// better under 200).
    pub fn new(lang: Lang, label: impl Into<String>, text: impl Into<String>) -> QrCode {
        QrCode {
            lang,
            label: label.into(),
            text: text.into(),
            caption: None,
            least: 192.0,
            size: None,
            show_text: true,
            class: None,
        }
    }

    /// A line under the code.
    pub fn caption(mut self, caption: impl Into<String>) -> QrCode {
        self.caption = Some(caption.into());
        self
    }

    /// The least size in px (192 without this); a long text takes more.
    pub fn least(mut self, px: f64) -> QrCode {
        self.least = px;
        self
    }

    /// The side of the drawn square with its empty edge, in px: it is exactly that, whatever the
    /// text, and the modules scale; it wins over [`QrCode::least`]. A narrower place makes it
    /// smaller, still square. An empty or too long text keeps the square. Zero, a negative number
    /// and one that is not a number are as no size. Do not make it too small for the text: under
    /// about 3 px a module many cameras fail, and a text of 40 bytes has 37 modules with its edge.
    pub fn size(mut self, px: f64) -> QrCode {
        self.size = Some(px);
        self
    }

    /// Leaves the text out, for one nobody should read (a Wi-Fi password).
    pub fn hide_text(mut self) -> QrCode {
        self.show_text = false;
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> QrCode {
        self.class = Some(class.into());
        self
    }
}

impl Render for QrCode {
    fn render(&self) -> Markup {
        let t = texts(self.lang).tools;
        let code = qr(&self.text);
        let size = fixed_px(self.size);
        let none = html! { p class="qr-none" { @if !self.text.is_empty() { (t.qr_too_long) } } };
        html! {
            figure class=(class_list("qr", &[self.class.as_deref()])) {
                @if let Some(code) = &code {
                    @let px = size.unwrap_or_else(|| code.px(self.least));
                    svg class="qr-code" viewBox=(code.view_box()) width=(px) height=(px) role="img"
                        aria-label=(fill(t.qr_code, &[("label", &self.label)])) shape-rendering="crispEdges" {
                        rect width="100%" height="100%" fill="#fff" {}
                        path d=(code.path) fill="#000" {}
                    }
                } @else if let Some(side) = size {
                    div class="qr-square" {
                        svg class="qr-blank" viewBox=(format!("0 0 {side} {side}")) width=(side)
                            height=(side) aria-hidden="true" {}
                        (none)
                    }
                } @else {
                    (none)
                }
                @if let Some(caption) = &self.caption {
                    figcaption class="qr-caption" { (caption) }
                }
                @if self.show_text {
                    div class="qr-text" { code { (self.text) } }
                }
            }
        }
    }
}

/// The last lines of a log as they were when the page was rendered: the lines of aba-ui's
/// `LogTail` without its filter and its pause.
///
/// ```
/// use aba_kit::{Lang, ui::LogTail};
/// use maud::Render;
///
/// let html = LogTail::new(Lang::English, "Pump", ["12:00 on", "12:05 off"]).render().into_string();
/// assert!(html.contains(r#"<div class="log-line">12:05 off</div>"#));
/// ```
#[derive(Debug, Clone)]
pub struct LogTail {
    lang: Lang,
    label: String,
    lines: Vec<String>,
    class: Option<String>,
}

impl LogTail {
    /// `label` says what the lines are of; the newest line is the last one.
    pub fn new(
        lang: Lang,
        label: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<String>>,
    ) -> LogTail {
        LogTail {
            lang,
            label: label.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            class: None,
        }
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> LogTail {
        self.class = Some(class.into());
        self
    }
}

impl Render for LogTail {
    fn render(&self) -> Markup {
        html! {
            div class=(class_list("log", &[self.class.as_deref()])) role="group" aria-label=(self.label) {
                div class="log-lines from-end" role="log" aria-live="off" aria-label=(self.label) tabindex="0" {
                    div {
                        @if self.lines.is_empty() {
                            p class="log-none" { (texts(self.lang).tools.log_empty) }
                        }
                        @for line in &self.lines {
                            div class="log-line" { (line) }
                        }
                    }
                }
            }
        }
    }
}

/// An item of a [`CheckList`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    label: String,
    ticked: Option<String>,
}

impl CheckItem {
    /// An open item.
    pub fn new(label: impl Into<String>) -> CheckItem {
        CheckItem {
            label: label.into(),
            ticked: None,
        }
    }

    /// Ticked, with the time as the page writes it ("14:05:12").
    pub fn ticked(mut self, time: impl Into<String>) -> CheckItem {
        self.ticked = Some(time.into());
        self
    }
}

/// Items ticked off by hand, each with its time: the twin of aba-ui's `CheckList` as a form. Each
/// row is a submit button that posts its number as `item`, and the reset button posts `reset=1`;
/// the server answers with the list as it is then.
///
/// ```
/// use aba_kit::{Lang, ui::{CheckItem, CheckList}};
/// use maud::Render;
///
/// let html = CheckList::new(Lang::English, "Before the start")
///     .item(CheckItem::new("Valve closed").ticked("14:05:12"))
///     .item(CheckItem::new("Area clear"))
///     .action("/checks")
///     .render()
///     .into_string();
/// assert!(html.contains("1 of 2 left"));
/// ```
#[derive(Debug, Clone)]
pub struct CheckList {
    lang: Lang,
    label: String,
    items: Vec<CheckItem>,
    in_order: bool,
    action: Option<String>,
    class: Option<String>,
}

impl CheckList {
    pub fn new(lang: Lang, label: impl Into<String>) -> CheckList {
        CheckList {
            lang,
            label: label.into(),
            items: Vec::new(),
            in_order: true,
            action: None,
            class: None,
        }
    }

    /// One more item.
    pub fn item(mut self, item: CheckItem) -> CheckList {
        self.items.push(item);
        self
    }

    /// The items can be ticked in any order; else only the next one can, and only the last tick
    /// taken back.
    pub fn any_order(mut self) -> CheckList {
        self.in_order = false;
        self
    }

    /// Where a press is posted to. Without it the list is only shown.
    pub fn action(mut self, href: impl Into<String>) -> CheckList {
        self.action = Some(href.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> CheckList {
        self.class = Some(class.into());
        self
    }
}

impl Render for CheckList {
    fn render(&self) -> Markup {
        let t = texts(self.lang).tools;
        let ticked: Vec<bool> = self.items.iter().map(|i| i.ticked.is_some()).collect();
        let (open, all) = (left(&ticked), self.items.len().to_string());
        let state = if open == 0 {
            t.all_ticked.to_string()
        } else {
            plural(open as i64, t.items_left_one, t.items_left_other)
        };
        let list = html! {
            p class="checks-left" { (fill(&state, &[("all", &all)])) }
            ol class="checks-list" {
                @for (index, item) in self.items.iter().enumerate() {
                    li {
                        button class="check-item" type=(if self.action.is_some() { "submit" } else { "button" })
                            role="checkbox" name="item" value=(index)
                            aria-checked=(if item.ticked.is_some() { "true" } else { "false" })
                            disabled[self.action.is_none() || press(&ticked, index, self.in_order) == Press::NotYet] {
                            span class="check-box" aria-hidden="true" {
                                @if item.ticked.is_some() { (icon(Icon::Check)) }
                            }
                            span class="check-name" { (item.label) }
                            span class="check-time" { @if let Some(time) = &item.ticked { (time) } }
                        }
                    }
                }
            }
        };
        html! {
            div class=(class_list("checks", &[self.class.as_deref()])) role="group" aria-label=(self.label) {
                @if let Some(action) = &self.action {
                    form method="post" action=(action) {
                        (list)
                        button class="btn" type="submit" name="reset" value="1" disabled[!ticked.contains(&true)] {
                            (t.reset_list)
                        }
                    }
                } @else {
                    (list)
                }
            }
        }
    }
}
