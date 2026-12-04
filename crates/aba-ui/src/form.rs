//! Form fields: one frame ([`Field`]: label, help line, error line) around text, number, text
//! area and select controls, and a checkbox that can look like a switch. Markup:
//! docs/markup-contract.md section 1 (`existing/field-*`); aba-kit's maud field rows render the
//! same.
//!
//! A field reads and writes its value through a [`Bind`] (the `bind` prop): a signal of the value
//! and a callback that sets it, so a field can edit one part of a bigger value (`bind`) as well
//! as a plain signal (an `RwSignal` converts by itself).
//!
//! Every field: `name` (a form post), `id` (else a generated one), `disabled`, `required` (the
//! star and `aria-required`, never the native `required`), `help` and `error` lines named by the
//! control's `aria-describedby`, the error line announced (`role="alert"`) and the control marked
//! `aria-invalid`, and `class` for the app's layout. The value is written as the attribute as well
//! as the property, so a server-rendered twin and the widget agree.
//!
//! Keyboards: prose fields keep the browser's suggestions and autocorrect; a field for a name, an
//! id, a filter, an address, a password ([`TextKind`]) switches autocorrect, capitals and spell
//! check off and says what the browser may fill in.

use std::str::FromStr;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::lang::text;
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

impl<T: Send + Sync + 'static> Bind<T> {
    /// A value read through `value` and written through `set`: an app's own state that is not a
    /// signal of exactly this value.
    pub fn new(value: impl Into<Signal<T>>, set: impl Fn(T) + Send + Sync + 'static) -> Self {
        Bind {
            value: value.into(),
            set: Callback::new(set),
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

/// What a text field is for: its `type`, what the browser may fill in, and whether the
/// keyboard's help (suggestions, autocorrect, capitals, spell check) stays on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextKind {
    /// Prose: the browser's suggestions and autocorrect.
    #[default]
    Prose,
    /// A name, an id, a filter: no autocomplete, autocorrect, autocapitalize or spellcheck.
    Plain,
    /// An e-mail address (`type="email"`, `autocomplete="email"`).
    Email,
    /// A password the person has (`type="password"`, `autocomplete="current-password"`).
    Password,
    /// A password the person chooses now (`autocomplete="new-password"`).
    NewPassword,
    /// A web address (`type="url"`).
    Url,
    /// A phone number (`type="tel"`).
    Tel,
    /// A calendar day (`type="date"`, the value `YYYY-MM-DD`).
    Date,
    /// A time of day (`type="time"`, the value `HH:MM`).
    Time,
}

impl TextKind {
    /// The input's `type`.
    pub fn input_type(self) -> &'static str {
        match self {
            TextKind::Prose | TextKind::Plain => "text",
            TextKind::Email => "email",
            TextKind::Password | TextKind::NewPassword => "password",
            TextKind::Url => "url",
            TextKind::Tel => "tel",
            TextKind::Date => "date",
            TextKind::Time => "time",
        }
    }

    /// The `autocomplete` value; `None` leaves the browser's default.
    pub fn autocomplete(self) -> Option<&'static str> {
        match self {
            TextKind::Prose | TextKind::Date | TextKind::Time => None,
            TextKind::Plain => Some("off"),
            TextKind::Email => Some("email"),
            TextKind::Password => Some("current-password"),
            TextKind::NewPassword => Some("new-password"),
            TextKind::Url => Some("url"),
            TextKind::Tel => Some("tel"),
        }
    }

    /// Whether autocorrect, autocapitalize and spellcheck are switched off.
    pub fn exact(self) -> bool {
        !matches!(self, TextKind::Prose | TextKind::Date | TextKind::Time)
    }
}

/// The id of a field's help line (`<id>-help`), for a control of the app's own in [`Field`].
pub fn help_id(id: &str) -> String {
    format!("{id}-help")
}

/// The id of a field's error line (`<id>-error`).
pub fn error_id(id: &str) -> String {
    format!("{id}-error")
}

/// The id of a number field's unit (`<id>-unit`).
pub fn unit_id(id: &str) -> String {
    format!("{id}-unit")
}

/// `aria-describedby` of a control in a [`Field`]: its help line and its error line, those that
/// show. A control of the app's own sets it and `aria-invalid` with these.
pub fn described_by(id: &str, help: bool, error: bool) -> Option<String> {
    describe(id, false, help, error)
}

/// The same with a unit first.
fn describe(id: &str, unit: bool, help: bool, error: bool) -> Option<String> {
    let ids: Vec<String> = [
        (unit, unit_id(id)),
        (help, help_id(id)),
        (error, error_id(id)),
    ]
    .into_iter()
    .filter_map(|(shown, id)| shown.then_some(id))
    .collect();
    (!ids.is_empty()).then(|| ids.join(" "))
}

