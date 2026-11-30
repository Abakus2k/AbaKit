//! Form fields: one frame ([`Field`]: label, help line, error line) around text, number, text
//! area and select controls, and a checkbox that can look like a switch.
//!
//! A field reads and writes its value through a [`Bind`]: a signal of the value and a callback
//! that sets it, so a field can edit one part of a bigger value (`bind`) as well as a plain
//! signal (an `RwSignal` converts by itself).
//!
//! Keyboards: prose fields keep the browser's suggestions and autocorrect; a field for a name,
//! an id or a filter ([`TextKind::Plain`]) switches autocomplete, autocorrect, autocapitalize
//! and spellcheck off.

use std::str::FromStr;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::util::uid;

/// A value a field shows and the way to change it.
pub struct Bind<T: Send + Sync + 'static = String> {
    pub value: Signal<T>,
    pub set: Callback<T>,
}

impl<T: Send + Sync + 'static> Clone for Bind<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for Bind<T> {}

impl<T: Clone + Send + Sync + 'static> From<RwSignal<T>> for Bind<T> {
    fn from(signal: RwSignal<T>) -> Self {
        Bind {
            value: signal.into(),
            set: Callback::new(move |v: T| signal.set(v)),
        }
    }
}

/// A lens into `signal`: `get` reads one part of the value, `set` writes it.
pub fn bind<S, T>(
    signal: RwSignal<S>,
    get: impl Fn(&S) -> T + Send + Sync + 'static,
    set: impl Fn(&mut S, T) + Send + Sync + 'static,
) -> Bind<T>
where
    S: Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    Bind {
        value: Signal::derive(move || signal.with(&get)),
        set: Callback::new(move |v: T| signal.update(|s| set(s, v))),
    }
}

/// What a text field is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextKind {
    /// Prose: the browser's suggestions and autocorrect.
    #[default]
    Prose,
    /// A name, an id, a filter: no autocomplete, autocorrect, autocapitalize or spellcheck.
    Plain,
}

/// The ids a field's control names in `aria-describedby`.
fn help_id(id: &str) -> String {
    format!("{id}-help")
}

fn error_id(id: &str) -> String {
    format!("{id}-error")
}

/// `aria-describedby` of a control: its help line and its error line, those that show.
fn described_by(id: &str, help: bool, error: bool) -> Option<String> {
    let ids: Vec<String> = [(help, help_id(id)), (error, error_id(id))]
        .into_iter()
        .filter_map(|(shown, id)| shown.then_some(id))
        .collect();
    (!ids.is_empty()).then(|| ids.join(" "))
}

/// Sets `autocorrect="off"` (Safari's; the view has no typed attribute for it) once the input
/// is mounted.
fn autocorrect_off_input(node: NodeRef<leptos::html::Input>) {
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            let _ = el.set_attribute("autocorrect", "off");
        }
    });
}

/// The same for a text area.
fn autocorrect_off_area(node: NodeRef<leptos::html::Textarea>) {
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            let _ = el.set_attribute("autocorrect", "off");
        }
    });
}

/// The frame of a field: the label (with a red star when required), the control (children),
/// a help line and an error line. The control carries `id`; the fields below build it for
/// their own control, an app uses it around a control of its own.
///
/// `required` shows the star and gives the fields' controls `aria-required="true"`, never the
/// native `required` attribute: the app checks the value and shows the problem in `error`, so a
/// form never gets the browser's own validation bubble or its invalid glow.
#[component]
pub fn Field(
    #[prop(into)] label: Signal<String>,
    /// The control's id (`uid("f")`).
    #[prop(into)]
    id: String,
    #[prop(optional, into)] help: MaybeProp<String>,
    /// The problem with the value; the line shows while there is one.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    #[prop(optional)] required: bool,
    children: Children,
) -> impl IntoView {
    let (help_id, error_id) = (help_id(&id), error_id(&id));
    view! {
        <div class="field-group">
            <label class="field" for=id>
                {move || label.get()}
                {required.then(|| view! { <span class="req" aria-hidden="true">" *"</span> })}
            </label>
            {children()}
            {move || help.get().map(|text| view! { <p id=help_id.clone() class="hint">{text}</p> })}
            {move || {
                error.get().map(|text| view! { <p id=error_id.clone() class="field-error">{text}</p> })
            }}
        </div>
    }
}

