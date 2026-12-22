//! A popup menu of actions anchored to a trigger button (0.9.0).
//!
//! Markup: docs/markup-contract.md, section 5d, and the fixtures `widgets/action-menu*`. The
//! pattern is WAI-ARIA's menu button:
//!
//! - the trigger is a button with `aria-haspopup="menu"` and `aria-expanded`;
//! - the popup is `div.menu-list[role=menu]` named by the trigger (`aria-labelledby`), hidden
//!   while closed, with one `button.menu-item[role=menuitem]` per action (an icon, a label; one may
//!   be `danger`);
//! - opening puts the focus on the first item (on the last one for ArrowUp on the trigger);
//!   ArrowDown and ArrowUp move (wrapping), Home and End go to the ends, a disabled item is never
//!   reached; Escape, a press outside, Tab and a choice close it, and the focus goes back to the
//!   trigger (a press outside leaves the focus where the person pressed); the focus leaving the
//!   frame closes it too (0.11.0: a menu whose items are all disabled keeps the focus on its
//!   trigger, and Tab moves on from there);
//! - an open menu is a layer of the history (0.11.0): the phone's back closes it and stays on
//!   the page. So that a choice may navigate or open a sheet, its callback runs once the menu's
//!   history step is taken back, a moment after the click; see [`MenuItem::at_once`];
//! - 0.11.0: an item may be a link ([`MenuItem::link`], `a[role=menuitem]`, Enter and Space
//!   follow it) and may be one choice of several ([`MenuItem::checked`], `menuitemradio`);
//! - the menu opens below the trigger, flips above it when there is no room below, and is moved
//!   sideways into the viewport (a 320 px phone) with an 8 px margin: Rust measures it and writes
//!   the shift through the CSSOM (`--menu-x`, never a style attribute: the apps' CSP).
//!
//! | Piece | What it is |
//! |---|---|
//! | [`ActionMenu`] | the whole thing: a three-dot icon button and its menu |
//! | [`use_menu`], [`MenuControl`] | the headless state: open, close, the ids; for a trigger of the app's own |
//! | [`MenuAnchor`], [`MenuList`] | the two parts [`ActionMenu`] is made of: the frame that holds the trigger and the list, and the popup |
//!
//! ```ignore
//! // The whole menu:
//! <ActionMenu
//!     trigger_label="More actions for Tomato soup"
//!     items=vec![
//!         MenuItem::new("Edit", Callback::new(move |()| edit())).icon(Icon::Edit),
//!         MenuItem::new("Delete", Callback::new(move |()| ask_delete())).icon(Icon::Trash).danger(),
//!     ]
//! />
//!
//! // A trigger of the app's own:
//! let menu = use_menu();
//! view! {
//!     <MenuAnchor menu>
//!         <Button label="Add" icon=Icon::Plus id=menu.trigger_id() haspopup=Haspopup::Menu
//!             expanded=menu.is_open() on_click=Callback::new(move |()| menu.toggle()) />
//!         <MenuList menu items=items />
//!     </MenuAnchor>
//! }
//! ```
//!
//! The classes are in `assets/theme/53-menu.css`. A server-rendered page has no script to do
//! this: the maud twin (`aba_kit::ui::ActionMenu`) is a native `details` with plain links and
//! buttons in a list, which opens and closes without a script and has no `role=menu` (its keys
//! would not work).

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::button::{Haspopup, IconButton};
use super::common::class_attr;
use super::tooltip::{must_flip, shift_into_view};
use crate::form::Bind;
use crate::icon::{Icon, icon as draw};
use crate::lang::text_or;
use crate::layer::{back_closes, close_then};
use crate::util::{
    active_element, after, capture, document_of_page, element_by_id, focus_id, in_browser, is_off,
    root_element, roving_target, uid,
};

