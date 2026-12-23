//! What a widget tells the usage log that nobody sees from outside: that the person waits for something,
//! and that something was shown to them. Only words from fixed enums, the number that joins the start of
//! a wait to its end and the element it happened at pass through here; no text of a page can.
//!
//! Without a listener a widget pays one read of a thread-local value: it asks [`on`] (or [`At::new`],
//! which asks) before it makes an effect, a node reference or a closure. Nothing here runs on the host
//! by itself, and nothing changes any markup.

use std::cell::{Cell, OnceCell};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use aba_core::uilog::{Note, Wait};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use web_sys::Element;

use crate::MessageKind;
use crate::util::after;
use crate::widgets::notice::NoticeKind;

/// One thing a widget says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Told {
    /// Something was shown.
    Note(Note),
    /// A wait began; the number is this wait's.
    Waits(u64, Wait),
    /// That wait ended.
    Waited(u64),
}

/// What hears it: the words and the element it happened at (`None`: the place is the page).
type Listener = Rc<dyn Fn(Told, Option<Element>)>;

thread_local! {
    static LISTENER: OnceCell<Listener> = const { OnceCell::new() };
    static LAST_WAIT: Cell<u64> = const { Cell::new(0) };
}

/// Is somebody listening? Widgets ask before they make an effect or a closure for the log.
pub(crate) fn on() -> bool {
    LISTENER.try_with(|l| l.get().is_some()).unwrap_or(false)
}

/// Sets who hears. Once: a second call changes nothing. Call it before the widgets are built, a widget
/// that was built earlier is not told.
// Without the gallery's feature only the capture calls it.
#[allow(dead_code)]
pub(crate) fn listen(f: impl Fn(Told, Option<Element>) + 'static) {
    let _ = LISTENER.try_with(|l| l.set(Rc::new(f)));
}

/// Gives `told` to the listener, if there is one. What the listener reads is no dependency of the
/// effect that told it.
fn tell(told: Told, at: Option<Element>) {
    let listener = LISTENER.try_with(|l| l.get().cloned()).ok().flatten();
    if let Some(listener) = listener {
        untrack(move || listener(told, at));
    }
}

/// Something was shown, at `at`.
pub(crate) fn note(kind: Note, at: Option<Element>) {
    tell(Told::Note(kind), at);
}

/// Tells `Waits` when `busy` turns true, `Waited` when it turns false or the view goes.
pub(crate) fn waits(kind: Wait, busy: Signal<bool>, at: impl Fn() -> Option<Element> + 'static) {
    if !on() {
        return;
    }
    let mut turn = follow(kind, at);
    Effect::new(move |_: Option<()>| {
        if let Some(busy) = busy.try_get() {
            turn(busy);
        }
    });
}

/// How often a spinner looks whether its element stands in the page.
const LOOK_MS: u64 = 100;

/// A wait of the page for as long as the element of `at` stands in the page: a spinner. A
/// `<Suspense>` builds its fallback before it puts it there, keeps it when the data came and may
/// show it again: each time it stands is one wait, and one that never stands tells nothing.
pub(crate) fn page_waits(at: At) {
    if !at.listens() {
        return;
    }
    // Made here: the view's end is the end of the widget's owner.
    let turn = follow(Wait::Page, move || at.get());
    // Not an effect: the element is no signal, and a fallback may be built after its effects ran.
    after(0, move || look(at, turn));
}

/// Tells `turn` whether the element of `at` stands in the page, again and again until the view ended.
fn look(at: At, mut turn: impl FnMut(bool) -> bool + 'static) {
    if turn(at.get().is_some_and(|element| element.is_connected())) {
        after(LOOK_MS, move || look(at, turn));
    }
}