/// The root's class: `base` and the app's layout classes.
fn root_class(base: &'static str, more: MaybeProp<String>) -> impl Fn() -> String + Copy {
    move || match more.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("{base} {more}"),
        None => base.to_string(),
    }
}

/// The control's id: the app's, else a generated one.
fn control_id(id: MaybeProp<String>) -> String {
    id.get_untracked()
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| uid("f"))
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

/// Runs `on_enter` with the field's text when Enter is pressed (not while an input method
/// composes a word); the form around it is not submitted then.
fn enter_handler(
    on_enter: Option<Callback<String>>,
) -> impl Fn(leptos::ev::KeyboardEvent) + Clone + 'static {
    move |ev: leptos::ev::KeyboardEvent| {
        if let Some(callback) = on_enter
            && ev.key() == "Enter"
            && !ev.is_composing()
        {
            ev.prevent_default();
            callback.run(event_target_value(&ev));
        }
    }
}

/// The frame of a field: the label (with a red star when required), the control (children),
/// a help line and an error line. The control carries `id`; the fields below build it for
/// their own control, an app uses it around a control of its own (with [`described_by`]).
///
/// `required` shows the star and gives the fields' controls `aria-required="true"`, never the
/// native `required` attribute: the app checks the value and shows the problem in `error`, so a
/// form never gets the browser's own validation bubble or its invalid glow. The error line is
/// an alert: a screen reader says it as it appears.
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
    /// More classes on the group, for the app's layout.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let (help_id, error_id) = (help_id(&id), error_id(&id));
    view! {
        <div class=root_class("field-group", class)>
            <label class="field" for=id>
                {move || label.get()}
                {required.then(|| view! { <span class="req" aria-hidden="true">" *"</span> })}
            </label>
            {children()}
            {move || help.get().map(|text| view! { <p id=help_id.clone() class="hint">{text}</p> })}
            {move || {
                error
                    .get()
                    .map(|text| {
                        view! {
                            <p id=error_id.clone() class="field-error" role="alert">
                                {text}
                            </p>
                        }
                    })
            }}
        </div>
    }
}

/// A one-line text field: prose, a plain word, an e-mail address, a password, a web address, a
/// phone number, a day or a time ([`TextKind`]).
#[component]
pub fn TextField(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<String>,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(optional)] kind: TextKind,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// Shown and focusable, not editable (a value the app fills in).
    #[prop(optional, into)]
    readonly: Signal<bool>,
    /// At most this many characters.
    #[prop(optional)]
    maxlength: Option<u32>,
    /// The field's name in a form post.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// The control's id; a generated one by default.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// What the browser may fill in; [`TextKind::autocomplete`] by default.
    #[prop(optional, into)]
    autocomplete: MaybeProp<String>,
    /// Runs with the text when Enter is pressed in the field (a search, a quick add).
    #[prop(optional)]
    on_enter: Option<Callback<String>>,
    /// More classes on the group, for the app's layout.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let id = control_id(id);
    let exact = kind.exact();
    let node = NodeRef::<leptos::html::Input>::new();
    if exact {
        autocorrect_off_input(node);
    }
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    let fill = move || {
        autocomplete
            .get()
            .or(kind.autocomplete().map(str::to_string))
    };
    view! {
        <Field label id=id.clone() help error required class=class>
            <input
                node_ref=node
                id=id.clone()
                name=move || name.get()
                class="input"
                type=kind.input_type()
                autocomplete=fill
                autocapitalize=exact.then_some("none")
                spellcheck=exact.then_some("false")
                maxlength=maxlength
                disabled=move || disabled.get()
                readonly=move || readonly.get()
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                placeholder=move || placeholder.get()
                value=move || bind.value.get()
                prop:value=move || bind.value.get()
                on:input=move |ev| bind.set.run(event_target_value(&ev))
                on:keydown=enter_handler(on_enter)
            />
        </Field>
    }
}

/// `text` with only what a number field takes: digits, and with `decimal` one separator (a
/// point or a comma, the first one typed). The app reads the text in its own way.
pub fn clean_number(text: &str, decimal: bool) -> String {
    clean_signed(text, decimal, false)
}

/// Whether a number's text holds a decimal separator (a point or a comma).
fn has_separator(text: &str) -> bool {
    text.contains(['.', ','])
}

/// [`clean_number`] that keeps a minus in front when `negative` allows one ("-2,5"): a minus
/// before anything else that is kept.
pub fn clean_signed(text: &str, decimal: bool, negative: bool) -> String {
    let mut separator = false;
    let mut kept = String::with_capacity(text.len());
    for c in text.chars() {
        let keep = if c.is_ascii_digit() || (negative && c == '-' && kept.is_empty()) {
            true
        } else if decimal && (c == '.' || c == ',') && !separator {
            separator = true;
            true
        } else {
            false
        };
        if keep {
            kept.push(c);
        }
    }
    kept
}