/// Sets `history.scrollRestoration` to `to` when it is `from`; whether it was.
fn swap_restoration(from: &str, to: &str) -> bool {
    let Ok(history) = window().history() else {
        return false;
    };
    let key = wasm_bindgen::JsValue::from_str("scrollRestoration");
    let is = js_sys::Reflect::get(&history, &key).ok();
    is.and_then(|v| v.as_string()).as_deref() == Some(from)
        && js_sys::Reflect::set(&history, &key, &to.into()).unwrap_or(false)
}

/// The room the menu keeps to the edge of the viewport.
const MARGIN: f64 = 8.0;

/// What choosing an item does.
#[derive(Clone)]
enum Act {
    Run(Callback<()>),
    /// Follows a link.
    Go(String),
}

/// One action of an [`ActionMenu`] (or a [`MenuList`]): a label, an optional icon, and what runs
/// when it is chosen.
#[derive(Clone)]
pub struct MenuItem {
    label: String,
    icon: Option<Icon>,
    danger: bool,
    disabled: bool,
    checked: Option<bool>,
    at_once: bool,
    act: Act,
}

impl MenuItem {
    /// An action named `label` that runs `on_select` when it is chosen (the menu is closed and
    /// the focus is back on the trigger by then). It may navigate and open a sheet: it runs after
    /// the menu has taken its history step back, a moment after the click.
    pub fn new(label: impl Into<String>, on_select: Callback<()>) -> MenuItem {
        MenuItem::with(label.into(), Act::Run(on_select))
    }

    /// An entry that goes to `href` (0.11.0): a real link (`a.menu-item`), so it can be opened
    /// in a new tab, and the app's router follows it as any other.
    pub fn link(label: impl Into<String>, href: impl Into<String>) -> MenuItem {
        MenuItem::with(label.into(), Act::Go(href.into()))
    }

    fn with(label: String, act: Act) -> MenuItem {
        MenuItem {
            label,
            icon: None,
            danger: false,
            disabled: false,
            checked: None,
            at_once: false,
            act,
        }
    }

    /// One choice of several (0.11.0): `menuitemradio` with `aria-checked` and a check mark on
    /// the chosen one. The app holds which one that is.
    pub fn checked(mut self, on: bool) -> MenuItem {
        self.checked = Some(on);
        self
    }

    /// The callback runs inside the click itself (0.11.0), for what a browser allows only there:
    /// writing to the clipboard, sharing, opening a file chooser or a new window. Such an action
    /// must not navigate and must not open a sheet: the menu's history step is still to be
    /// taken. A link item ignores it.
    pub fn at_once(mut self) -> MenuItem {
        self.at_once = true;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> MenuItem {
        self.icon = Some(icon);
        self
    }

    /// An action that deletes or cannot be undone: the danger colour (the label still says what it
    /// does).
    pub fn danger(mut self) -> MenuItem {
        self.danger = true;
        self
    }

    /// The action is not available now: the item is disabled and the arrow keys skip it.
    pub fn disabled(mut self, disabled: bool) -> MenuItem {
        self.disabled = disabled;
        self
    }
}

/// Where the menu stands against its trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuPlace {
    /// Below the trigger; above it when there is no room below.
    #[default]
    Below,
    /// Above the trigger; below it when there is no room above.
    Above,
}

/// Where the focus goes when the menu opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    First,
    Last,
}

/// The state of one menu, for a trigger of the app's own ([`use_menu`]): whether it is open, and
/// the ids that tie the trigger and the list together. `Copy`, so it goes into the closures of the
/// view freely.
#[derive(Clone, Copy)]
pub struct MenuControl {
    open: Signal<bool>,
    set_open: Callback<bool>,
    trigger_id: StoredValue<String>,
    list_id: StoredValue<String>,
    place: MenuPlace,
    start: StoredValue<Start>,
    flipped: RwSignal<bool>,
    placing: RwSignal<bool>,
    /// The menu as a layer of the history: it follows `open`, and back sets it to false.
    layer: RwSignal<bool>,
    /// A press outside is under way (its number; 0: none): the history step waits for it.
    held: StoredValue<u32>,
    /// A choice waits for the step: the items it came from are kept.
    pending: StoredValue<bool>,
    root: NodeRef<html::Div>,
}

