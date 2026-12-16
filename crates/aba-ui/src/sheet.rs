//! The modal sheet on a native `<dialog>` (a bottom sheet on a phone, a centred panel on a wide
//! screen) and the confirmation built on it.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::layer::{BackGuard, back_closes_guarded};
use crate::toast::{ToastArea, Toasts};
use crate::util::{active_element, after, uid};
use crate::widgets::button::ButtonKind;

/// Whether `inner` is `outer` or inside it.
fn holds(outer: &web_sys::Node, inner: &web_sys::Node) -> bool {
    outer.contains(Some(inner))
}

/// Whether `ev` was sent to the dialog element itself (its backdrop), not to its content.
fn on_dialog_itself(ev: &web_sys::Event) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|el| el.tag_name().eq_ignore_ascii_case("dialog"))
}

/// A modal sheet: the browser keeps the focus inside, and Escape, the backdrop and the close
/// button close it; with `back_closes` the phone's back gesture closes it too (see
/// [`crate::layer`]). The content is built only while it is open. When it opens, the focus goes
/// to the element in it that carries `autofocus` (else the browser's first focusable one, the
/// close button); when it closes, the focus goes back to the control that had it before.
///
/// It provides a [`BackGuard`] to its content: a form with unsaved changes can hold it open on
/// every one of those ways out. With the app's [`Toasts`] in context, the app-wide toast area
/// hides while the sheet is open and the sheet shows the toasts inside itself.
///
/// The back gesture reaches a modal dialog two ways: as a history step (popstate), and in Chrome
/// on Android as the dialog's own close request (`cancel`, then `close`, with no history step),
/// as Escape does on a PC. A `cancel` is refused while the guard holds; when the browser does not
/// let it be refused (no user action since the last refusal), the dialog closes and is shown
/// again at once.
///
/// A press that starts inside the sheet and ends on the backdrop (a text selection dragged out)
/// does not close it: only a press that starts and ends on the backdrop does.
#[component]
pub fn Sheet(
    /// Open or closed; the sheet sets it to `false` when it closes itself.
    open: RwSignal<bool>,
    /// The heading.
    #[prop(into)]
    title: Signal<String>,
    /// The phone's back gesture closes the sheet (a history entry while it is open).
    #[prop(optional)]
    back_closes: bool,
    /// The accessible name of the close button; the built-in `existing.close` by default.
    #[prop(optional, into)]
    close_label: MaybeProp<String>,
    /// The id of the element in the content that describes the sheet (`aria-describedby`): a
    /// question's text.
    #[prop(optional, into)]
    described_by: MaybeProp<String>,
    /// A footer outside the scrolling body, below it: the sheet's main action stays in view
    /// however long the body is. Built only while the sheet is open, like the body; its
    /// `autofocus` element may take the opening focus.
    #[prop(optional, into)]
    footer: Option<ViewFn>,
    children: ChildrenFn,
) -> impl IntoView {
    let toasts = use_context::<Toasts>();
    let close_label = text_or(close_label, |t| t.existing.close);
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let title_id = uid("sheet-title");
    // Whether this sheet counts as open (for the toasts and the focus).
    let counted = StoredValue::new(false);
    // The control that had the focus before the sheet opened: it gets it back.
    let opener = StoredValue::new_local(None::<web_sys::HtmlElement>);
    // A press began on the backdrop.
    let down_on_backdrop = StoredValue::new(false);
    // Provided inside the body below, not here: a component shares its parent's owner, and a
    // context provided here would replace a guard the page provides for itself.
    let guard = if back_closes {
        back_closes_guarded(open)
    } else {
        BackGuard::new()
    };
    // A `cancel` the guard held that the browser closed anyway: the `close` shows it again.
    let reopen = StoredValue::new(false);
    // The close button and the backdrop: closed unless the guard holds.
    let request_close = move || {
        if !guard.holds() {
            open.set(false);
        }
    };
    let on_cancel = move |ev: web_sys::Event| {
        if guard.holds() {
            if ev.cancelable() {
                ev.prevent_default();
            } else {
                reopen.set_value(true);
            }
        }
    };
    let on_close = move |_| {
        if !open.get_untracked() {
            // Closed through `open` (the effect below).
            return;
        }
        let held = reopen.get_value() || guard.holds();
        reopen.set_value(false);
        if held {
            if let Some(d) = dialog.get_untracked() {
                let _ = d.show_modal();
            }
        } else {
            open.set(false);
        }
    };
    Effect::new(move |_| {
        let is_open = open.get();
        if let Some(d) = dialog.get() {
            if is_open && !d.open() {
                let before = active_element()
                    .filter(|el| !holds(&d, el))
                    .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
                opener.set_value(before);
                let _ = d.show_modal();
                // The content is in the document by now; the element that asks for the focus
                // gets it (the safe button of a confirmation).
                after(0, move || {
                    if let Some(d) = dialog.get_untracked()
                        && let Ok(Some(el)) = d.query_selector("[autofocus]")
                        && let Ok(el) = el.dyn_into::<web_sys::HtmlElement>()
                    {
                        let _ = el.focus();
                    }
                });
            } else if !is_open && d.open() {
                d.close();
            }
        }
        if counted.get_value() != is_open {
            counted.set_value(is_open);
            if let Some(t) = toasts {
                t.sheet_opened(is_open);
            }
            if !is_open {
                // Back to the control that opened it, unless the focus went somewhere on
                // purpose meanwhile (the action navigated, a field took it).
                after(0, move || {
                    let Some(el) = opener.get_value() else {
                        return;
                    };
                    opener.set_value(None);
                    let lost = active_element().is_none_or(|a| {
                        a.tag_name().eq_ignore_ascii_case("body")
                            || dialog.get_untracked().is_some_and(|d| holds(&d, &a))
                    });
                    if lost && el.is_connected() {
                        let _ = el.focus();
                    }
                });
            }
        }
    });
    on_cleanup(move || {
        if counted.get_value()
            && let Some(t) = toasts
        {
            t.sheet_opened(false);
        }
    });
    view! {
        <dialog
            node_ref=dialog
            class="sheet"
            aria-labelledby=title_id.clone()
            aria-describedby=move || described_by.get()
            on:cancel=on_cancel
            on:close=on_close
            on:pointerdown=move |ev| down_on_backdrop.set_value(on_dialog_itself(&ev))
            on:click=move |ev| {
                let from_backdrop = down_on_backdrop.get_value();
                down_on_backdrop.set_value(false);
                if from_backdrop && on_dialog_itself(&ev) {
                    request_close();
                }
            }
        >
            <div class="sheet-inner">
                <header class="sheet-head">
                    <h2 id=title_id.clone()>{move || title.get()}</h2>
                    <button
                        class="icon-btn"
                        type="button"
                        aria-label=move || close_label.get()
                        title=move || close_label.get()
                        on:click=move |_| request_close()
                    >
                        {icon(Icon::Close)}
                    </button>
                </header>
                <div class="sheet-body">
                    {move || {
                        open.get()
                            .then(|| {
                                provide_context(guard);
                                children()
                            })
                    }}
                </div>
                {move || {
                    let footer = footer.clone()?;
                    open.get().then(|| view! { <div class="sheet-foot">{footer.run()}</div> })
                }}
                {move || {
                    (open.get() && toasts.is_some()).then(|| view! { <ToastArea in_sheet=true /> })
                }}
            </div>
        </dialog>
    }
}

