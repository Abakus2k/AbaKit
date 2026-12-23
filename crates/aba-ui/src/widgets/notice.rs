//! An inline note with a kind (info, ok, warn, error) and actions.
//!
//! Markup: docs/markup-contract.md, section 2 (Notice): `div.notice.<kind> > ICON +
//! div.notice-body (p.notice-title?, p, more) + div.notice-actions?`. A notice is static by
//! default (it is in the page when the page is read); one that appears while the person is on the
//! page is announced: `role="status"`, or `role="alert"` for an error.
//!
//! 0.5.0: a flash (`div.notice.<kind>.flash`, fixture `widgets/notice-flash`) is the sign of what
//! just happened, in its place: after a few seconds it fades and folds its height away, CSS only
//! (so the maud twin does the same without a script); it waits while hovered or focused, and
//! under reduced motion it stays. A notice of the kind Info draws the Info icon (an i in a
//! circle), no longer the speech bubble.
//!
//! 0.11.0: [`NoticeSize::Big`] (`div.notice.<kind>.big`, fixture `widgets/notice-big`) is one urgent
//! prompt read at arm's length: larger text and icon and a thicker edge, larger still in the
//! legible look. The kinds and the roles are the same.
//!
//! 0.12.0: `over` lays a notice over the page and over an open sheet, and moves nothing: `span[hidden]
//! > div.notice.<kind>.over` (fixture `widgets/notice-over`), and the inner element is moved into the
//! page's one `div.over-layer` once it is mounted (`crate::over`).
//!
//! 0.13.0: an announced notice (`announce`) is noted by the usage log, by its kind and never its words,
//! when it comes and again each time its flash starts again. A notice without `announce` is not.

use leptos::either::Either;
use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon as draw};
use crate::over as layer;
use crate::uilog::told;

/// What a notice says about itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticeKind {
    /// Something worth knowing.
    #[default]
    Info,
    /// It worked, or it is fine.
    Ok,
    /// Take care: the thing still works.
    Warn,
    /// It did not work.
    Error,
}

impl NoticeKind {
    /// The class that goes with `.notice`.
    pub const fn class(self) -> &'static str {
        match self {
            NoticeKind::Info => "info",
            NoticeKind::Ok => "ok",
            NoticeKind::Warn => "warn",
            NoticeKind::Error => "error",
        }
    }

    /// The icon that goes with the kind, so the kind is never told by colour alone: an i in a
    /// circle (info, since 0.5.0), a check (ok), a warning sign (warn, error).
    pub const fn icon(self) -> Icon {
        match self {
            NoticeKind::Info => Icon::Info,
            NoticeKind::Ok => Icon::Check,
            NoticeKind::Warn | NoticeKind::Error => Icon::Warning,
        }
    }

    /// The live region role of an announced notice: `alert` for an error, `status` otherwise.
    pub const fn role(self) -> &'static str {
        match self {
            NoticeKind::Error => "alert",
            _ => "status",
        }
    }
}

/// How large a notice is (0.11.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticeSize {
    /// The size of the page's own text.
    #[default]
    Normal,
    /// One urgent prompt, read at arm's length: larger text and icon.
    Big,
}