/// A menu that the app controls: closed, with its own state.
///
/// Give the trigger `menu.trigger_id()` as its `id`, `menu.is_open()` as its `expanded` and
/// [`Haspopup::Menu`] as its `haspopup`, let its click call [`MenuControl::toggle`], and put the
/// trigger and a [`MenuList`] inside one [`MenuAnchor`].
pub fn use_menu() -> MenuControl {
    let open = RwSignal::new(false);
    MenuControl::from_parts(open.into(), Callback::new(move |on: bool| open.set(on)))
}

impl MenuControl {
    fn from_parts(open: Signal<bool>, set_open: Callback<bool>) -> MenuControl {
        MenuControl {
            open,
            set_open,
            trigger_id: StoredValue::new(uid("menu-trigger")),
            list_id: StoredValue::new(uid("menu")),
            place: MenuPlace::Below,
            start: StoredValue::new(Start::First),
            flipped: RwSignal::new(false),
            placing: RwSignal::new(false),
            layer: RwSignal::new(false),
            held: StoredValue::new(0),
            pending: StoredValue::new(false),
            root: NodeRef::new(),
        }
    }

    /// A menu whose open state the app owns: it follows `bind`'s value (the app closes it) and
    /// writes the person's opening and closing back into it.
    pub fn bound(bind: Bind<bool>) -> MenuControl {
        MenuControl::from_parts(bind.value, bind.set)
    }

    /// Opens above the trigger when there is room (below the default).
    pub fn place(mut self, place: MenuPlace) -> MenuControl {
        self.place = place;
        self
    }

    /// Whether the menu is open: the trigger's `expanded`.
    pub fn is_open(&self) -> Signal<bool> {
        self.open
    }

    /// Opens the menu; the focus goes to its first item.
    pub fn open(&self) {
        self.start.set_value(Start::First);
        self.set_open.run(true);
    }

    /// Closes the menu without moving the focus.
    pub fn close(&self) {
        self.set_open.run(false);
    }

    /// Opens it when it is closed and closes it when it is open: the trigger's click.
    pub fn toggle(&self) {
        if self.open.get_untracked() {
            self.close();
        } else {
            self.open();
        }
    }

    /// The `id` the trigger must have (the list is named by it).
    pub fn trigger_id(&self) -> String {
        self.trigger_id.get_value()
    }

    /// The `id` of the list.
    pub fn list_id(&self) -> String {
        self.list_id.get_value()
    }

    /// Closes the menu and puts the focus back on the trigger.
    fn close_to_trigger(&self) {
        self.close();
        focus_id(&self.trigger_id());
    }

    /// Whether the focus is inside the frame (the trigger or the list).
    fn focus_inside(&self) -> bool {
        match (active_element(), self.root.get_untracked()) {
            (Some(active), Some(root)) => root.contains(Some(&active)),
            _ => false,
        }
    }
}

/// The enabled items of the list with `list_id`, in order.
fn enabled_items(list_id: &str) -> Vec<web_sys::HtmlElement> {
    let Some(list) = element_by_id(list_id) else {
        return Vec::new();
    };
    let Ok(found) =
        list.query_selector_all("[role^=menuitem]:not(:disabled):not([aria-disabled='true'])")
    else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|i| found.get(i))
        .filter_map(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
        .collect()
}

/// The index of the item a key leads to, in a list of `len` enabled items where the focus is on
/// `current` (`None`: on the trigger or nowhere). ArrowDown and ArrowUp wrap; from nowhere they
/// start at the first and the last item; Home and End go to the ends; any other key leads nowhere.
pub(crate) fn menu_target(key: &str, current: Option<usize>, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    // A menu is a column: the sideways arrows are not its keys.
    if !matches!(key, "ArrowDown" | "ArrowUp" | "Home" | "End") {
        return None;
    }
    match (key, current) {
        ("ArrowDown", None) => Some(0),
        ("ArrowUp", None) => Some(len - 1),
        (_, Some(at)) => roving_target(key, at, len, true),
        (_, None) => roving_target(key, 0, len, true),
    }
}

