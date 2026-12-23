//! The modal sheet on a native `<dialog>` (a bottom sheet on a phone, a centred panel on a wide
//! screen) and the confirmation built on it.
//!
//! 0.13.0: a name for the usage log (`ui` on [`Sheet`]: `data-ui` on the `dialog`).

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::layer::{BackGuard, back_closes_guarded};
use crate::over;
use crate::toast::{ToastArea, Toasts};
use crate::util::{active_element, after, in_browser, uid};
use crate::widgets::button::ButtonKind;
use aba_core::uilog::UiName;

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

/// Which way a pager step goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Previous,
    Next,
}

/// The least horizontal travel of a swipe, in px.
const SWIPE_MIN_PX: f64 = 60.0;
/// The longest time a swipe may take, in ms.
const SWIPE_MAX_MS: f64 = 600.0;
/// The slide of the new content after a step, in ms (the stylesheet's `.slide-next` and
/// `.slide-prev` last as long).
const SLIDE_MS: u64 = 150;

/// The step a press that moved `dx`, `dy` px in `ms` milliseconds asks for: a swipe is at least
/// 60 px sideways, clearly more sideways than vertical (1.5 times) and quick (under 600 ms). A swipe
/// to the left shows the next item, one to the right the previous one.
pub(crate) fn swipe_step(dx: f64, dy: f64, ms: f64) -> Option<Step> {
    let sideways =
        dx.abs() >= SWIPE_MIN_PX && dx.abs() > 1.5 * dy.abs() && (0.0..SWIPE_MAX_MS).contains(&ms);
    sideways.then_some(if dx < 0.0 { Step::Next } else { Step::Previous })
}

/// Controls that use the arrow keys or the pointer's sideways moves themselves: a swipe or an
/// ArrowLeft/Right that starts in one of them is theirs.
pub(crate) const OWN_ARROWS: &str = "input:not([type=checkbox]):not([type=button]):not([type=submit]):not([type=reset]), \
    textarea, select, [contenteditable]:not([contenteditable=false]), [role=radiogroup], [role=slider], \
    [role=textbox], [role=tablist], [role=listbox], [role=menu], [role=tree], [role=grid], [role=spinbutton]";

/// Whether `el` scrolls sideways (more content than room, and an overflow that scrolls).
fn scrolls_sideways(el: &web_sys::Element) -> bool {
    el.scroll_width() > el.client_width()
        && web_sys::window()
            .and_then(|w| w.get_computed_style(el).ok().flatten())
            .and_then(|style| style.get_property_value("overflow-x").ok())
            .is_some_and(|value| value == "auto" || value == "scroll")
}

/// Whether a press that starts on `target` is not the sheet's swipe: it starts in a range input
/// or another control with its own sideways moves, or in an element that scrolls sideways (a
/// table, a row of chips) between the target and `body`.
fn press_is_not_a_swipe(target: Option<web_sys::EventTarget>, body: &web_sys::Element) -> bool {
    let mut node = target.and_then(|t| t.dyn_into::<web_sys::Element>().ok());
    while let Some(el) = node {
        if el.matches(OWN_ARROWS).unwrap_or(false) || scrolls_sideways(&el) {
            return true;
        }
        if el == *body {
            break;
        }
        node = el.parent_element();
    }
    false
}

