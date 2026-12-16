//! Chips: checkbox, radio, link and removable chips, and plain (static) chips.
//!
//! Markup: docs/markup-contract.md, section 2 (the chips). Every kind is a group of pills
//! (`.chips` > `.chip`):
//!
//! - [`CheckChips`] (several of a few, a filter) and [`RadioChips`] (one of a few) are a
//!   `fieldset` of `label.chip > input.chip-input + span`. The native inputs give the keyboard
//!   (Space; the arrow keys in a radio group); the look comes from `:checked` and
//!   `:focus-visible` on the input. From 0.5.0 the legend may show (`show_label`), and each
//!   option may be disabled (`option_disabled`: the input's `disabled`), carry a class of the
//!   app on its `label.chip` (`option_class`) and a tooltip (`option_title`: the input's `title`,
//!   which a screen reader reads as the chip's description).
//!   0.8.0: `option_icon` puts an icon before an option's text, and `icons_only` shows only the
//!   icons: `label.chip.icon-only` > `input.chip-input` + icon + `span.sr-only` (the name), the
//!   input's `title` the tooltip (a 44 px square toggle that is filled when on).
//! - [`LinkChips`] is a `nav` of links, the current one `aria-current="page"`.
//! - [`RemovableChips`] is a list; each chip has an x. After a removal the focus goes to the next
//!   chip's x, else the previous one's, else to an element the app names.
//! - [`Chips`] only shows its chips (tags).

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::common::{class_attr, focus_soon, join_class};
use crate::form::Bind;
use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::util::uid;

/// What a choosing chip's options say about themselves beyond their text (0.5.0): whether one is
/// disabled, the app's class on its `label.chip` and its tooltip. Each is asked per value, inside
/// the view, so a signal the callback reads makes it follow.
struct OptionLook<T: 'static> {
    disabled: Option<Callback<T, bool>>,
    class: Option<Callback<T, String>>,
    title: Option<Callback<T, String>>,
}

// By hand: a derive would ask `T: Copy`, and a `Callback` is `Copy` for every `T`.
impl<T: 'static> Clone for OptionLook<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for OptionLook<T> {}

impl<T: Clone + Send + Sync + 'static> OptionLook<T> {
    fn disabled(self, value: T) -> impl Fn() -> bool + Send + Sync + 'static {
        move || self.disabled.is_some_and(|f| f.run(value.clone()))
    }

    fn class(self, value: T, base: &'static str) -> impl Fn() -> String + Send + Sync + 'static {
        move || join_class(base, self.class.map(|f| f.run(value.clone())))
    }

    fn title(self, value: T) -> impl Fn() -> Option<String> + Send + Sync + 'static {
        move || {
            self.title
                .map(|f| f.run(value.clone()))
                .filter(|t| !t.trim().is_empty())
        }
    }
}

/// The class of a chip group's legend: hidden for a screen reader only, unless it shows.
fn legend_class(show_label: bool) -> Option<&'static str> {
    (!show_label).then_some("sr-only")
}

/// `list` with `value` in it (`on`) or without it. The order of the others is kept, and a value
/// is never in the list twice.
pub fn toggled<T: Clone + PartialEq>(list: &[T], value: &T, on: bool) -> Vec<T> {
    let mut next: Vec<T> = list.iter().filter(|v| *v != value).cloned().collect();
    if on {
        match list.iter().position(|v| v == value) {
            Some(at) => next.insert(at.min(next.len()), value.clone()),
            None => next.push(value.clone()),
        }
    }
    next
}

/// The classes of a plain chip: `chip`, and `highlighted` when its text is in the highlighted set.
pub(crate) fn plain_chip_class(highlighted: bool) -> &'static str {
    if highlighted {
        "chip highlighted"
    } else {
        "chip"
    }
}