/// [`waits`] without its effect: what it does with each value of `busy`, and whether the view still
/// lives. The view's end is noticed here, by the owner the caller runs in.
fn follow(
    kind: Wait,
    at: impl Fn() -> Option<Element> + 'static,
) -> impl FnMut(bool) -> bool + 'static {
    // The number of the open wait, 0 without one, `GONE` after the view's end.
    const GONE: u64 = u64::MAX;
    let open = Arc::new(AtomicU64::new(0));
    let ends = Arc::clone(&open);
    on_cleanup(move || {
        let id = ends.swap(GONE, Ordering::Relaxed);
        if id != 0 && id != GONE {
            tell(Told::Waited(id), None);
        }
    });
    move |busy| {
        let id = open.load(Ordering::Relaxed);
        if id == GONE {
        } else if busy && id == 0 {
            let id = LAST_WAIT
                .try_with(|last| {
                    last.set(last.get() + 1);
                    last.get()
                })
                .unwrap_or(1);
            open.store(id, Ordering::Relaxed);
            tell(Told::Waits(id, kind), untrack(&at));
        } else if !busy && id != 0 {
            open.store(0, Ordering::Relaxed);
            tell(Told::Waited(id), None);
        }
        id != GONE
    }
}

/// Notes `kind` once, when the view is in the page.
pub(crate) fn shown(kind: Note, at: impl Fn() -> Option<Element> + 'static) {
    if !on() {
        return;
    }
    Effect::new(move |_: Option<()>| note(kind, untrack(&at)));
}

/// Notes `kind` each time `comes` turns true, also when it is true at the start.
pub(crate) fn each_time(
    kind: Note,
    comes: Signal<bool>,
    at: impl Fn() -> Option<Element> + 'static,
) {
    if !on() {
        return;
    }
    let mut turn = rises(kind, at);
    Effect::new(move |_: Option<()>| {
        if let Some(comes) = comes.try_get() {
            turn(comes);
        }
    });
}