/// "Delete this?" in a sheet: the question, Cancel, and the confirm button (red by default).
/// It opens with the focus on Cancel (the safe answer); Escape, the backdrop and the back
/// gesture (with `back_closes`) cancel. The confirm button runs `on_confirm` and leaves closing
/// to it, so a failed action can keep the sheet open with `busy` back to false.
#[component]
pub fn ConfirmSheet(
    open: RwSignal<bool>,
    #[prop(into)] title: Signal<String>,
    /// The question or the consequence, one paragraph; it describes the sheet.
    #[prop(into)]
    text: Signal<String>,
    on_confirm: Callback<()>,
    /// The confirm button's text; the built-in `existing.confirm` by default.
    #[prop(optional, into)]
    confirm_label: MaybeProp<String>,
    /// The cancel button's text; the built-in `existing.cancel` by default.
    #[prop(optional, into)]
    cancel_label: MaybeProp<String>,
    /// The confirm button is the danger one (a delete); `false` makes it the primary one.
    #[prop(default = true)]
    danger: bool,
    /// While true the confirm button is disabled (the action runs).
    #[prop(optional, into)]
    busy: Signal<bool>,
    #[prop(optional)] back_closes: bool,
    /// The close button's name; the built-in `existing.close` by default.
    #[prop(optional, into)]
    close_label: MaybeProp<String>,
) -> impl IntoView {
    let confirm_label = text_or(confirm_label, |t| t.existing.confirm);
    let cancel_label = text_or(cancel_label, |t| t.existing.cancel);
    let confirm_class = if danger { "btn danger" } else { "btn primary" };
    let text_id = uid("sheet-text");
    let described = text_id.clone();
    view! {
        <Sheet open title back_closes close_label described_by=described>
            <p id=text_id.clone()>{move || text.get()}</p>
            <div class="btn-row">
                <button class="btn" type="button" autofocus on:click=move |_| open.set(false)>
                    {move || cancel_label.get()}
                </button>
                <button
                    class=confirm_class
                    type="button"
                    disabled=move || busy.get()
                    aria-busy=move || busy.get().then_some("true")
                    on:click=move |_| on_confirm.run(())
                >
                    {move || confirm_label.get()}
                </button>
            </div>
        </Sheet>
    }
}