/// A number as text with the number keyboard: digits only, with `decimal` one separator, with
/// `negative` a minus in front. The text stays as typed (a half-typed "3," is kept); the app
/// parses it. A `unit` ("kg", "min") stands after the field and is part of its description.
///
/// Without `decimal` a typed separator is kept as well ("7,5" never silently becomes "75"):
/// the field shows itself invalid with the built-in `existing.whole_number` error (the app's
/// `error` wins when it passes one), and the app's parse of the text fails as it should. The
/// error follows the typed text, so it shows as well when the app's setter ignores a text it
/// cannot parse and keeps its old value.
///
/// A phone's decimal keyboard may have no minus key (iOS): a field that takes negative numbers
/// often is better a [`TextField`] the app parses, or a [`crate::Stepper`].
#[component]
pub fn NumberField(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<String>,
    #[prop(optional)] decimal: bool,
    /// Takes a minus in front.
    #[prop(optional)]
    negative: bool,
    /// The unit after the field.
    #[prop(optional, into)]
    unit: MaybeProp<String>,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional)] on_enter: Option<Callback<String>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = control_id(id);
    let has_unit = unit.get_untracked().is_some();
    // A whole-number field keeps a typed separator and says what is wrong with it. It looks at
    // the text the person typed as well as at the app's value: an app whose setter ignores a
    // text it cannot parse keeps its old value ("7") while the field still shows "7,5". The
    // typed text counts as long as the app's value is the one it had right after that input.
    let whole_number = text(|t| t.existing.whole_number);
    let last_input: RwSignal<Option<(String, String)>> = RwSignal::new(None);
    let error: MaybeProp<String> = Signal::derive(move || {
        error.get().or_else(|| {
            if decimal {
                return None;
            }
            let value = bind.value.get();
            let typed_separator = last_input.with(|t| {
                t.as_ref()
                    .is_some_and(|(text, seen)| *seen == value && has_separator(text))
            });
            (has_separator(&value) || typed_separator).then(|| whole_number.get())
        })
    })
    .into();
    let control_id = id.clone();
    let described = move || {
        describe(
            &control_id,
            has_unit,
            help.get().is_some(),
            error.get().is_some(),
        )
    };
    let input = view! {
        <input
            id=id.clone()
            name=move || name.get()
            class="input"
            type="text"
            inputmode=if decimal { "decimal" } else { "numeric" }
            autocomplete="off"
            disabled=move || disabled.get()
            readonly=move || readonly.get()
            aria-required=required.then_some("true")
            aria-invalid=move || error.get().map(|_| "true")
            aria-describedby=described
            placeholder=move || placeholder.get()
            value=move || bind.value.get()
            prop:value=move || bind.value.get()
            on:input=move |ev| {
                let typed = event_target_value(&ev);
                // One separator is always kept: a whole-number field shows it as an error
                // instead of changing the number.
                let cleaned = clean_signed(&typed, true, negative);
                if cleaned != typed
                    && let Some(input) = ev
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                {
                    input.set_value(&cleaned);
                }
                bind.set.run(cleaned.clone());
                if !decimal {
                    last_input.set(Some((cleaned, bind.value.get_untracked())));
                }
            }
            on:keydown=enter_handler(on_enter)
        />
    };
    let control = if has_unit {
        view! {
            <div class="input-unit">
                {input}
                <span id=unit_id(&id) class="unit">
                    {move || unit.get().unwrap_or_default()}
                </span>
            </div>
        }
        .into_any()
    } else {
        input.into_any()
    };
    view! {
        <Field label id=id.clone() help error required class=class>
            {control}
        </Field>
    }
}