/// Whether `dialog` is the one on top: the last open sheet of the page.
fn is_top_sheet(dialog: &web_sys::HtmlDialogElement) -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector_all("dialog.sheet[open]").ok())
        .and_then(|all| all.item(all.length().saturating_sub(1)))
        .is_some_and(|last| {
            let node: &web_sys::Node = dialog;
            last.is_same_node(Some(node))
        })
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
    /// A pager (0.8.0): the sheet shows one item of a list, and these step to the one before
    /// (`on_prev`) and after (`on_next`). With either, the header gets two arrow buttons, the
    /// ArrowLeft and ArrowRight keys step too (unless the focus is in a text field, a select, a
    /// radio group or a slider, which use them themselves), and so does a quick sideways swipe on
    /// the body (a finger or a pen; not a vertical drag, and not one that starts in a range input
    /// or in something that scrolls sideways). The new content slides in for 150 ms, not under
    /// `prefers-reduced-motion`. The app changes `title` (it is announced to a screen reader) and
    /// its content when the callback runs.
    #[prop(optional)]
    on_prev: Option<Callback<()>>,
    /// The step to the next item (see `on_prev`).
    #[prop(optional)]
    on_next: Option<Callback<()>>,
    /// There is an item before this one; the previous arrow, key and swipe do nothing without.
    #[prop(optional, into)]
    has_prev: Signal<bool>,
    /// There is an item after this one.
    #[prop(optional, into)]
    has_next: Signal<bool>,
    /// Where the item stands ("3 of 40": `texts().widgets.position`), shown between the arrows.
    #[prop(optional, into)]
    position: MaybeProp<String>,
    /// A name for the usage log ([`ui_name!`](crate::ui_name)), on the `dialog`.
    #[prop(optional)]
    ui: Option<UiName>,
    children: ChildrenFn,
) -> impl IntoView {
    let toasts = use_context::<Toasts>();
    let close_label = text_or(close_label, |t| t.existing.close);
    let paged = on_prev.is_some() || on_next.is_some();
    let previous_label = text_or(MaybeProp::default(), |t| t.widgets.previous);
    let next_label = text_or(MaybeProp::default(), |t| t.widgets.next);
    // The way the last step went, while its slide lasts; `slide_run` numbers the steps so an
    // older step's timer does not end a newer slide.
    let slide = RwSignal::new(None::<Step>);
    let slide_run = StoredValue::new(0u32);
    let step = move |which: Step| {
        let (callback, there) = match which {
            Step::Previous => (on_prev, has_prev.get_untracked()),
            Step::Next => (on_next, has_next.get_untracked()),
        };
        let Some(callback) = callback.filter(|_| there) else {
            return;
        };
        callback.run(());
        slide.set(Some(which));
        slide_run.update_value(|n| *n = n.wrapping_add(1));
        let mine = slide_run.get_value();
        after(SLIDE_MS, move || {
            if slide_run.try_get_value() == Some(mine) {
                slide.try_set(None);
            }
        });
    };
    // A press on the body that may become a swipe: where and when it started.
    let swipe_from = StoredValue::new(None::<(f64, f64, f64)>);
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
        if dialog.get_untracked().is_some_and(|d| d.open()) {
            // The `close` event comes later than the closing: this one is of a sheet that was opened
            // again meanwhile, and it stays.
            reopen.set_value(false);
            return;
        }
        let held = reopen.get_value() || guard.holds();
        reopen.set_value(false);
        if held {
            if let Some(d) = dialog.get_untracked() {
                let _ = d.show_modal();
                over::modal_opened(&d);
            }
        } else {
            if let Some(d) = dialog.get_untracked() {
                over::modal_closed(&d);
            }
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
                over::modal_opened(&d);
                // The content is in the document by now; the element that asks for the focus
                // gets it (the safe button of a confirmation). The sheet itself may be gone by now.
                after(0, move || {
                    let Some(d) = dialog.try_get_untracked().flatten() else {
                        return;
                    };
                    if let Ok(Some(el)) = d.query_selector("[autofocus]")
                        && let Ok(el) = el.dyn_into::<web_sys::HtmlElement>()
                    {
                        let _ = el.focus();
                    } else if paged {
                        // A paged sheet keeps the focus on itself (named by its heading), not
                        // on the previous arrow the browser would pick first (0.9.0).
                        let _ = d.focus();
                    }
                });
            } else if !is_open && d.open() {
                d.close();
                over::modal_closed(&d);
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
                    let Some(el) = opener.try_get_value().flatten() else {
                        return;
                    };
                    opener.try_set_value(None);
                    let lost = active_element().is_none_or(|a| {
                        a.tag_name().eq_ignore_ascii_case("body")
                            || dialog
                                .try_get_untracked()
                                .flatten()
                                .is_some_and(|d| holds(&d, &a))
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
        // Removed while open: a notice over it goes back to the page.
        if let Some(d) = dialog.try_get_untracked().flatten() {
            over::modal_closed(&d);
        }
    });
    // ArrowLeft and ArrowRight step. On the window, not on the dialog: after a step the focused
    // control may be gone, and the keys must still work then.
    if paged && in_browser() {
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            let which = match ev.key().as_str() {
                "ArrowLeft" => Step::Previous,
                "ArrowRight" => Step::Next,
                _ => return,
            };
            if ev.default_prevented()
                || ev.is_composing()
                || ev.ctrl_key()
                || ev.alt_key()
                || ev.meta_key()
                || ev.shift_key()
                || !open.try_get_untracked().unwrap_or(false)
            {
                return;
            }
            let Some(d) = dialog.get_untracked() else {
                return;
            };
            if !is_top_sheet(&d) {
                return;
            }
            // From inside the sheet, or from the page's body after the focus was lost.
            let from = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
            if let Some(el) = from {
                let inside = holds(&d, &el);
                let loose = el.tag_name().eq_ignore_ascii_case("body")
                    || el.tag_name().eq_ignore_ascii_case("html");
                if !(inside || loose) {
                    return;
                }
                if el.closest(OWN_ARROWS).ok().flatten().is_some() {
                    return;
                }
            }
            ev.prevent_default();
            step(which);
        });
        on_cleanup(move || keys.remove());
    }
    let body_class = move || match slide.get() {
        Some(Step::Next) => "sheet-body slide-next",
        Some(Step::Previous) => "sheet-body slide-prev",
        None => "sheet-body",
    };
    view! {
        <dialog
            node_ref=dialog
            class=if paged { "sheet sheet-paged" } else { "sheet" }
            tabindex=paged.then_some("-1")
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
            data-ui=ui.map(UiName::mark)
        >
            <div class="sheet-inner">
                <header class="sheet-head">
                    <h2 id=title_id.clone()>{move || title.get()}</h2>
                    {paged
                        .then(|| {
                            view! {
                                <div class="sheet-pager">
                                    <button
                                        class="icon-btn"
                                        type="button"
                                        aria-label=move || previous_label.get()
                                        title=move || previous_label.get()
                                        aria-disabled=move || (!has_prev.get()).then_some("true")
                                        on:click=move |_| step(Step::Previous)
                                    >
                                        {icon(Icon::ChevronLeft)}
                                    </button>
                                    <span class="sheet-position">{move || position.get()}</span>
                                    <button
                                        class="icon-btn"
                                        type="button"
                                        aria-label=move || next_label.get()
                                        title=move || next_label.get()
                                        aria-disabled=move || (!has_next.get()).then_some("true")
                                        on:click=move |_| step(Step::Next)
                                    >
                                        {icon(Icon::ChevronRight)}
                                    </button>
                                </div>
                                <span class="sr-only" role="status" aria-live="polite" aria-atomic="true">
                                    {move || title.get()}
                                    {move || position.get().map(|p| format!(", {p}"))}
                                </span>
                            }
                        })}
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
                <div
                    class=body_class
                    on:pointerdown=move |ev: web_sys::PointerEvent| {
                        if !paged || ev.pointer_type() == "mouse" || !ev.is_primary() {
                            swipe_from.set_value(None);
                            return;
                        }
                        let body = ev
                            .current_target()
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                        let refused = body
                            .is_none_or(|body| press_is_not_a_swipe(ev.target(), &body));
                        swipe_from.set_value(
                            (!refused)
                                .then(|| (f64::from(ev.client_x()), f64::from(ev.client_y()), ev.time_stamp())),
                        );
                    }
                    on:pointerup=move |ev: web_sys::PointerEvent| {
                        let Some((x, y, at)) = swipe_from.get_value() else {
                            return;
                        };
                        swipe_from.set_value(None);
                        let moved = (
                            f64::from(ev.client_x()) - x,
                            f64::from(ev.client_y()) - y,
                            ev.time_stamp() - at,
                        );
                        if let Some(which) = swipe_step(moved.0, moved.1, moved.2) {
                            step(which);
                        }
                    }
                    on:pointercancel=move |_| swipe_from.set_value(None)
                >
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swipe_is_far_sideways_quick_and_not_a_vertical_drag() {
        // To the left shows the next item, to the right the previous one.
        assert_eq!(swipe_step(-80.0, 5.0, 200.0), Some(Step::Next));
        assert_eq!(swipe_step(80.0, -5.0, 200.0), Some(Step::Previous));
        // Too short (59 px), too slow, too diagonal (|dx| must exceed 1.5 |dy|), or vertical.
        assert_eq!(swipe_step(-59.0, 0.0, 100.0), None);
        assert_eq!(swipe_step(-60.0, 0.0, 100.0), Some(Step::Next));
        assert_eq!(swipe_step(-90.0, 0.0, 600.0), None);
        assert_eq!(swipe_step(-90.0, 0.0, 599.0), Some(Step::Next));
        assert_eq!(swipe_step(-90.0, 60.0, 100.0), None);
        assert_eq!(swipe_step(-90.0, 59.0, 100.0), Some(Step::Next));
        assert_eq!(swipe_step(5.0, 120.0, 100.0), None);
        // A clock that went backwards is no swipe.
        assert_eq!(swipe_step(-90.0, 0.0, -5.0), None);
    }
}