/// A question with three or more answers in a sheet ("keep going, finish now, discard"): the
/// question, and one button per choice in the sheet's footer, so the answers stay in view.
/// Each choice is its label, its [`ButtonKind`] and the callback it runs; a choice leaves
/// closing to its callback (as the confirm button of [`ConfirmSheet`] does), so a failed action
/// can keep the sheet open.
///
/// The rules are [`ConfirmSheet`]'s: it opens with the focus on the safe choice (`safe`, the
/// first by default); Escape, the backdrop and the back gesture (with `back_closes`) close it
/// without an answer; while `busy` is true every choice but the safe one is disabled. Under
/// 700 px the choices stack, one per line.
///
/// ```ignore
/// <ChoiceSheet
///     open
///     title="Leave the session?"
///     text="Your sets so far are kept unless you discard them."
///     choices=vec![
///         ("Keep going".into(), ButtonKind::Default, Callback::new(move |_| open.set(false))),
///         ("Finish now".into(), ButtonKind::Primary, Callback::new(finish)),
///         ("Discard".into(), ButtonKind::Danger, Callback::new(discard)),
///     ]
/// />
/// ```
#[component]
pub fn ChoiceSheet(
    open: RwSignal<bool>,
    #[prop(into)] title: Signal<String>,
    /// The question or the consequence, one paragraph; it describes the sheet.
    #[prop(into)]
    text: Signal<String>,
    /// The answers, in the order they are shown: label, look and what the choice does.
    choices: Vec<(Signal<String>, ButtonKind, Callback<()>)>,
    /// Which choice is the safe one (it gets the opening focus and stays enabled while `busy`);
    /// the first by default. An index past the end means the first.
    #[prop(optional)]
    safe: usize,
    /// While true every choice but the safe one is disabled (the action runs).
    #[prop(optional, into)]
    busy: Signal<bool>,
    #[prop(optional)] back_closes: bool,
    /// The close button's name; the built-in `existing.close` by default.
    #[prop(optional, into)]
    close_label: MaybeProp<String>,
) -> impl IntoView {
    let text_id = uid("sheet-text");
    let described = text_id.clone();
    let safe = if safe < choices.len() { safe } else { 0 };
    let footer = move || {
        let buttons = choices
            .iter()
            .enumerate()
            .map(|(i, (label, kind, run))| {
                let (label, kind, run) = (*label, *kind, *run);
                let is_safe = i == safe;
                view! {
                    <button
                        class=format!("btn {}", kind.class()).trim_end().to_string()
                        type="button"
                        autofocus=is_safe
                        disabled=move || busy.get() && !is_safe
                        aria-busy=move || (busy.get() && !is_safe).then_some("true")
                        on:click=move |_| run.run(())
                    >
                        {move || label.get()}
                    </button>
                }
            })
            .collect_view();
        view! { <div class="btn-row choices">{buttons}</div> }
    };
    view! {
        <Sheet open title back_closes close_label described_by=described footer=footer>
            <p id=text_id.clone()>{move || text.get()}</p>
        </Sheet>
    }
}