/// [`each_time`] without its effect.
fn rises(kind: Note, at: impl Fn() -> Option<Element> + 'static) -> impl FnMut(bool) + 'static {
    let mut was = false;
    move |now| {
        if now && !was {
            note(kind, untrack(&at));
        }
        was = now;
    }
}

/// What a toast tells. Its words are not passed on.
pub(crate) const fn toast_note(error: bool) -> Note {
    if error { Note::Error } else { Note::Info }
}

/// What a notice tells: nothing unless it is announced.
pub(crate) const fn notice_note(kind: NoticeKind, announce: bool) -> Option<Note> {
    match (announce, kind) {
        (false, _) => None,
        (true, NoticeKind::Error) => Some(Note::Error),
        (true, NoticeKind::Warn) => Some(Note::Warning),
        (true, NoticeKind::Info | NoticeKind::Ok) => Some(Note::Info),
    }
}

/// What a message page tells.
pub(crate) const fn message_note(kind: MessageKind) -> Note {
    match kind {
        MessageKind::NoAccess => Note::Refusal,
        MessageKind::NotFound | MessageKind::Fault => Note::Error,
    }
}

/// Where a widget is: its element, filled when it is built (`node_ref=at`). It holds something only
/// while somebody listens.
#[derive(Clone, Copy)]
pub(crate) struct At(Option<StoredValue<Option<Element>, LocalStorage>>);

impl At {
    pub(crate) fn new() -> At {
        At(on().then(|| StoredValue::new_local(None)))
    }

    /// Whether somebody listened when it was made: only then is there anything to tell.
    pub(crate) fn listens(self) -> bool {
        self.0.is_some()
    }

    pub(crate) fn get(self) -> Option<Element> {
        self.0.and_then(|element| element.try_get_value().flatten())
    }
}

impl<E: ElementType> NodeRefContainer<E> for At {
    fn load(self, el: &Element) {
        if let Some(element) = self.0 {
            element.try_set_value(Some(el.clone()));
        }
    }
}

/// For the gallery's page of tellers (the feature `uilog-probe`, never for an app): hears what the
/// widgets tell as `(what, number, word, element)`. `what` is `note`, `waits` or `waited`; the number
/// joins a wait to its end and is 0 for a note; the word is empty for `waited`.
#[cfg(feature = "uilog-probe")]
#[doc(hidden)]
pub fn probe(f: impl Fn(&'static str, u64, &'static str, Option<Element>) + 'static) {
    listen(move |told, at| match told {
        Told::Note(kind) => f("note", 0, kind.word(), at),
        Told::Waits(id, kind) => f("waits", id, kind.word(), at),
        Told::Waited(id) => f("waited", id, "", at),
    });
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::toast::Toasts;

    /// Listens, and gives what was heard. Each test runs in a thread of its own, so each has its own
    /// listener.
    fn heard() -> Rc<RefCell<Vec<Told>>> {
        let all = Rc::new(RefCell::new(Vec::new()));
        let put = Rc::clone(&all);
        listen(move |told, _| put.borrow_mut().push(told));
        all
    }

    /// Runs `view` in an owner and ends it: what a view's end does.
    fn a_view(view: impl FnOnce()) {
        let owner = Owner::new();
        owner.with(view);
        owner.cleanup();
    }

    fn page() -> Option<Element> {
        None
    }

    #[test]
    fn without_a_listener_nothing_is_on_and_nothing_is_made() {
        assert!(!on());
        assert!(!At::new().listens());
        note(Note::Error, None);
        a_view(|| waits(Wait::Page, Signal::stored(true), page));
    }

    #[test]
    fn a_second_listener_changes_nothing() {
        let first = heard();
        let second = heard();
        assert!(on());
        assert!(At::new().listens());
        note(Note::Info, None);
        assert_eq!(*first.borrow(), [Told::Note(Note::Info)]);
        assert!(second.borrow().is_empty());
    }

    #[test]
    fn a_wait_begins_once_ends_once_and_has_its_own_number() {
        let all = heard();
        a_view(|| {
            let mut turn = follow(Wait::Button, page);
            turn(false);
            turn(true);
            turn(true);
            turn(false);
            turn(false);
            turn(true);
            turn(false);
        });
        let all = all.borrow();
        let [
            Told::Waits(a, Wait::Button),
            Told::Waited(a_end),
            Told::Waits(b, Wait::Button),
            Told::Waited(b_end),
        ] = all[..]
        else {
            panic!("{all:?}");
        };
        assert_eq!((a, b), (a_end, b_end));
        assert_ne!(a, b);
    }

    #[test]
    fn the_end_of_the_view_ends_a_wait_and_nothing_follows() {
        let all = heard();
        let owner = Owner::new();
        // A spinner: busy from its mount on.
        let mut turn = owner.with(|| follow(Wait::Page, page));
        turn(true);
        owner.cleanup();
        turn(false);
        turn(true);
        let all = all.borrow();
        let [Told::Waits(id, Wait::Page), Told::Waited(end)] = all[..] else {
            panic!("{all:?}");
        };
        assert_eq!(id, end);
    }

    #[test]
    fn a_view_that_never_waited_ends_without_a_word() {
        let all = heard();
        a_view(|| {
            follow(Wait::Button, page)(false);
        });
        assert!(all.borrow().is_empty());
    }

    #[test]
    fn what_comes_is_told_each_time_it_comes() {
        let all = heard();
        let mut turn = rises(Note::Offline, page);
        for shown in [true, true, false, false, true] {
            turn(shown);
        }
        assert_eq!(*all.borrow(), [Told::Note(Note::Offline); 2]);
    }

    #[test]
    fn a_toast_tells_its_kind_and_nothing_of_its_words() {
        let all = heard();
        let toasts = Toasts::new();
        toasts.show(
            "Not saved.",
            vec!["The disk is full.".into()],
            true,
            None,
            0,
        );
        toasts.show("Saved.", Vec::new(), false, None, 0);
        assert_eq!(
            *all.borrow(),
            [Told::Note(Note::Error), Told::Note(Note::Info)]
        );
    }

    #[test]
    fn a_notice_tells_only_when_it_is_announced() {
        let told = |kind| notice_note(kind, true);
        assert_eq!(told(NoticeKind::Error), Some(Note::Error));
        assert_eq!(told(NoticeKind::Warn), Some(Note::Warning));
        assert_eq!(told(NoticeKind::Ok), Some(Note::Info));
        assert_eq!(told(NoticeKind::Info), Some(Note::Info));
        for kind in [
            NoticeKind::Info,
            NoticeKind::Ok,
            NoticeKind::Warn,
            NoticeKind::Error,
        ] {
            assert_eq!(notice_note(kind, false), None, "{kind:?}");
        }
    }

    #[test]
    fn a_message_page_refuses_or_fails() {
        assert_eq!(message_note(MessageKind::NoAccess), Note::Refusal);
        assert_eq!(message_note(MessageKind::NotFound), Note::Error);
        assert_eq!(message_note(MessageKind::Fault), Note::Error);
    }

    #[test]
    fn a_listener_changes_no_markup_and_nothing_runs_on_the_host() {
        use crate::{ErrorBox, MessagePage, Notice, OfflineNote, Spinner};
        let draw = || {
            crate::in_lang(crate::Lang::English, || {
                view! {
                    <Spinner />
                    <ErrorBox message="No list." />
                    <Notice announce=true text="Saved." />
                    <MessagePage />
                    <OfflineNote on_retry=Callback::new(|()| ()) offline=true />
                    <OfflineNote on_retry=Callback::new(|()| ()) offline=true one_line=true />
                }
                .to_html()
            })
        };
        let quiet = draw();
        let all = heard();
        assert_eq!(draw(), quiet);
        assert!(all.borrow().is_empty(), "{:?}", all.borrow());
    }

    /// The seven files whose widgets tell, as they stand.
    const TELLERS: [(&str, &str); 7] = [
        ("widgets/button.rs", include_str!("../widgets/button.rs")),
        ("feedback.rs", include_str!("../feedback.rs")),
        ("toast.rs", include_str!("../toast.rs")),
        ("widgets/notice.rs", include_str!("../widgets/notice.rs")),
        ("flows/message.rs", include_str!("../flows/message.rs")),
        ("flows/offline.rs", include_str!("../flows/offline.rs")),
        (
            "src/ui/button.rs (maud)",
            include_str!("../../../../src/ui/button.rs"),
        ),
    ];

    /// The arguments of the call whose `(` ends `rest`'s head.
    fn arguments(rest: &str) -> &str {
        let mut depth = 0;
        for (i, c) in rest.char_indices() {
            match c {
                '(' => depth += 1,
                ')' if depth == 0 => return &rest[..i],
                ')' => depth -= 1,
                _ => {}
            }
        }
        rest
    }

    /// Every `told::` call of the tellers, as `(file, function, arguments)`.
    fn calls() -> Vec<(&'static str, &'static str, &'static str)> {
        let mut all = Vec::new();
        for (file, source) in TELLERS {
            for (at, _) in source.match_indices("told::") {
                let rest = &source[at + "told::".len()..];
                let Some(open) = rest.find(|c: char| !(c.is_alphanumeric() || "_:".contains(c)))
                else {
                    continue;
                };
                if rest[open..].starts_with('(') {
                    all.push((file, &rest[..open], arguments(&rest[open + 1..])));
                }
            }
        }
        all
    }

    #[test]
    fn no_call_of_a_teller_passes_a_text() {
        let calls = calls();
        assert!(calls.len() >= 12, "only {} calls found", calls.len());
        for (file, function, arguments) in calls {
            assert!(
                [
                    "on",
                    "At::new",
                    "note",
                    "waits",
                    "page_waits",
                    "shown",
                    "each_time",
                    "toast_note",
                    "notice_note",
                    "message_note",
                ]
                .contains(&function),
                "{file}: told::{function}"
            );
            // Enums, a signal of bool, an element: no literal and nothing that holds words.
            let words: Vec<&str> = arguments
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .collect();
            for text in [
                "label",
                "text",
                "title",
                "message",
                "details",
                "name",
                "words",
                "href",
                "format",
                "to_string",
            ] {
                assert!(
                    !words.contains(&text),
                    "{file}: told::{function}({arguments}) passes {text}"
                );
            }
            assert!(
                !arguments.contains('"'),
                "{file}: told::{function}({arguments}) passes a literal"
            );
        }
    }

    #[test]
    fn nothing_here_takes_a_text() {
        let source = include_str!("told.rs");
        let code = source.split("#[cfg(test)]").next().unwrap_or(source);
        for line in code.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            assert!(!line.contains("String"), "{line}");
            // The probe's callback hands out words of the fixed enums only.
            let without_fixed = line.replace("&'static str", "");
            assert!(!without_fixed.contains("&str"), "{line}");
        }
    }
}