/// A one-line text field.
#[component]
pub fn TextField(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<String>,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(optional)] kind: TextKind,
    #[prop(optional)] required: bool,
) -> impl IntoView {
    let id = uid("f");
    let plain = kind == TextKind::Plain;
    let node = NodeRef::<leptos::html::Input>::new();
    if plain {
        autocorrect_off_input(node);
    }
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    view! {
        <Field label id=id.clone() help error required>
            <input
                node_ref=node
                id=id.clone()
                class="input"
                type="text"
                autocomplete=plain.then_some("off")
                autocapitalize=plain.then_some("none")
                spellcheck=plain.then_some("false")
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                placeholder=move || placeholder.get()
                prop:value=move || bind.value.get()
                on:input=move |ev| bind.set.run(event_target_value(&ev))
            />
        </Field>
    }
}

/// `text` with only what a number field takes: digits, and with `decimal` one separator (a
/// point or a comma, the first one typed). The app reads the text in its own way.
pub fn clean_number(text: &str, decimal: bool) -> String {
    let mut separator = false;
    text.chars()
        .filter(|c| {
            if c.is_ascii_digit() {
                true
            } else if decimal && (*c == '.' || *c == ',') && !separator {
                separator = true;
                true
            } else {
                false
            }
        })
        .collect()
}

/// A number as text with the number keyboard: digits only, with `decimal` one separator. The
/// text stays as typed (a half-typed "3," is kept); the app parses it.
#[component]
pub fn NumberField(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<String>,
    #[prop(optional)] decimal: bool,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(optional)] required: bool,
) -> impl IntoView {
    let id = uid("f");
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    view! {
        <Field label id=id.clone() help error required>
            <input
                id=id.clone()
                class="input"
                type="text"
                inputmode=if decimal { "decimal" } else { "numeric" }
                autocomplete="off"
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                placeholder=move || placeholder.get()
                prop:value=move || bind.value.get()
                on:input=move |ev| {
                    let typed = event_target_value(&ev);
                    let cleaned = clean_number(&typed, decimal);
                    if cleaned != typed
                        && let Some(input) = ev
                            .target()
                            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                    {
                        input.set_value(&cleaned);
                    }
                    bind.set.run(cleaned);
                }
            />
        </Field>
    }
}

/// A text area. `grow` makes it start at one line and grow with its text (where the browser
/// supports `field-sizing`; elsewhere it keeps `rows`).
#[component]
pub fn TextArea(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<String>,
    #[prop(default = 4)] rows: u32,
    #[prop(optional)] grow: bool,
    #[prop(optional)] kind: TextKind,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(optional)] required: bool,
) -> impl IntoView {
    let id = uid("f");
    let plain = kind == TextKind::Plain;
    let node = NodeRef::<leptos::html::Textarea>::new();
    if plain {
        autocorrect_off_area(node);
    }
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    view! {
        <Field label id=id.clone() help error required>
            <textarea
                node_ref=node
                id=id.clone()
                class="input"
                class:grow=grow
                rows=if grow { 1 } else { rows }
                autocomplete=plain.then_some("off")
                autocapitalize=plain.then_some("none")
                spellcheck=plain.then_some("false")
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                placeholder=move || placeholder.get()
                prop:value=move || bind.value.get()
                on:input=move |ev| bind.set.run(event_target_value(&ev))
            ></textarea>
        </Field>
    }
}

/// The options a select lists: `options`, with the current value in front when it is not among
/// them (a value is never dropped silently), each with its text.
pub fn select_options<T: Clone + PartialEq + ToString>(
    options: Vec<(T, String)>,
    current: Option<&T>,
) -> Vec<(T, String)> {
    let mut list = options;
    if let Some(v) = current.filter(|v| !list.iter().any(|(o, _)| o == *v)) {
        list.insert(0, ((*v).clone(), v.to_string()));
    }
    list
}