/// Puts the focus on the first or the last enabled item of the list.
fn focus_start(list_id: &str, start: Start) {
    let items = enabled_items(list_id);
    let item = match start {
        Start::First => items.first(),
        Start::Last => items.last(),
    };
    if let Some(item) = item {
        let _ = item.focus();
    }
}

/// Whether `ev`'s target is `id` or sits inside it.
fn target_in(ev: &web_sys::Event, id: &str) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .and_then(|el| el.closest(&format!("[id='{id}']")).ok().flatten())
        .is_some()
}

/// How long after its pointer is up the click of a press may still come.
const CLICK_MS: u64 = 250;
/// A press that is still down after this long no longer holds the step back.
const PRESS_MS: u64 = 1500;

/// A press outside an open menu began.
fn hold_press(menu: MenuControl, presses: &StoredValue<u32>) {
    let press = presses.get_value().wrapping_add(1).max(1);
    presses.set_value(press);
    menu.held.set_value(press);
    after(PRESS_MS, move || release_press(menu, press));
}

/// The press `press` led to no click: the menu's history step is taken now.
fn release_press(menu: MenuControl, press: u32) {
    if menu.held.try_get_value() == Some(press) {
        menu.held.set_value(0);
        if menu.open.try_get_untracked() == Some(false) {
            menu.layer.try_set(false);
        }
    }
}

/// The click of a press outside: stopped here and given again, to the same element, once the
/// menu's history step is taken, so that a link or a button that opens a sheet lands where it
/// should.
fn after_the_step(menu: MenuControl, ev: web_sys::Event) {
    let Ok(click) = ev.dyn_into::<web_sys::MouseEvent>() else {
        return;
    };
    // A new tab or window does not move this page: nothing to hold.
    let plain = click.button() == 0
        && !(click.ctrl_key() || click.meta_key() || click.shift_key() || click.alt_key());
    let target = click.target();
    let again = web_sys::MouseEventInit::new();
    again.set_bubbles(true);
    again.set_cancelable(true);
    again.set_composed(true);
    again.set_client_x(click.client_x());
    again.set_client_y(click.client_y());
    again.set_detail(click.detail());
    let again = web_sys::MouseEvent::new_with_mouse_event_init_dict("click", &again);
    let (true, Some(target), Ok(again)) = (plain, target, again) else {
        menu.layer.set(false);
        return;
    };
    click.prevent_default();
    click.stop_immediate_propagation();
    close_then(menu.layer, move || {
        let _ = target.dispatch_event(&again);
    });
}