/// Plain chips that only show their texts (tags). They do nothing when tapped; use the other
/// kinds for a choice, a link or a removal.
///
/// 0.7.0: `highlighted` names the items (by their text) that stand out from the rest, so one
/// list holds two kinds ("primary" and "secondary" muscles). A highlighted chip has a heavier
/// border and, for a screen reader, one more word after its text (`highlight_label`; the
/// built-in "highlighted" / "hervorgehoben" without it): the look never says it alone.
///
/// ```ignore
/// <Chips items=vec!["Basil".to_string(), "Thyme".to_string()] />
/// <Chips items=muscles highlighted=primary highlight_label="primary" />
/// ```
#[component]
pub fn Chips(
    #[prop(into)] items: Signal<Vec<String>>,
    /// Names the list for a screen reader ("Tags"); none by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The items that stand out (0.7.0), by their text; an item that is not in `items` is
    /// ignored.
    #[prop(optional, into)]
    highlighted: Signal<Vec<String>>,
    /// The word a screen reader reads after a highlighted chip's text (0.7.0): "primary". The
    /// built-in word without it.
    #[prop(optional, into)]
    highlight_label: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let word = text_or(highlight_label, |t| t.widgets.highlighted);
    view! {
        <ul class=class_attr("chips", class) aria-label=move || label.get()>
            {move || {
                let marked = highlighted.get();
                items
                    .get()
                    .into_iter()
                    .map(|item| {
                        let on = marked.contains(&item);
                        view! {
                            <li class=plain_chip_class(on)>
                                {item}
                                {on.then(|| view! { <span class="sr-only">{move || format!(" {}", word.get())}</span> })}
                            </li>
                        }
                    })
                    .collect_view()
            }}
        </ul>
    }
}