/// A select over values of any type that writes itself as text and reads back from it (ids,
/// keys, words). `none` adds an empty first option for "no value" with that text.
#[component]
pub fn Select<T>(
    #[prop(into)] label: Signal<String>,
    /// The values and their texts.
    #[prop(into)]
    options: Signal<Vec<(T, String)>>,
    value: RwSignal<Option<T>>,
    /// The text of the empty option ("None", "Automatic"); without it there is no empty option.
    #[prop(optional, into)]
    none: MaybeProp<String>,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional)] required: bool,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + FromStr + Send + Sync + 'static,
{
    let id = uid("f");
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    // Tracks the value as well: a value the app sets later that is not among the options is
    // listed then too (the list is keyed, so a re-run keeps the other options' nodes).
    let listed = move || {
        let current = value.get();
        select_options(options.get(), current.as_ref())
    };
    view! {
        <Field label id=id.clone() help error required>
            <select
                id=id.clone()
                class="input"
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                on:change=move |ev| {
                    let text = event_target_value(&ev);
                    value.set(if text.is_empty() { None } else { T::from_str(&text).ok() });
                }
            >
                {move || {
                    none.get()
                        .map(|text| {
                            view! {
                                <option value="" prop:selected=move || value.with(Option::is_none)>
                                    {text}
                                </option>
                            }
                        })
                }}
                <For
                    each=listed
                    key=|(v, text)| (v.to_string(), text.clone())
                    children=move |(v, text)| {
                        let mine = v.clone();
                        view! {
                            <option
                                value=v.to_string()
                                prop:selected=move || value.with(|c| c.as_ref() == Some(&mine))
                            >
                                {text}
                            </option>
                        }
                    }
                />
            </select>
        </Field>
    }
}

/// A checkbox with its label on one line (a 44 px target); with `switch` it shows as a switch
/// (`role="switch"`, the same checkbox underneath).
#[component]
pub fn Checkbox(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<bool>,
    #[prop(optional)] switch: bool,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let id = uid("f");
    let hint_id = help_id(&id);
    let described = {
        let id = id.clone();
        move || described_by(&id, help.get().is_some(), false)
    };
    view! {
        <div class="field-group">
            <label class="check-line" class:toggle=switch>
                <input
                    id=id
                    type="checkbox"
                    role=switch.then_some("switch")
                    disabled=move || disabled.get()
                    aria-describedby=described
                    prop:checked=move || bind.value.get()
                    on:change=move |ev| bind.set.run(event_target_checked(&ev))
                />
                {switch.then(|| view! { <span class="toggle-track" aria-hidden="true"></span> })}
                <span>{move || label.get()}</span>
            </label>
            {move || help.get().map(|text| view! { <p id=hint_id.clone() class="hint">{text}</p> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_field_keeps_digits_and_one_separator() {
        assert_eq!(clean_number("12a3", false), "123");
        assert_eq!(clean_number("1.5", false), "15");
        assert_eq!(clean_number("1,5", true), "1,5");
        assert_eq!(clean_number("1.2.3", true), "1.23");
        assert_eq!(clean_number("-4 kg", true), "4");
        assert_eq!(clean_number("", true), "");
    }

    #[test]
    fn a_select_never_drops_the_current_value() {
        let options = vec![(1_i64, "One".to_string()), (2, "Two".to_string())];
        assert_eq!(select_options(options.clone(), Some(&2)), options);
        assert_eq!(select_options(options.clone(), None), options);
        let listed = select_options(options, Some(&7));
        assert_eq!(listed[0], (7, "7".to_string()));
        assert_eq!(listed.len(), 3);
    }

    #[test]
    fn a_control_names_the_lines_that_show() {
        assert_eq!(described_by("f-1", false, false), None);
        assert_eq!(
            described_by("f-1", true, false).as_deref(),
            Some("f-1-help")
        );
        assert_eq!(
            described_by("f-1", true, true).as_deref(),
            Some("f-1-help f-1-error")
        );
        assert_eq!(
            described_by("f-1", false, true).as_deref(),
            Some("f-1-error")
        );
    }
}