/// Follows a menu's link after the step, by a link to the same address that stands in the menu
/// for the click: the router hears it as any other.
fn follow(menu: MenuControl, to: &str) {
    let (Some(root), Some(document)) =
        (menu.root.try_get_untracked().flatten(), document_of_page())
    else {
        return;
    };
    let Some(link) = document
        .create_element("a")
        .ok()
        .and_then(|a| a.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    let _ = link.set_attribute("href", to);
    if root.append_child(&link).is_ok() {
        link.click();
        link.remove();
    }
}

/// The frame of a menu: `div.menu` that holds the trigger and the [`MenuList`], takes the arrow
/// keys of the trigger, closes the menu on Escape and on a press outside, and puts the list where
/// it fits. Needed only with [`use_menu`]; [`ActionMenu`] has one inside.
#[component]
pub fn MenuAnchor(
    menu: MenuControl,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let listeners = StoredValue::new_local(Vec::<WindowListenerHandle>::new());
    let remove_listeners = move || {
        for handle in listeners
            .try_update_value(std::mem::take)
            .unwrap_or_default()
        {
            handle.remove();
        }
    };

    // Where the list stands: measured in the place the stylesheet gives it, at the shift 0, then
    // flipped and moved into the viewport.
    let measure = move || {
        let (Some(list), Some(root)) = (element_by_id(&menu.list_id()), root_element()) else {
            menu.placing.try_set(false);
            return;
        };
        let style = web_sys::HtmlElement::style(&list);
        let _ = style.remove_property("--menu-x");
        let viewport_w = f64::from(root.client_width());
        let viewport_h = f64::from(root.client_height());
        let rect = list.get_bounding_client_rect();
        // `Above` is the flipped form of the stylesheet's own below.
        let flip = match menu.place {
            MenuPlace::Below => must_flip(
                super::tooltip::TipPlace::Below,
                rect.top(),
                rect.bottom(),
                viewport_h,
                MARGIN,
            ),
            MenuPlace::Above => must_flip(
                super::tooltip::TipPlace::Above,
                rect.top(),
                rect.bottom(),
                viewport_h,
                MARGIN,
            ),
        };
        if flip {
            // Only when the other side has room: otherwise the list stays and scrolls inside.
            let trigger_top = element_by_id(&menu.trigger_id())
                .map(|t| t.get_bounding_client_rect().top())
                .unwrap_or(0.0);
            let trigger_bottom = element_by_id(&menu.trigger_id())
                .map(|t| t.get_bounding_client_rect().bottom())
                .unwrap_or(0.0);
            let height = rect.height();
            let room_other = match menu.place {
                MenuPlace::Below => trigger_top - MARGIN,
                MenuPlace::Above => viewport_h - MARGIN - trigger_bottom,
            };
            if room_other >= height {
                menu.flipped.try_set(true);
            }
        }
        let shift = shift_into_view(rect.left(), rect.right(), viewport_w, MARGIN);
        if shift != 0.0 {
            let _ = style.set_property("--menu-x", &format!("{shift}px"));
        }
        menu.placing.try_set(false);
    };

    // The presses outside, counted: a late timer must not let a newer one go.
    let presses = StoredValue::new(0_u32);
    // The click of such a press, held back until the menu's history step is taken.
    capture("click", move |ev| {
        if menu.held.try_get_value().is_none_or(|held| held == 0) {
            return;
        }
        menu.held.set_value(0);
        after_the_step(menu, ev);
    });
    // A press that ends without a click (a scroll, a drag away): the step is taken.
    for end in ["pointerup", "pointercancel"] {
        capture(end, move |_| {
            if let Some(press) = menu.held.try_get_value().filter(|held| *held != 0) {
                // The click of a tap comes a moment after its pointer is up.
                after(CLICK_MS, move || release_press(menu, press));
            }
        });
    }

    Effect::new(move |previous: Option<bool>| {
        let now = menu.open.get();
        if previous != Some(now) {
            remove_listeners();
            if now {
                menu.held.set_value(0);
                menu.flipped.set(false);
                menu.placing.set(true);
                after(0, move || {
                    measure();
                    focus_start(&menu.list_id(), menu.start.get_value());
                });
                let on_key = window_event_listener(ev::keydown, move |ev| {
                    if ev.key() == "Escape" && menu.open.get_untracked() {
                        // Only the menu: not the sheet or the field the focus is in.
                        ev.prevent_default();
                        ev.stop_propagation();
                        if menu.focus_inside() {
                            menu.close_to_trigger();
                        } else {
                            menu.close();
                        }
                    }
                });
                let on_press = window_event_listener(ev::pointerdown, move |ev| {
                    let inside = ev
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                        .zip(menu.root.get_untracked())
                        .is_some_and(|(target, root)| root.contains(Some(&target)));
                    if !inside {
                        // What was pressed may navigate or open a sheet: a step back at the
                        // same moment would undo that, so the step waits for the press.
                        hold_press(menu, &presses);
                        // The press itself moves the focus to what was pressed.
                        menu.close();
                    }
                });
                listeners.update_value(|l| {
                    l.push(on_key);
                    l.push(on_press);
                });
            }
        }
        now
    });
    on_cleanup(remove_listeners);

    // The phone's back closes the menu and stays on the page.
    back_closes(menu.layer);
    // The page scrolls on beside an open menu, and the step back would put it where it was when
    // the menu opened. So the page's history entry is told to leave the scrolling alone until
    // that step (`true`: this menu told it).
    let kept = StoredValue::new(false);
    Effect::new(move |_| {
        let open = menu.open.get();
        if menu.layer.get_untracked() != open {
            if !open && menu.held.get_value() != 0 {
                return;
            }
            if open && swap_restoration("auto", "manual") {
                kept.set_value(true);
            }
            menu.layer.set(open);
        }
    });
    let give_back = move || {
        if kept.try_update_value(std::mem::take) == Some(true) {
            swap_restoration("manual", "auto");
        }
    };
    // Not on the host, which has no window to listen at.
    if in_browser() {
        let on_step = window_event_listener(ev::popstate, move |_| give_back());
        on_cleanup(move || {
            on_step.remove();
            give_back();
        });
    }
    Effect::new(move |was_up: Option<bool>| {
        let up = menu.layer.get();
        if was_up == Some(true) && !up && menu.open.get_untracked() {
            if menu.focus_inside() {
                menu.close_to_trigger();
            } else {
                menu.close();
            }
        }
        up
    });

    // The focus going to something outside the frame closes the menu. Not to nothing (the
    // window lost the focus) and not to an element around the frame (a browser that gives a
    // pressed button no focus gives it to the sheet around the menu).
    let on_focus_out = move |ev: ev::FocusEvent| {
        // A browser also sends this for a focused item that is being taken out of the page,
        // when the menu is already gone.
        if menu.open.try_get_untracked() != Some(true) {
            return;
        }
        let next = ev
            .related_target()
            .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        if let (Some(next), Some(root)) = (next, menu.root.try_get_untracked().flatten())
            && !root.contains(Some(&next))
            && !next.contains(Some(&root))
        {
            menu.close();
        }
    };

    let on_key = move |ev: ev::KeyboardEvent| {
        let key = ev.key();
        let on_trigger = target_in(&ev, &menu.trigger_id());
        if on_trigger {
            // ArrowDown and ArrowUp open it from the trigger, Enter and Space are the click.
            let start = match key.as_str() {
                "ArrowDown" => Start::First,
                "ArrowUp" => Start::Last,
                _ => return,
            };
            ev.prevent_default();
            if element_by_id(&menu.trigger_id()).is_some_and(|trigger| is_off(&trigger)) {
                return;
            }
            if menu.open.get_untracked() {
                focus_start(&menu.list_id(), start);
            } else {
                menu.start.set_value(start);
                menu.set_open.run(true);
            }
            return;
        }
        if !target_in(&ev, &menu.list_id()) || !menu.open.get_untracked() {
            return;
        }
        if key == "Tab" {
            // The menu closes and the focus moves on from the trigger.
            menu.close_to_trigger();
            return;
        }
        if key == " "
            && let Some(link) = active_element().filter(|el| el.tag_name() == "A")
        {
            // Space chooses a menu item; a link would only scroll.
            ev.prevent_default();
            if let Ok(link) = link.dyn_into::<web_sys::HtmlElement>() {
                link.click();
            }
            return;
        }
        let items = enabled_items(&menu.list_id());
        let current =
            active_element().and_then(|active| items.iter().position(|item| **item == active));
        if let Some(index) = menu_target(&key, current, items.len()) {
            ev.prevent_default();
            let _ = items[index].focus();
        }
    };

    view! {
        <div
            node_ref=menu.root
            class=class_attr("menu", class)
            on:keydown=on_key
            on:focusout=on_focus_out
        >
            {children()}
        </div>
    }
}

/// The popup of a menu: `div.menu-list[role=menu]`, hidden while closed, with one item per action.
/// It must stand inside the [`MenuAnchor`] of the same [`MenuControl`].
#[component]
pub fn MenuList(menu: MenuControl, #[prop(into)] items: Signal<Vec<MenuItem>>) -> impl IntoView {
    let class = move || {
        let mut own = String::from("menu-list");
        if (menu.place == MenuPlace::Above) != menu.flipped.get() {
            own.push_str(" above");
        }
        if menu.open.get() && menu.placing.get() {
            own.push_str(" placing");
        }
        own
    };
    // What the items make (a callback above all) lives here, not in the render run: a list that
    // is drawn again while a choice waits for the history step must not take its callback away.
    let made = Owner::new();
    view! {
        <div
            class=class
            role="menu"
            id=menu.list_id()
            aria-labelledby=menu.trigger_id()
            hidden=move || !menu.open.get()
        >
            {move || {
                if !menu.pending.get_value() {
                    made.cleanup();
                }
                made.with(|| items.get())
                    .into_iter()
                    .map(|item| item_view(menu, item))
                    .collect_view()
            }}
        </div>
    }
}

/// One entry of the list.
fn item_view(menu: MenuControl, item: MenuItem) -> AnyView {
    let MenuItem {
        label,
        icon,
        danger,
        disabled,
        checked,
        at_once,
        act,
    } = item;
    let class = if danger {
        "menu-item danger"
    } else {
        "menu-item"
    };
    let role = if checked.is_some() {
        "menuitemradio"
    } else {
        "menuitem"
    };
    let checked_value = checked.map(|on| on.to_string());
    let inside = view! {
        {icon.map(draw)}
        <span>{label}</span>
        {checked
            .map(|on| {
                view! {
                    <span class="menu-check" aria-hidden="true">
                        {on.then(|| draw(Icon::Check))}
                    </span>
                }
            })}
    };
    match act {
        Act::Run(on_select) => view! {
            <button
                class=class
                type="button"
                role=role
                aria-checked=checked_value
                tabindex="-1"
                disabled=disabled
                on:click=move |_| {
                    menu.close_to_trigger();
                    if at_once {
                        on_select.run(());
                    } else {
                        menu.pending.set_value(true);
                        close_then(
                            menu.layer,
                            move || {
                                on_select.try_run(());
                                menu.pending.try_set_value(false);
                            },
                        );
                    }
                }
            >
                {inside}
            </button>
        }
        .into_any(),
        Act::Go(_) if disabled => view! {
            <span class=class role=role aria-checked=checked_value aria-disabled="true">
                {inside}
            </span>
        }
        .into_any(),
        Act::Go(href) => view! {
            <a
                class=class
                role=role
                aria-checked=checked_value
                tabindex="-1"
                href=href
                // On the element itself: a router listens on the window and would follow
                // the link before the menu has stepped back.
                on:click:capture=move |ev: ev::MouseEvent| {
                    // A new tab or window: the browser's own business.
                    if ev.button() != 0 || ev.ctrl_key() || ev.meta_key() || ev.shift_key()
                        || ev.alt_key()
                    {
                        menu.close();
                        return;
                    }
                    ev.prevent_default();
                    // The address as it was chosen.
                    let to = ev
                        .current_target()
                        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                        .and_then(|link| link.get_attribute("href"));
                    menu.close_to_trigger();
                    close_then(
                        menu.layer,
                        move || {
                            if let Some(to) = to {
                                follow(menu, &to);
                            }
                        },
                    );
                }
            >
                {inside}
            </a>
        }
        .into_any(),
    }
}

/// A popup menu of actions behind an icon button (a "more" menu of a row, an item or a page).
///
/// `trigger_label` names the trigger (its `aria-label` and tooltip); name what the menu is for
/// ("More actions for Tomato soup") when several menus stand on one page. Without it the built-in
/// "More actions" is used. `open` lets the app hold the state (close it after a save); without it
/// the menu keeps its own.
#[component]
pub fn ActionMenu(
    /// The trigger's accessible name and tooltip; "More actions" by default.
    #[prop(optional, into)]
    trigger_label: MaybeProp<String>,
    /// The trigger's drawing: three dots, upright, by default.
    #[prop(optional, into)]
    icon: MaybeProp<Icon>,
    /// The actions, in order.
    #[prop(into)]
    items: Signal<Vec<MenuItem>>,
    /// The open state, when the app wants to hold it.
    #[prop(optional, into)]
    open: Option<Bind<bool>>,
    /// Below the trigger (the default) or above it; either flips when there is no room.
    #[prop(optional)]
    place: MenuPlace,
    /// The trigger is off: it opens nothing.
    #[prop(optional, into)]
    disabled: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let menu = match open {
        Some(bind) => MenuControl::bound(bind),
        None => use_menu(),
    }
    .place(place);
    let name = text_or(trigger_label, |t| t.widgets.more_actions);
    let icon = Signal::derive(move || icon.get().or(Some(Icon::DotsVertical)));
    view! {
        <MenuAnchor menu class>
            <IconButton
                icon
                label=name
                id=menu.trigger_id()
                class="menu-trigger"
                haspopup=Haspopup::Menu
                expanded=menu.is_open()
                disabled
                on_click=Callback::new(move |()| menu.toggle())
            />
            <MenuList menu items />
        </MenuAnchor>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_start_at_the_ends_from_the_trigger_and_wrap_in_the_list() {
        assert_eq!(menu_target("ArrowDown", None, 3), Some(0));
        assert_eq!(menu_target("ArrowUp", None, 3), Some(2));
        assert_eq!(menu_target("ArrowDown", Some(0), 3), Some(1));
        assert_eq!(menu_target("ArrowDown", Some(2), 3), Some(0), "wraps");
        assert_eq!(menu_target("ArrowUp", Some(0), 3), Some(2), "wraps");
    }

    #[test]
    fn home_and_end_go_to_the_ends_and_other_keys_nowhere() {
        assert_eq!(menu_target("Home", Some(2), 3), Some(0));
        assert_eq!(menu_target("End", Some(0), 3), Some(2));
        assert_eq!(menu_target("Home", None, 3), Some(0));
        assert_eq!(menu_target("End", None, 3), Some(2));
        assert_eq!(menu_target("a", Some(1), 3), None);
        assert_eq!(menu_target("Enter", Some(1), 3), None);
        assert_eq!(menu_target("ArrowRight", Some(1), 3), None);
        assert_eq!(menu_target("a", None, 3), None);
    }

    #[test]
    fn an_empty_menu_leads_nowhere() {
        assert_eq!(menu_target("ArrowDown", None, 0), None);
        assert_eq!(menu_target("Home", Some(0), 0), None);
    }

    #[test]
    fn a_menu_item_keeps_what_it_is_given() {
        let item = MenuItem::new("Delete", Callback::new(|()| {}))
            .icon(Icon::Trash)
            .danger()
            .disabled(true);
        assert_eq!(item.label, "Delete");
        assert_eq!(item.icon, Some(Icon::Trash));
        assert!(item.danger && item.disabled);
        assert!(item.checked.is_none() && !item.at_once);
    }

    #[test]
    fn a_link_a_choice_and_an_action_at_once_are_said_so() {
        let link = MenuItem::link("Recipes", "/recipes").checked(true);
        assert!(matches!(&link.act, Act::Go(href) if href == "/recipes"));
        assert_eq!(link.checked, Some(true));
        assert!(
            MenuItem::new("Copy", Callback::new(|()| {}))
                .at_once()
                .at_once
        );
    }

    #[test]
    fn the_host_is_no_browser_for_the_menu() {
        assert!(!crate::util::in_browser());
        assert!(enabled_items("menu-1").is_empty());
    }
}