/// Several of a few, as checkboxes: a filter. `bind` holds the values that are on.
///
/// ```ignore
/// <CheckChips label="Diet" name="diet" bind=diets
///     options=vec![("veg".to_string(), "Vegetarian".to_string()), ("quick".into(), "Quick".into())] />
/// <CheckChips label="Powders" show_label=true bind=on options=powders
///     option_disabled=Callback::new(move |key: String| locked.with(|l| l.contains(&key)))
///     option_title=Callback::new(move |key: String| describe(&key)) />
/// ```
#[component]
pub fn CheckChips<T>(
    /// Names the group (its legend: for a screen reader only, unless `show_label`).
    #[prop(into)]
    label: Signal<String>,
    /// The values and their texts, in order.
    #[prop(into)]
    options: Signal<Vec<(T, String)>>,
    #[prop(into)] bind: Bind<Vec<T>>,
    /// The inputs' `name`, when the chips sit in a form that is posted.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// The legend shows above the chips, as a field's label (0.5.0).
    #[prop(optional)]
    show_label: bool,
    /// Whether an option is disabled (0.5.0): it keeps its state and cannot be switched.
    #[prop(optional)]
    option_disabled: Option<Callback<T, bool>>,
    /// The app's class on an option's `label.chip` (0.5.0), to mark it ("off here"); an empty
    /// text adds none.
    #[prop(optional)]
    option_class: Option<Callback<T, String>>,
    /// An option's tooltip (0.5.0), also its description for a screen reader; an empty text
    /// gives none.
    #[prop(optional)]
    option_title: Option<Callback<T, String>>,
    /// An icon before an option's text (0.8.0), asked per value inside the view, so a signal the
    /// callback reads makes it follow. Decorative: the text still names the chip.
    #[prop(optional)]
    option_icon: Option<Callback<T, Icon>>,
    /// Only the icons show (0.8.0): the text is hidden from the eye but stays the chip's
    /// accessible name and, without an `option_title`, its tooltip. The chips are 44 px squares,
    /// and an option that is on is also filled, not only coloured. Give every option an icon.
    #[prop(optional)]
    icons_only: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + Send + Sync + 'static,
{
    let look = OptionLook {
        disabled: option_disabled,
        class: option_class,
        title: option_title,
    };
    let base = if icons_only { "chip icon-only" } else { "chip" };
    view! {
        <fieldset class=class_attr("chips", class) disabled=move || disabled.get()>
            <legend class=legend_class(show_label)>{move || label.get()}</legend>
            <For
                each=move || options.get()
                key=|(value, text)| (value.to_string(), text.clone())
                children=move |(value, text)| {
                    let mine = value.clone();
                    let on = move || bind.value.with(|list| list.contains(&mine));
                    let shown = on.clone();
                    let locked = look.disabled(value.clone());
                    let chip_class = look.class(value.clone(), base);
                    let own_title = look.title(value.clone());
                    // An icon-only chip always has a tooltip: its text.
                    let title = {
                        let text = text.clone();
                        move || own_title().or_else(|| icons_only.then(|| text.clone()))
                    };
                    let lead = option_icon
                        .map(|pick| {
                            let mine = value.clone();
                            move || icon(pick.run(mine.clone()))
                        });
                    let sent = value.to_string();
                    let word = if icons_only {
                        view! { <span class="sr-only">{text}</span> }.into_any()
                    } else {
                        view! { <span>{text}</span> }.into_any()
                    };
                    view! {
                        <label class=chip_class>
                            <input
                                class="chip-input"
                                type="checkbox"
                                name=move || name.get()
                                value=sent
                                title=title
                                disabled=locked
                                checked=shown
                                prop:checked=on
                                on:change=move |ev| {
                                    let now = bind.value.get_untracked();
                                    bind.set.run(toggled(&now, &value, event_target_checked(&ev)));
                                }
                            />
                            {lead}
                            {word}
                        </label>
                    }
                }
            />
        </fieldset>
    }
}

/// One of a few, as radio buttons. The arrow keys move the choice (the browser's own radio
/// group, which skips a disabled option), Tab leaves the group.
///
/// ```ignore
/// <RadioChips label="Sort" name="sort" bind=sort
///     options=vec![("new".to_string(), "Newest".to_string()), ("az".into(), "A to Z".into())] />
/// ```
#[component]
pub fn RadioChips<T>(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] options: Signal<Vec<(T, String)>>,
    #[prop(into)] bind: Bind<T>,
    /// The radio group's `name`; a generated one without it (the group needs one to move with
    /// the arrow keys).
    #[prop(optional, into)]
    name: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// The legend shows above the chips, as a field's label (0.5.0).
    #[prop(optional)]
    show_label: bool,
    /// Whether an option is disabled (0.5.0).
    #[prop(optional)]
    option_disabled: Option<Callback<T, bool>>,
    /// The app's class on an option's `label.chip` (0.5.0).
    #[prop(optional)]
    option_class: Option<Callback<T, String>>,
    /// An option's tooltip and description (0.5.0).
    #[prop(optional)]
    option_title: Option<Callback<T, String>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + Send + Sync + 'static,
{
    let group = name.get_untracked().unwrap_or_else(|| uid("chips"));
    let look = OptionLook {
        disabled: option_disabled,
        class: option_class,
        title: option_title,
    };
    view! {
        <fieldset class=class_attr("chips", class) disabled=move || disabled.get()>
            <legend class=legend_class(show_label)>{move || label.get()}</legend>
            <For
                each=move || options.get()
                key=|(value, text)| (value.to_string(), text.clone())
                children=move |(value, text)| {
                    let mine = value.clone();
                    let on = move || bind.value.with(|current| *current == mine);
                    let shown = on.clone();
                    let group = group.clone();
                    let locked = look.disabled(value.clone());
                    let chip_class = look.class(value.clone(), "chip");
                    let title = look.title(value.clone());
                    let sent = value.to_string();
                    view! {
                        <label class=chip_class>
                            <input
                                class="chip-input"
                                type="radio"
                                name=group
                                value=sent
                                title=title
                                disabled=locked
                                checked=shown
                                prop:checked=on
                                on:change=move |ev| {
                                    if event_target_checked(&ev) {
                                        bind.set.run(value.clone());
                                    }
                                }
                            />
                            <span>{text}</span>
                        </label>
                    }
                }
            />
        </fieldset>
    }
}

/// Links as chips, for choosing a page (a category). The one whose `href` is `current` carries
/// `aria-current="page"`.
///
/// ```ignore
/// <LinkChips label="Categories" current="/c/soup"
///     items=vec![("/c/soup".to_string(), "Soup".to_string()), ("/c/bread".into(), "Bread".into())] />
/// ```
#[component]
pub fn LinkChips(
    /// Names the navigation for a screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Each link's `href` and text.
    #[prop(into)]
    items: Signal<Vec<(String, String)>>,
    /// The `href` of the current page's chip.
    #[prop(optional, into)]
    current: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <nav class=class_attr("chips", class) aria-label=move || label.get()>
            {move || {
                items
                    .get()
                    .into_iter()
                    .map(|(href, text)| {
                        let at = href.clone();
                        view! {
                            <a
                                class="chip"
                                href=href
                                aria-current=move || {
                                    (current.get().as_deref() == Some(at.as_str())).then_some("page")
                                }
                            >
                                {text}
                            </a>
                        }
                    })
                    .collect_view()
            }}
        </nav>
    }
}

/// Where the focus goes when the chip the click came from is gone: the x of the chip after it,
/// else the x of the chip before it.
fn neighbour_remove_button(ev: &web_sys::MouseEvent) -> Option<web_sys::HtmlElement> {
    let button = ev.target()?.dyn_into::<web_sys::Element>().ok()?;
    let chip = button.closest("li").ok().flatten()?;
    let neighbour = chip
        .next_element_sibling()
        .or_else(|| chip.previous_element_sibling())?;
    neighbour
        .query_selector(".chip-remove")
        .ok()
        .flatten()?
        .dyn_into::<web_sys::HtmlElement>()
        .ok()
}

