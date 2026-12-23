//! The notice (markup contract,
//! section 2): an inline note with a kind, an icon, an optional title, the text and actions.
//! Moved here from `feedback.rs` in 0.5.0. New in 0.5.0: [`Notice::flash`] (the sign of what
//! just happened, which fades and folds away in its place, CSS only) and the Info icon for [`NoticeKind::Info`] (it was the speech bubble).
//! New in 0.11.0: [`NoticeSize::Big`], one urgent prompt read at arm's length.
//! New in 0.12.0: [`Notice::over`], a notice that lies over the page and moves nothing.

use aba_core::Icon;
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::{class_list, rendered};

// ---- notice -----------------------------------------------------------------------------------

/// What a notice is about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NoticeKind {
    #[default]
    Info,
    Ok,
    Warn,
    Error,
}

impl NoticeKind {
    /// The class that follows `notice`.
    pub const fn class(self) -> &'static str {
        match self {
            NoticeKind::Info => "info",
            NoticeKind::Ok => "ok",
            NoticeKind::Warn => "warn",
            NoticeKind::Error => "error",
        }
    }

    /// Its icon: an i in a circle (since 0.5.0), a check, a warning sign (twice: a warning and an error differ
    /// by colour and by their words).
    pub const fn icon(self) -> Icon {
        match self {
            NoticeKind::Info => Icon::Info,
            NoticeKind::Ok => Icon::Check,
            NoticeKind::Warn | NoticeKind::Error => Icon::Warning,
        }
    }
}

/// How large a notice is (0.11.0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NoticeSize {
    /// The size of the page's own text.
    #[default]
    Normal,
    /// One urgent prompt, read at arm's length: larger text and icon.
    Big,
}

/// A notice (`div.notice.<kind>`): an icon, an optional title, the text and optional actions.
/// Static by default, as a page's own text is; [`Notice::announced`] makes it a live region
/// (`role="status"`, or `role="alert"` for an error) for one that appears after the page loaded.
///
/// ```
/// use aba_kit::ui::{Notice, NoticeKind};
/// use maud::Render;
///
/// let html = Notice::new(NoticeKind::Error, "Not saved.").announced().render().into_string();
/// assert!(html.starts_with(r#"<div class="notice error" role="alert">"#));
/// ```
#[derive(Debug, Clone)]
pub struct Notice {
    kind: NoticeKind,
    title: Option<String>,
    text: Markup,
    actions: Option<Markup>,
    announced: bool,
    flash: bool,
    size: NoticeSize,
    over: bool,
    class: Option<String>,
}