/// An inline note: a kind, an optional title, a line of text, more content and actions.
///
/// ```ignore
/// <Notice kind=NoticeKind::Warn title="Offline copy" text="Changes are kept on this device."
///     actions=|| view! { <Button label="Reload" /> } />
/// <Notice kind=NoticeKind::Error text="Not saved." announce=true />
/// <Notice kind=NoticeKind::Ok text="Saved." announce=true flash=true />
/// <Show when=move || falling.get()>
///     <Notice over=true kind=NoticeKind::Error size=NoticeSize::Big title="Take cover"
///         actions=move || view! { <Button label="Seen" on_click=seen /> } />
/// </Show>
/// ```
#[component]
pub fn Notice(
    #[prop(optional)] kind: NoticeKind,
    #[prop(optional, into)] title: MaybeProp<String>,
    /// The note's line of text.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    /// Announce it to a screen reader when it appears (`role="status"`, `"alert"` for an error).
    /// Leave it off for a notice that is in the page from the start.
    #[prop(optional)]
    announce: bool,
    /// A flash: the sign of what just happened ("Saved."), in its place. After about three
    /// seconds it fades and folds its height away (CSS only, class `flash`), so what follows moves
    /// up into its place; it waits while the pointer is over it or the focus in it, and under
    /// reduced motion it stays. It stays in the accessibility tree (read in page order). Give it
    /// no actions: they would go with it. A flash that stays mounted shows again, from the
    /// start, whenever its `text` or `title` changes (a second "Saved (2)."), so the app may
    /// keep one and change its words, or mount a new one per event.
    #[prop(optional)]
    flash: bool,
    /// Another icon than the kind's.
    #[prop(optional)]
    icon: Option<Icon>,
    /// [`NoticeSize::Big`] for one urgent prompt read at arm's length (0.11.0).
    #[prop(optional)]
    size: NoticeSize,
    /// Over everything (0.12.0): it lies over the page and over an open [`crate::Sheet`] or the
    /// full screen of the pictures for as long as it is mounted, and moves nothing. It does not take
    /// the focus and closes nothing; only its own box takes presses, and its buttons are the last
    /// Tab stops of the open sheet or of the page. Several stand below each other. When it goes
    /// while the focus is in it, the focus returns to where it came from.
    ///
    /// It is always announced, once, and again when its `title` or `text` changes (so a number that
    /// changes all the time belongs into the children); `announce` and `flash` change nothing here.
    ///
    /// Its place is set with custom properties on `:root` (the layer lies outside the app's own
    /// elements, so a value set further in does not reach it): `--over-top` (8 px below the strip
    /// over the pages), `--over-bottom` (the lowest it may reach, 8 px; for a notice at the bottom
    /// of the window `--over-top: auto` and this one) and `--over-width` (40 rem at most). A rule
    /// of the app that names a parent of the notice does not reach it either. The dialogs it lies
    /// over are the kit's; an app's own modal `<dialog>` covers it. Over a video or a canvas that
    /// is full screen by itself it is seen but takes no press: make the element around it full
    /// screen instead.
    #[prop(optional)]
    over: bool,
    /// More content in the body, below the text (a list, a link).
    #[prop(optional)]
    children: Option<Children>,
    /// Buttons or links at the end: a closure that builds them.
    #[prop(optional, into)]
    actions: Option<ViewFn>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let flash = flash && !over;
    let own = notice_class(kind, size, flash, over);
    let root = NodeRef::<leptos::html::Div>::new();
    // What the usage log hears, if anybody listens: nothing for a notice that is not announced.
    let word = told::on()
        .then(|| told::notice_note(kind, announce))
        .flatten();
    if let Some(word) = word {
        told::shown(word, move || {
            root.try_get_untracked().flatten().map(Into::into)
        });
    }
    if over {
        let id = layer::ticket();
        Effect::new(move |_| {
            let Some(element) = root.get() else {
                return;
            };
            let sentence = layer::sentence(title.get().as_deref(), text.get().as_deref());
            layer::put(id, &element, kind == NoticeKind::Error, sentence);
        });
        on_cleanup(move || layer::take(id));
    }
    if flash {
        // The fold animation runs once per element and keeps its folded end: when the words
        // change, start it over, so the new words show and fold away in their turn.
        Effect::new(move |seen: Option<()>| {
            title.track();
            text.track();
            if seen.is_some()
                && let Some(element) = root.get_untracked()
            {
                restart_flash(&element);
                if let Some(word) = word {
                    told::note(word, Some(element.into()));
                }
            }
        });
    }
    // Over everything it has no role: the layer's own live regions say it, and an element with
    // `role=alert` would be read again whenever it is moved.
    let role = (announce && !over).then(|| kind.role());
    let note = view! {
        <div node_ref=root class=class_attr(own, class) role=role>
            {draw(icon.unwrap_or(kind.icon()))}
            <div class="notice-body">
                {move || title.get().map(|line| view! { <p class="notice-title">{line}</p> })}
                {move || text.get().map(|line| view! { <p>{line}</p> })}
                {children.map(|children| children())}
            </div>
            {actions.map(|actions| view! { <div class="notice-actions">{actions.run()}</div> })}
        </div>
    };
    if over {
        // The span stays: it is the view's own place in the page, and all that Leptos removes.
        Either::Left(view! { <span hidden=true>{note}</span> })
    } else {
        Either::Right(note)
    }
}

/// Starts a flash's fade and fold over: the class `flash` off, a style flush (reading the
/// height), and on again, so the browser sees a new animation.
fn restart_flash(element: &web_sys::HtmlElement) {
    let classes = element.class_list();
    let _ = classes.remove_1("flash");
    let _ = element.offset_height();
    let _ = classes.add_1("flash");
}

/// The classes of a notice's root: `notice <kind>`, `big` for a big one, `flash` for a flash and
/// `over` for one over everything.
fn notice_class(kind: NoticeKind, size: NoticeSize, flash: bool, over: bool) -> String {
    let mut class = format!("notice {}", kind.class());
    if size == NoticeSize::Big {
        class.push_str(" big");
    }
    if flash {
        class.push_str(" flash");
    }
    if over {
        class.push_str(" over");
    }
    class
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flash_is_a_class_of_the_notice() {
        let plain = NoticeSize::Normal;
        assert_eq!(
            notice_class(NoticeKind::Ok, plain, true, false),
            "notice ok flash"
        );
        assert_eq!(
            notice_class(NoticeKind::Warn, plain, false, false),
            "notice warn"
        );
        assert_eq!(
            notice_class(NoticeKind::Error, NoticeSize::Big, false, false),
            "notice error big"
        );
        assert_eq!(
            notice_class(NoticeKind::Error, NoticeSize::Big, false, true),
            "notice error big over"
        );
    }

    #[test]
    fn info_draws_the_info_icon() {
        assert_eq!(NoticeKind::Info.icon(), Icon::Info);
    }

    #[test]
    fn an_error_is_an_alert_and_the_rest_are_status() {
        assert_eq!(NoticeKind::Error.role(), "alert");
        for kind in [NoticeKind::Info, NoticeKind::Ok, NoticeKind::Warn] {
            assert_eq!(kind.role(), "status");
        }
    }

    #[test]
    fn every_kind_has_a_class_and_an_icon() {
        let classes: Vec<_> = [
            NoticeKind::Info,
            NoticeKind::Ok,
            NoticeKind::Warn,
            NoticeKind::Error,
        ]
        .map(NoticeKind::class)
        .to_vec();
        assert_eq!(classes, ["info", "ok", "warn", "error"]);
        assert_eq!(NoticeKind::Ok.icon(), Icon::Check);
    }
}