/// Focuses the element with `id`, if there is one.
fn focus_id(id: &str) {
    if let Some(element) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        focus_soon(element);
    }
}

/// Chips with an x, for a list the person edits (ingredients, tags). The x is named "Remove
/// <text>". After a removal the focus goes to the next chip's x, else the previous one's; with no
/// chip left it goes to the element `empty_focus` names, so the focus is never lost.
///
/// ```ignore
/// <RemovableChips items=herbs on_remove=Callback::new(move |h| remove(h)) />
/// ```
#[component]
pub fn RemovableChips<T>(
    /// Each chip's value (what `on_remove` gets) and text.
    #[prop(into)]
    items: Signal<Vec<(T, String)>>,
    on_remove: Callback<T>,
    /// The x's name with `{item}` where the chip's text goes ("Remove {item}").
    #[prop(optional, into)]
    remove_label: MaybeProp<String>,
    /// Names the list for a screen reader.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The `id` of the element that gets the focus when the last chip is removed.
    #[prop(optional, into)]
    empty_focus: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + Send + Sync + 'static,
{
    let template = text_or(remove_label, |t| t.widgets.remove_item);
    view! {
        <ul class=class_attr("chips", class) aria-label=move || label.get()>
            <For
                each=move || items.get()
                key=|(value, text)| (value.to_string(), text.clone())
                children=move |(value, shown)| {
                    let name = shown.clone();
                    let name_label = {
                        let name = name.clone();
                        move || aba_core::fill(&template.get(), &[("item", &name)])
                    };
                    let title = name_label.clone();
                    view! {
                        <li class="chip removable">
                            <span>{shown}</span>
                            <button
                                class="chip-remove"
                                type="button"
                                aria-label=name_label
                                title=title
                                on:click=move |ev: web_sys::MouseEvent| {
                                    let next = neighbour_remove_button(&ev);
                                    on_remove.run(value.clone());
                                    match next {
                                        Some(button) => focus_soon(button),
                                        None => {
                                            if let Some(id) = empty_focus.get_untracked() {
                                                focus_id(&id);
                                            }
                                        }
                                    }
                                }
                            >
                                {icon(Icon::Close)}
                            </button>
                        </li>
                    }
                }
            />
        </ul>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_added_once_and_removed() {
        assert_eq!(toggled(&[1, 3], &2, true), vec![1, 3, 2]);
        assert_eq!(toggled(&[1, 2, 3], &2, true), vec![1, 2, 3]);
        assert_eq!(toggled(&[1, 2, 3], &2, false), vec![1, 3]);
        assert_eq!(toggled(&[1, 3], &2, false), vec![1, 3]);
        assert_eq!(toggled::<i32>(&[], &2, true), vec![2]);
    }

    #[test]
    fn a_value_that_was_in_the_list_keeps_its_place() {
        assert_eq!(toggled(&["b", "a", "c"], &"a", true), vec!["b", "a", "c"]);
    }

    #[test]
    fn a_highlighted_plain_chip_has_a_second_class() {
        assert_eq!(plain_chip_class(false), "chip");
        assert_eq!(plain_chip_class(true), "chip highlighted");
    }

    #[test]
    fn the_legend_is_hidden_unless_it_shows() {
        assert_eq!(legend_class(false), Some("sr-only"));
        assert_eq!(legend_class(true), None);
    }

    #[test]
    fn an_option_without_callbacks_is_a_plain_chip() {
        let owner = Owner::new();
        owner.with(|| {
            let none: OptionLook<String> = OptionLook {
                disabled: None,
                class: None,
                title: None,
            };
            assert!(!none.disabled("a".into())());
            assert_eq!(none.class("a".into(), "chip")(), "chip");
            assert_eq!(none.title("a".into())(), None);
            let some = OptionLook {
                disabled: Some(Callback::new(|v: String| v == "a")),
                class: Some(Callback::new(|v: String| format!("is-{v}"))),
                title: Some(Callback::new(|v: String| {
                    if v == "a" {
                        "About a".into()
                    } else {
                        " ".into()
                    }
                })),
            };
            assert!(some.disabled("a".into())() && !some.disabled("b".into())());
            assert_eq!(some.class("a".into(), "chip")(), "chip is-a");
            assert_eq!(
                some.class("a".into(), "chip icon-only")(),
                "chip icon-only is-a"
            );
            assert_eq!(some.title("a".into())().as_deref(), Some("About a"));
            assert_eq!(some.title("b".into())(), None, "a blank title gives none");
        });
    }
}