impl Notice {
    /// A notice of `kind` with `text` (one paragraph; the app's own words or markup).
    pub fn new(kind: NoticeKind, text: impl Render) -> Notice {
        Notice {
            kind,
            title: None,
            text: rendered(text),
            actions: None,
            announced: false,
            flash: false,
            size: NoticeSize::Normal,
            over: false,
            class: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Notice {
        self.title = Some(title.into());
        self
    }

    /// Buttons or links beside the text (`div.notice-actions`).
    pub fn actions(mut self, actions: Markup) -> Notice {
        self.actions = Some(actions);
        self
    }

    /// A live region: a screen reader says it when it appears.
    pub fn announced(mut self) -> Notice {
        self.announced = true;
        self
    }

    /// A flash (`.flash`): the sign of what just happened after a form post ("Saved."), in its
    /// place. The page comes with it and nothing removes it, so the stylesheet does: after about
    /// three seconds it fades and folds its height away, and what follows moves up into its
    /// place. It waits while the pointer is over it or the focus in it; under reduced motion it
    /// stays. It stays in the accessibility tree, read in page order. Give it no actions.
    ///
    /// ```
    /// use aba_kit::ui::{Notice, NoticeKind};
    /// use maud::Render;
    ///
    /// let html = Notice::new(NoticeKind::Ok, "Saved.").flash().render().into_string();
    /// assert!(html.starts_with(r#"<div class="notice ok flash">"#));
    /// ```
    pub fn flash(mut self) -> Notice {
        self.flash = true;
        self
    }

    /// [`NoticeSize::Big`] for one urgent prompt read at arm's length (`.big`, 0.11.0): larger
    /// text and icon, the same kinds and roles.
    ///
    /// ```
    /// use aba_kit::ui::{Notice, NoticeKind, NoticeSize};
    /// use maud::Render;
    ///
    /// let html = Notice::new(NoticeKind::Warn, "Close the window.")
    ///     .size(NoticeSize::Big)
    ///     .render()
    ///     .into_string();
    /// assert!(html.starts_with(r#"<div class="notice warn big">"#));
    /// ```
    pub fn size(mut self, size: NoticeSize) -> Notice {
        self.size = size;
        self
    }

    /// Over the page (`div.over-layer > div.notice.<kind>.over`, 0.12.0): fixed at the top of the
    /// window by the stylesheet, without a script, so nothing below it moves. Its place is set with
    /// `--over-top`, `--over-bottom` and `--over-width` on `:root`. It is a live region like an
    /// announced one, and [`Notice::flash`] changes nothing here. It stays until the page is loaded
    /// anew without it: give it a link or a form that does that. It cannot lie over a modal
    /// `<dialog>` that a script opened; the Leptos `Notice` can.
    ///
    /// A page has one such layer. For more than one notice over the page use [`over_layer`]: two
    /// of these would each bring a layer of their own and lie exactly on top of each other.
    ///
    /// ```
    /// use aba_kit::ui::{Notice, NoticeKind};
    /// use maud::Render;
    ///
    /// let html = Notice::new(NoticeKind::Error, "Take cover.").over().render().into_string();
    /// assert!(html.starts_with(
    ///     r#"<div class="over-layer"><div class="notice error over" role="alert">"#
    /// ));
    /// ```
    pub fn over(mut self) -> Notice {
        self.over = true;
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Notice {
        self.class = Some(class.into());
        self
    }
}

impl Notice {
    /// The notice itself, without the layer of one that lies over the page.
    fn note(&self) -> Markup {
        let role = (self.announced || self.over).then_some(match self.kind {
            NoticeKind::Error => "alert",
            _ => "status",
        });
        let class = class_list(
            "notice",
            &[
                Some(self.kind.class()),
                (self.size == NoticeSize::Big).then_some("big"),
                (self.flash && !self.over).then_some("flash"),
                self.over.then_some("over"),
                self.class.as_deref(),
            ],
        );
        let note = html! {
            div class=(class) role=[role] {
                (icon(self.kind.icon()))
                div class="notice-body" {
                    @if let Some(title) = &self.title { p class="notice-title" { (title) } }
                    p { (self.text) }
                }
                @if let Some(actions) = &self.actions {
                    div class="notice-actions" { (actions) }
                }
            }
        };
        note
    }
}

impl Render for Notice {
    fn render(&self) -> Markup {
        let note = self.note();
        if self.over {
            html! { div class="over-layer" { (note) } }
        } else {
            note
        }
    }
}

/// Several notices over the page in one layer, below each other in the order given
/// (`div.over-layer > div.notice.<kind>.over`, 0.12.0): each is one as [`Notice::over`] makes it,
/// which need not be called. Nothing without a notice.
///
/// ```
/// use aba_kit::ui::{Notice, NoticeKind, over_layer};
///
/// let html = over_layer([
///     Notice::new(NoticeKind::Error, "Take cover."),
///     Notice::new(NoticeKind::Ok, "The link is back."),
/// ])
/// .into_string();
/// assert_eq!(html.matches("over-layer").count(), 1);
/// ```
pub fn over_layer(notices: impl IntoIterator<Item = Notice>) -> Markup {
    let notes: Vec<Markup> = notices.into_iter().map(|n| n.over().note()).collect();
    html! {
        @if !notes.is_empty() {
            div class="over-layer" {
                @for note in &notes { (note) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_draws_the_info_icon_and_a_flash_has_its_class() {
        assert_eq!(NoticeKind::Info.icon(), Icon::Info);
        let html = Notice::new(NoticeKind::Info, "x")
            .flash()
            .class("wide")
            .render()
            .into_string();
        assert!(
            html.starts_with(r#"<div class="notice info flash wide">"#),
            "{html}"
        );
        let info = Icon::Info.paths()[0];
        assert!(html.contains(info), "{html}");
    }

    #[test]
    fn a_notice_over_the_page_does_not_fold_away() {
        let html = Notice::new(NoticeKind::Ok, "x")
            .over()
            .flash()
            .class("wide")
            .render()
            .into_string();
        assert!(
            html.starts_with(
                r#"<div class="over-layer"><div class="notice ok over wide" role="status">"#
            ),
            "{html}"
        );
    }

    #[test]
    fn a_notice_is_static_unless_announced() {
        let quiet = Notice::new(NoticeKind::Warn, "x").render().into_string();
        assert!(!quiet.contains("role"), "{quiet}");
        for (kind, role) in [
            (NoticeKind::Info, "status"),
            (NoticeKind::Ok, "status"),
            (NoticeKind::Warn, "status"),
            (NoticeKind::Error, "alert"),
        ] {
            let html = Notice::new(kind, "x").announced().render().into_string();
            assert!(html.contains(&format!(r#"role="{role}""#)), "{html}");
        }
    }
}