/// A text area. `grow` makes it start at one line and grow with its text (where the browser
/// supports `field-sizing`; elsewhere it keeps `rows`). The value is also its text, so a
/// server-rendered twin and the widget agree.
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
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] readonly: Signal<bool>,
    #[prop(optional)] maxlength: Option<u32>,
    #[prop(optional, into)] name: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = control_id(id);
    let exact = kind.exact();
    let node = NodeRef::<leptos::html::Textarea>::new();
    if exact {
        autocorrect_off_area(node);
    }
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    let first = bind.value.get_untracked();
    view! {
        <Field label id=id.clone() help error required class=class>
            <textarea
                node_ref=node
                id=id.clone()
                name=move || name.get()
                class="input"
                class:grow=grow
                rows=if grow { 1 } else { rows }
                autocomplete=exact.then_some("off")
                autocapitalize=exact.then_some("none")
                spellcheck=exact.then_some("false")
                maxlength=maxlength
                disabled=move || disabled.get()
                readonly=move || readonly.get()
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                placeholder=move || placeholder.get()
                prop:value=move || bind.value.get()
                on:input=move |ev| bind.set.run(event_target_value(&ev))
            >
                {first}
            </textarea>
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
    /// The chosen value; `None` while nothing is chosen.
    #[prop(into)]
    bind: Bind<Option<T>>,
    /// The text of the empty option ("None", "Automatic"); without it there is no empty option.
    #[prop(optional, into)]
    none: MaybeProp<String>,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + FromStr + Send + Sync + 'static,
{
    let id = control_id(id);
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    let value = bind.value;
    // Tracks the value as well: a value the app sets later that is not among the options is
    // listed then too (the list is keyed, so a re-run keeps the other options' nodes).
    let listed = move || {
        let current = value.get();
        select_options(options.get(), current.as_ref())
    };
    view! {
        <Field label id=id.clone() help error required class=class>
            <select
                id=id.clone()
                name=move || name.get()
                class="input"
                disabled=move || disabled.get()
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                on:change=move |ev| {
                    let text = event_target_value(&ev);
                    bind.set.run(if text.is_empty() { None } else { T::from_str(&text).ok() });
                }
            >
                {move || {
                    none.get()
                        .map(|text| {
                            let empty = move || value.with(Option::is_none);
                            view! {
                                <option value="" selected=empty prop:selected=empty>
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
                        let chosen = move || value.with(|c| c.as_ref() == Some(&mine));
                        view! {
                            <option value=v.to_string() selected=chosen.clone() prop:selected=chosen>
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
/// (`role="switch"`, the same checkbox underneath, so keyboard and screen reader work as for a
/// checkbox).
#[component]
pub fn Checkbox(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<bool>,
    #[prop(optional)] switch: bool,
    #[prop(optional, into)] help: MaybeProp<String>,
    /// The problem with the choice (a box that must be ticked); announced as it appears.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// The box must be ticked: `aria-required` (the app checks it and sets `error`).
    #[prop(optional)]
    required: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = control_id(id);
    let (hint_id, problem_id) = (help_id(&id), error_id(&id));
    let described = {
        let id = id.clone();
        move || described_by(&id, help.get().is_some(), error.get().is_some())
    };
    let checked = move || bind.value.get();
    view! {
        <div class=root_class("field-group", class)>
            <label class="check-line" class:toggle=switch>
                <input
                    id=id
                    name=move || name.get()
                    type="checkbox"
                    role=switch.then_some("switch")
                    checked=checked
                    prop:checked=checked
                    disabled=move || disabled.get()
                    aria-required=required.then_some("true")
                    aria-invalid=move || error.get().map(|_| "true")
                    aria-describedby=described
                    on:change=move |ev| bind.set.run(event_target_checked(&ev))
                />
                {switch.then(|| view! { <span class="toggle-track" aria-hidden="true"></span> })}
                <span>{move || label.get()}</span>
            </label>
            {move || help.get().map(|text| view! { <p id=hint_id.clone() class="hint">{text}</p> })}
            {move || {
                error
                    .get()
                    .map(|text| {
                        view! {
                            <p id=problem_id.clone() class="field-error" role="alert">
                                {text}
                            </p>
                        }
                    })
            }}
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
    fn a_negative_number_keeps_its_minus_in_front_only() {
        assert_eq!(clean_signed("-2,5", true, true), "-2,5");
        assert_eq!(clean_signed("-2,5", true, false), "2,5");
        assert_eq!(
            clean_signed("2-5", false, true),
            "25",
            "a minus inside goes"
        );
        assert_eq!(clean_signed("--3", false, true), "-3");
        assert_eq!(clean_signed("-", true, true), "-", "half typed");
        assert_eq!(
            clean_signed(" x-3", false, true),
            "-3",
            "before anything kept"
        );
        assert_eq!(clean_signed("3-", false, true), "3", "not after a digit");
        assert_eq!(
            clean_signed(",-5", true, true),
            ",5",
            "not after the separator"
        );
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
        assert_eq!(
            describe("f-1", true, false, true).as_deref(),
            Some("f-1-unit f-1-error")
        );
    }

    #[test]
    fn a_text_kind_sets_type_fill_and_keyboard() {
        assert_eq!(TextKind::Prose.input_type(), "text");
        assert_eq!(TextKind::Prose.autocomplete(), None);
        assert!(!TextKind::Prose.exact());
        assert_eq!(TextKind::Plain.autocomplete(), Some("off"));
        assert!(TextKind::Plain.exact());
        assert_eq!(TextKind::Email.input_type(), "email");
        assert_eq!(TextKind::NewPassword.input_type(), "password");
        assert_eq!(TextKind::NewPassword.autocomplete(), Some("new-password"));
        assert_eq!(TextKind::Date.input_type(), "date");
        assert!(!TextKind::Date.exact());
        assert!(TextKind::Url.exact());
    }
}
