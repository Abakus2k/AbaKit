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
//! star and `aria-required`; the native `required` only with `native_required`), `help` and
//! `error` lines named by the control's `aria-describedby`, the error line announced
//! (`role="alert"`) and the control marked `aria-invalid`, `autofocus` (the focus on the field
//! once it is in the page), `label_aside` (a small control of the app's beside the label, in
//! `div.field-head`), and `class` for the app's layout. The value is written as the attribute as
//! well as the property, so a server-rendered twin and the widget agree.
//!
//! The text fields set their [`Bind`] on every key, and run `on_change` when the person commits
//! the text (the native `change` event: the field loses the focus, Enter where the browser
//! commits on it, a day picked in a date field): the place to normalise or save a value without
//! rewriting the field while the person types.
//!
//! Keyboards: prose fields keep the browser's suggestions and autocorrect; a field for a name, an
//! id, a filter, an address, a password ([`TextKind`]) switches autocorrect, capitals and spell
//! check off and says what the browser may fill in. `inputmode` and `enterkeyhint` choose a
//! phone keyboard and its Enter key's label.

use std::str::FromStr;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::lang::{Lang, text, text_or, use_lang};
use crate::stepper::{self, decimals_of, number};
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

/// How wide a [`NumberField`]'s input is (0.9.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberWidth {
    /// 8 characters wide: a count from 1 to 4, a year, a small number.
    Narrow,
    /// 16 characters wide: an amount, a token count.
    Medium,
    /// The whole line, as before.
    #[default]
    Full,
}

impl NumberWidth {
    /// The classes of the input: `input`, and `w-narrow` or `w-medium` for a shorter box.
    pub const fn class(self) -> &'static str {
        match self {
            NumberWidth::Narrow => "input w-narrow",
            NumberWidth::Medium => "input w-medium",
            NumberWidth::Full => "input",
        }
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

/// Puts the focus on the control once it is in the page (`autofocus`): a browser honours the
/// attribute only for the page it loads, not for a control a client-side app adds later. The
/// attribute stays on the control too, so a server-rendered twin and the widget agree.
macro_rules! focus_when_mounted {
    ($on:expr, $node:expr) => {
        if $on {
            let node = $node;
            Effect::new(move |_| {
                if let Some(el) = node.get() {
                    let _ = el.focus();
                }
            });
        }
    };
}
pub(crate) use focus_when_mounted;

/// Runs `on_change` with the field's text when the person commits it (the native `change`
/// event).
fn change_handler(
    on_change: Option<Callback<String>>,
) -> impl Fn(leptos::ev::Event) + Clone + 'static {
    move |ev: leptos::ev::Event| {
        if let Some(callback) = on_change {
            callback.run(event_target_value(&ev));
        }
    }
}

/// The label of a field: `label.field[for]` with the star when required, `.sr-only` when hidden;
/// with an aside, both in `div.field-head` (the label, then `div.field-aside`).
fn field_label(
    label: Signal<String>,
    id: &str,
    required: bool,
    hide: bool,
    aside: Option<ViewFn>,
) -> AnyView {
    let label = view! {
        <label class=if hide { "field sr-only" } else { "field" } for=id.to_string()>
            {move || label.get()}
            {required.then(|| view! { <span class="req" aria-hidden="true">" *"</span> })}
        </label>
    };
    match aside {
        Some(aside) => view! {
            <div class="field-head">
                {label}
                <div class="field-aside">{aside.run()}</div>
            </div>
        }
        .into_any(),
        None => label.into_any(),
    }
}

/// Runs `on_escape` when Escape is pressed (not while an input method composes a word) and keeps
/// the key to the field: a sheet or a menu around it does not close with it (0.9.0).
fn escape_handler(
    on_escape: Option<Callback<()>>,
) -> impl Fn(leptos::ev::KeyboardEvent) + Clone + 'static {
    move |ev: leptos::ev::KeyboardEvent| {
        if let Some(callback) = on_escape
            && ev.key() == "Escape"
            && !ev.is_composing()
        {
            ev.prevent_default();
            ev.stop_propagation();
            callback.run(());
        }
    }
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
/// `required` shows the star and gives the fields' controls `aria-required="true"`, not the
/// native `required` attribute: the app checks the value and shows the problem in `error`, so a
/// form never gets the browser's own validation bubble or its invalid glow. A form that posts
/// and is answered with a redirect (the server cannot hand the typed values back) opts into the
/// browser's own check with `native_required` on the field. The error line is an alert: a
/// screen reader says it as it appears.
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
    /// The label for a screen reader only (`.sr-only`): a row of fields under a heading that
    /// already names them.
    #[prop(optional)]
    hide_label: bool,
    /// A small control of the app's beside the label, at the end of its row (a row editor's
    /// remove button): `label_aside=|| view! { ... }`.
    #[prop(optional, into)]
    label_aside: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    Frame {
        label,
        id,
        help,
        error,
        required,
        class,
        hide_label,
        aside: label_aside,
    }
    .around(children())
}

/// What a field's frame shows around its control: [`Field`] and the fields below render it.
struct Frame {
    label: Signal<String>,
    id: String,
    help: MaybeProp<String>,
    error: MaybeProp<String>,
    required: bool,
    class: MaybeProp<String>,
    hide_label: bool,
    aside: Option<ViewFn>,
}

impl Frame {
    /// The field group with `control` between the label and the lines.
    fn around(self, control: impl IntoView + 'static) -> impl IntoView {
        let (help, error) = (self.help, self.error);
        let (help_id, error_id) = (help_id(&self.id), error_id(&self.id));
        view! {
            <div class=root_class("field-group", self.class)>
                {field_label(self.label, &self.id, self.required, self.hide_label, self.aside)}
                {control}
                {move || {
                    help.get().map(|text| view! { <p id=help_id.clone() class="hint">{text}</p> })
                }}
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
    /// The earliest value a [`TextKind::Date`] or [`TextKind::Time`] field takes (`min`:
    /// `YYYY-MM-DD`, `HH:MM`): the browser's picker offers nothing before it. The app still
    /// checks the value.
    #[prop(optional, into)]
    min: MaybeProp<String>,
    /// The latest value of a date or time field (`max`).
    #[prop(optional, into)]
    max: MaybeProp<String>,
    /// The keyboard a phone shows (`inputmode`: `numeric`, `decimal`, `tel`, `email`, `url`,
    /// `search`, `none`); the kind's own by default.
    #[prop(optional, into)]
    inputmode: MaybeProp<String>,
    /// The label of a phone keyboard's Enter key (`enterkeyhint`: `done`, `go`, `next`,
    /// `search`, `send`).
    #[prop(optional, into)]
    enterkeyhint: MaybeProp<String>,
    /// The focus goes to the field once it is in the page.
    #[prop(optional)]
    autofocus: bool,
    /// The browser's own check of a required value as well (the native `required`; implies
    /// `required`): for a form that posts and is answered with a redirect.
    #[prop(optional)]
    native_required: bool,
    /// Runs with the text when the person commits it (the field loses the focus, Enter, a day
    /// picked): normalise or save it here. With `on_enter` the Enter is `on_enter`'s, and the
    /// text is committed when the field loses the focus.
    #[prop(optional)]
    on_change: Option<Callback<String>>,
    /// A small control of the app's beside the label ([`Field`]).
    #[prop(optional, into)]
    label_aside: Option<ViewFn>,
    /// The label is for a screen reader only (`label.field.sr-only`, 0.9.0): a one-line field in
    /// a list row that has no room for a visible one.
    #[prop(optional)]
    hide_label: bool,
    /// Runs when Escape is pressed in the field (0.9.0), for a rename that cancels. The key stays
    /// with the field: it does not also close a [`crate::Sheet`] or a menu around it. A key that
    /// an input method uses to compose a word is left alone.
    #[prop(optional)]
    on_escape: Option<Callback<()>>,
) -> impl IntoView {
    let id = control_id(id);
    let required = required || native_required;
    let exact = kind.exact();
    let node = NodeRef::<leptos::html::Input>::new();
    if exact {
        autocorrect_off_input(node);
    }
    focus_when_mounted!(autofocus, node);
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    let fill = move || {
        autocomplete
            .get()
            .or(kind.autocomplete().map(str::to_string))
    };
    let frame = Frame {
        label,
        id: id.clone(),
        help,
        error,
        required,
        class,
        hide_label,
        aside: label_aside,
    };
    let on_enter_key = enter_handler(on_enter);
    let on_escape_key = escape_handler(on_escape);
    frame.around(view! {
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
                min=move || min.get()
                max=move || max.get()
                inputmode=move || inputmode.get()
                enterkeyhint=move || enterkeyhint.get()
                autofocus=autofocus
                required=native_required
                disabled=move || disabled.get()
                readonly=move || readonly.get()
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                placeholder=move || placeholder.get()
                value=move || bind.value.get()
                prop:value=move || bind.value.get()
                on:input=move |ev| bind.set.run(event_target_value(&ev))
                on:keydown=move |ev| {
                    on_escape_key(ev.clone());
                    on_enter_key(ev);
                }
                on:change=change_handler(on_change)
            />
    })
}

/// `text` with only what a number field takes: digits, and with `decimal` one separator (a
/// point or a comma, the first one typed). The app reads the text in its own way.
pub fn clean_number(text: &str, decimal: bool) -> String {
    clean_signed(text, decimal, false)
}

/// Whether a number field's `step` fits it: a whole-number field (no `decimal`) wants a whole
/// step, because every stepped value would carry a separator that the field's own whole-number
/// error then flags. A decimal field takes any step; a step that is not finite or not above 0 is
/// read as 1 by the field and always fits.
fn step_fits(decimal: bool, step: Option<f64>) -> bool {
    decimal || step.is_none_or(|s| !s.is_finite() || s <= 0.0 || s.fract() == 0.0)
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

/// What an arrow key makes of a number field's `text`: `times` steps of `step` up or down, kept
/// within `min` and `max`, written in the way the person wrote it (a comma stays a comma, the
/// decimals typed stay, at least those of `step`). `comma` says which separator an empty or
/// whole text takes (the German page). An empty text, or a lone minus, counts as 0. `None` when
/// nothing changes (at the end of the range) or the text is not a number.
pub fn step_text(
    text: &str,
    up: bool,
    times: u32,
    by: f64,
    min: Option<f64>,
    max: Option<f64>,
    comma: bool,
) -> Option<String> {
    let trimmed = text.trim();
    let dotted = trimmed.replace(',', ".");
    let base = if dotted.is_empty() || dotted == "-" {
        0.0
    } else {
        dotted.parse::<f64>().ok().filter(|v| v.is_finite())?
    };
    let comma = if trimmed.contains(',') {
        true
    } else if trimmed.contains('.') {
        false
    } else {
        comma
    };
    let typed = dotted.split_once('.').map_or(0, |(_, rest)| rest.len());
    let places = decimals_of(by).max(typed.min(9));
    let (lo, hi) = match (min, max) {
        (Some(lo), Some(hi)) if lo > hi => (f64::NEG_INFINITY, f64::INFINITY),
        (lo, hi) => (
            lo.filter(|v| v.is_finite()).unwrap_or(f64::NEG_INFINITY),
            hi.filter(|v| v.is_finite()).unwrap_or(f64::INFINITY),
        ),
    };
    let delta = by * f64::from(times.max(1)) * if up { 1.0 } else { -1.0 };
    let next = stepper::step(base, delta, lo, hi)?;
    let written = number(next, places);
    Some(if comma {
        written.replace('.', ",")
    } else {
        written
    })
}

/// A number as text with the number keyboard: digits only, with `decimal` one separator, with
/// `negative` a minus in front. The text stays as typed (a half-typed "3," is kept); the app
/// parses it. A `unit` ("kg", "min") stands after the field and is part of its description.
///
/// With `step`, `min` or `max` the arrow keys step the number as a number input's do: ArrowUp
/// and ArrowDown change it by one `step` (1 when only a range is given), Shift by ten, written
/// through `bind` (and `on_change`) in the way the person wrote it (a comma stays a comma) and
/// kept within `min..=max`; a field without `negative` never goes below 0. The field then is a
/// `spinbutton` (`aria-valuemin`, `aria-valuemax`), and `show_range` adds the range ("Between 0
/// and 500.") to the help line. The maud twin `Field::number(..).step(..)` writes the same
/// attributes, which `/aba/aba-number.js` turns into the same keys. A whole-number field wants
/// a whole `step`: a fractional `step` without `decimal` fails a debug assertion (a release build
/// keeps the field and its whole-number error as before).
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
    /// At most this many characters (0.5.2, as the maud `Field::number(..).maxlength(n)`): the
    /// number is a text input, where the limit works.
    #[prop(optional)]
    maxlength: Option<u32>,
    #[prop(optional, into)] name: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional)] on_enter: Option<Callback<String>>,
    #[prop(optional, into)] class: MaybeProp<String>,
    /// The focus goes to the field once it is in the page.
    #[prop(optional)]
    autofocus: bool,
    /// The browser's own check of a required value as well ([`TextField`]).
    #[prop(optional)]
    native_required: bool,
    /// Runs with the text when the person commits it ([`TextField`]).
    #[prop(optional)]
    on_change: Option<Callback<String>>,
    /// A small control of the app's beside the label ([`Field`]).
    #[prop(optional, into)]
    label_aside: Option<ViewFn>,
    /// What one ArrowUp or ArrowDown changes (Shift: ten times as much); 1 when only a range is
    /// given. Giving a `step`, a `min` or a `max` makes the arrow keys step the number.
    #[prop(optional)]
    step: Option<f64>,
    /// The lowest value the keys reach (a field without `negative` never goes below 0).
    #[prop(optional)]
    min: Option<f64>,
    /// The highest value the keys reach.
    #[prop(optional)]
    max: Option<f64>,
    /// Adds the range to the help line ("Between 0 and 500.").
    #[prop(optional)]
    show_range: bool,
    /// How wide the input is (0.9.0, as the maud `Field::number(..).width(..)`): `Narrow` (8
    /// characters) or `Medium` (16) for a small count, `Full` (the default) fills the line.
    #[prop(optional)]
    width: NumberWidth,
) -> impl IntoView {
    let id = control_id(id);
    let required = required || native_required;
    let node = NodeRef::<leptos::html::Input>::new();
    focus_when_mounted!(autofocus, node);
    let lang = use_lang();
    debug_assert!(
        step_fits(decimal, step),
        "NumberField: a fractional step ({step:?}) needs `decimal`; a whole-number field steps by a whole number"
    );
    let stepping = step.is_some() || min.is_some() || max.is_some();
    let by = step.filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0);
    let floor = if negative {
        min
    } else {
        Some(min.unwrap_or(0.0).max(0.0))
    };
    let help: MaybeProp<String> = if show_range && (min.is_some() || max.is_some()) {
        Signal::derive(move || {
            let range = aba_core::format::range(lang.get(), min, max);
            match (help.get(), range) {
                (Some(help), Some(range)) => Some(format!("{help} {range}")),
                (help, range) => help.or(range),
            }
        })
        .into()
    } else {
        help
    };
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
    // ArrowUp and ArrowDown step the number where the app gave a step or a range; every other
    // key is the field's own.
    let enter = enter_handler(on_enter);
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let key = ev.key();
        let arrow = key == "ArrowUp" || key == "ArrowDown";
        if stepping
            && arrow
            && !ev.is_composing()
            && !(ev.ctrl_key() || ev.alt_key() || ev.meta_key())
        {
            ev.prevent_default();
            if disabled.get_untracked() || readonly.get_untracked() {
                return;
            }
            let times = if ev.shift_key() { 10 } else { 1 };
            let german = lang.get_untracked() == Lang::German;
            let current = event_target_value(&ev);
            if let Some(next) = step_text(&current, key == "ArrowUp", times, by, floor, max, german)
            {
                bind.set.run(next.clone());
                if let Some(callback) = on_change {
                    callback.run(next);
                }
            }
        } else {
            enter(ev);
        }
    };
    let input = view! {
        <input
            node_ref=node
            id=id.clone()
            name=move || name.get()
            class=width.class()
            type="text"
            role=stepping.then_some("spinbutton")
            aria-valuemin=min.map(|v| v.to_string())
            aria-valuemax=max.map(|v| v.to_string())
            data-step=step.map(|v| v.to_string())
            inputmode=if decimal { "decimal" } else { "numeric" }
            autocomplete="off"
            autofocus=autofocus
            required=native_required
            disabled=move || disabled.get()
            readonly=move || readonly.get()
            maxlength=maxlength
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
            on:keydown=on_key
            on:change=change_handler(on_change)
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
    Frame {
        label,
        id,
        help,
        error,
        required,
        class,
        hide_label: false,
        aside: label_aside,
    }
    .around(control)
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
    /// The keyboard a phone shows (`inputmode`, as [`TextField`]'s).
    #[prop(optional, into)]
    inputmode: MaybeProp<String>,
    /// The label of a phone keyboard's Enter key (`enterkeyhint`, as [`TextField`]'s): a chat
    /// composer wants `send`.
    #[prop(optional, into)]
    enterkeyhint: MaybeProp<String>,
    /// The focus goes to the field once it is in the page.
    #[prop(optional)]
    autofocus: bool,
    /// The browser's own check of a required value as well ([`TextField`]).
    #[prop(optional)]
    native_required: bool,
    /// Runs with the text when the person commits it (the area loses the focus).
    #[prop(optional)]
    on_change: Option<Callback<String>>,
    /// A small control of the app's beside the label ([`Field`]).
    #[prop(optional, into)]
    label_aside: Option<ViewFn>,
) -> impl IntoView {
    let id = control_id(id);
    let required = required || native_required;
    let exact = kind.exact();
    let node = NodeRef::<leptos::html::Textarea>::new();
    if exact {
        autocorrect_off_area(node);
    }
    focus_when_mounted!(autofocus, node);
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    let first = bind.value.get_untracked();
    let frame = Frame {
        label,
        id: id.clone(),
        help,
        error,
        required,
        class,
        hide_label: false,
        aside: label_aside,
    };
    frame.around(view! {
            <textarea
                node_ref=node
                id=id
                name=move || name.get()
                class="input"
                class:grow=grow
                rows=if grow { 1 } else { rows }
                autocomplete=exact.then_some("off")
                autocapitalize=exact.then_some("none")
                spellcheck=exact.then_some("false")
                maxlength=maxlength
                inputmode=move || inputmode.get()
                enterkeyhint=move || enterkeyhint.get()
                autofocus=autofocus
                required=native_required
                disabled=move || disabled.get()
                readonly=move || readonly.get()
                aria-required=required.then_some("true")
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                placeholder=move || placeholder.get()
                prop:value=move || bind.value.get()
                on:input=move |ev| bind.set.run(event_target_value(&ev))
                on:change=change_handler(on_change)
            >
                {first}
            </textarea>
    })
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

/// A group of a [`Select`]'s options: its name (the `<optgroup>`'s label) and its options.
pub type OptionGroup<T> = (String, Vec<(T, String)>);

/// Whether `value` is one of the options in `groups`.
fn in_groups<T: PartialEq>(groups: &[OptionGroup<T>], value: &T) -> bool {
    groups
        .iter()
        .any(|(_, options)| options.iter().any(|(o, _)| o == value))
}

/// One option of a [`Select`]: chosen (attribute and property) while it is the value.
fn option_view<T>(v: T, text: String, value: Signal<Option<T>>) -> impl IntoView
where
    T: Clone + PartialEq + ToString + Send + Sync + 'static,
{
    let mine = v.clone();
    let chosen = move || value.with(|c| c.as_ref() == Some(&mine));
    view! {
        <option value=v.to_string() selected=chosen.clone() prop:selected=chosen>
            {text}
        </option>
    }
}

/// A select over values of any type that writes itself as text and reads back from it (ids,
/// keys, words). `none` adds an empty first option for "no value" with that text. `groups` lists
/// more options after `options`, each group under its name (`<optgroup>`: stock voices and own
/// voices).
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
    /// Option groups after `options`: `(name, options)`, each an `<optgroup label=name>`.
    #[prop(optional, into)]
    groups: Signal<Vec<OptionGroup<T>>>,
    /// The label for a screen reader only (`.sr-only`): a row of selects under a heading that
    /// already names them.
    #[prop(optional)]
    hide_label: bool,
    /// The focus goes to the select once it is in the page.
    #[prop(optional)]
    autofocus: bool,
    /// The browser's own check of a required choice as well ([`TextField`]).
    #[prop(optional)]
    native_required: bool,
    /// A small control of the app's beside the label ([`Field`]).
    #[prop(optional, into)]
    label_aside: Option<ViewFn>,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + FromStr + Send + Sync + 'static,
{
    let id = control_id(id);
    let required = required || native_required;
    let node = NodeRef::<leptos::html::Select>::new();
    focus_when_mounted!(autofocus, node);
    let control_id = id.clone();
    let described = move || described_by(&control_id, help.get().is_some(), error.get().is_some());
    let value = bind.value;
    // Tracks the value as well: a value the app sets later that is not among the options (nor
    // in a group) is listed then too (the list is keyed, so a re-run keeps the other options'
    // nodes).
    let listed = move || {
        let current = value.get();
        let grouped = groups.with(|g| current.as_ref().is_some_and(|v| in_groups(g, v)));
        select_options(options.get(), current.as_ref().filter(|_| !grouped))
    };
    let grouped = move || {
        groups
            .get()
            .into_iter()
            .map(|(name, list)| {
                view! {
                    <optgroup label=name>
                        {list
                            .into_iter()
                            .map(|(v, text)| option_view(v, text, value))
                            .collect_view()}
                    </optgroup>
                }
            })
            .collect_view()
    };
    let frame = Frame {
        label,
        id: id.clone(),
        help,
        error,
        required,
        class,
        hide_label,
        aside: label_aside,
    };
    frame.around(view! {
            <select
                node_ref=node
                id=id
                name=move || name.get()
                class="input"
                autofocus=autofocus
                required=native_required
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
                    children=move |(v, text)| option_view(v, text, value)
                />
                {grouped}
            </select>
    })
}

/// A checkbox with its label on one line (a 44 px target); with `switch` it shows as a switch
/// (`role="switch"`, the same checkbox underneath, so keyboard and screen reader work as for a
/// checkbox). A label that holds markup (a formula with a subscript) is the checkbox's children,
/// in place of `label`: `<Checkbox bind=done>"H"<sub>"2"</sub>"O"</Checkbox>`.
#[component]
pub fn Checkbox(
    /// The label's text; the children take its place when there are any.
    #[prop(optional, into)]
    label: Signal<String>,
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
    /// The browser's own check as well (the native `required`; implies `required`): for a form
    /// that posts and is answered with a redirect.
    #[prop(optional)]
    native_required: bool,
    /// The focus goes to the box once it is in the page.
    #[prop(optional)]
    autofocus: bool,
    /// The label as markup, in place of `label`.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let id = control_id(id);
    let required = required || native_required;
    let node = NodeRef::<leptos::html::Input>::new();
    focus_when_mounted!(autofocus, node);
    let (hint_id, problem_id) = (help_id(&id), error_id(&id));
    let described = {
        let id = id.clone();
        move || described_by(&id, help.get().is_some(), error.get().is_some())
    };
    let checked = move || bind.value.get();
    let text = match children {
        Some(children) => children(),
        None => view! { {move || label.get()} }.into_any(),
    };
    view! {
        <div class=root_class("field-group", class)>
            <label class="check-line" class:toggle=switch>
                <input
                    node_ref=node
                    id=id
                    name=move || name.get()
                    type="checkbox"
                    role=switch.then_some("switch")
                    checked=checked
                    prop:checked=checked
                    autofocus=autofocus
                    required=native_required
                    disabled=move || disabled.get()
                    aria-required=required.then_some("true")
                    aria-invalid=move || error.get().map(|_| "true")
                    aria-describedby=described
                    on:change=move |ev| bind.set.run(event_target_checked(&ev))
                />
                {switch.then(|| view! { <span class="toggle-track" aria-hidden="true"></span> })}
                <span>{text}</span>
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

/// What a [`ColorField`] shows: the colour in `value` when it is one `input type=color` takes
/// (`#rrggbb` or `#rgb`, any case), else `fallback`, else black. `None` for `value` is "automatic".
fn shown_color(value: Option<&str>, fallback: Option<&str>) -> String {
    value
        .and_then(aba_core::contrast::hex_colour)
        .or_else(|| fallback.and_then(aba_core::contrast::hex_colour))
        .unwrap_or_else(|| "#000000".to_string())
}

/// The name of a colour field's "automatic" box in a form post: the field's name and `_auto`.
fn automatic_name(name: Option<String>) -> Option<String> {
    name.filter(|n| !n.is_empty()).map(|n| format!("{n}_auto"))
}

/// A colour in the field frame (0.9.0): a label, the browser's colour input, and, with `automatic`,
/// a box "Automatic" for a colour the app derives itself. `bind` is `Some("#rrggbb")` for a chosen
/// colour and `None` for automatic; while it is `None` the input shows `fallback` (the colour the
/// app derives, black without one). Picking a colour sets the bind; ticking "Automatic" sets it to
/// `None`, and unticking gives the colour picked last (the fallback before any). Help and error
/// lines as the other fields have them. In a form post the input is `name` and the box
/// `name_auto`.
///
/// ```ignore
/// <ColorField label="Accent colour" bind=accent automatic=true fallback=derived_from_name />
/// ```
#[component]
pub fn ColorField(
    #[prop(into)] label: Signal<String>,
    /// The chosen colour (`#rrggbb`), or `None` for automatic.
    #[prop(into)]
    bind: Bind<Option<String>>,
    /// Offers the "Automatic" box (the built-in text, or `automatic_label`).
    #[prop(optional)]
    automatic: bool,
    /// The box's text; setting it offers the box too.
    #[prop(optional, into)]
    automatic_label: MaybeProp<String>,
    /// The colour the input shows while the bind is `None`; black by default.
    #[prop(optional, into)]
    fallback: MaybeProp<String>,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// The input's name in a form post (the box gets `<name>_auto`).
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// The input's id; a generated one by default.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// More classes on the group, for the app's layout.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let id = control_id(id);
    let auto_text = text_or(automatic_label, |t| t.existing.color_automatic);
    let offer = automatic || automatic_label.get_untracked().is_some();
    let group = Signal::derive(move || {
        Some(match class.get().filter(|c| !c.trim().is_empty()) {
            Some(more) => format!("color-field {more}"),
            None => "color-field".to_string(),
        })
    });
    // The colour picked last, for the box to give back when it is unticked.
    let last = StoredValue::new(bind.value.get_untracked());
    let shown = move || {
        shown_color(
            bind.value
                .with(|c| c.as_deref().map(str::to_string))
                .as_deref(),
            fallback.get().as_deref(),
        )
    };
    let described = {
        let id = id.clone();
        move || described_by(&id, help.get().is_some(), error.get().is_some())
    };
    let is_auto = move || bind.value.with(Option::is_none);
    let auto_id = format!("{id}-auto");
    let frame = Frame {
        label,
        id: id.clone(),
        help,
        error,
        required: false,
        class: group.into(),
        hide_label: false,
        aside: None,
    };
    frame.around(view! {
        <div class="color-row">
            <input
                id=id.clone()
                name=move || name.get()
                class="color-input"
                type="color"
                value=shown
                prop:value=shown
                disabled=move || disabled.get()
                aria-invalid=move || error.get().map(|_| "true")
                aria-describedby=described
                on:input=move |ev| {
                    let picked = shown_color(Some(&event_target_value(&ev)), None);
                    last.set_value(Some(picked.clone()));
                    bind.set.run(Some(picked));
                }
            />
            {offer
                .then(|| {
                    let auto_name = move || automatic_name(name.get());
                    view! {
                        <label class="check-line color-auto">
                            <input
                                id=auto_id.clone()
                                name=auto_name
                                type="checkbox"
                                checked=is_auto
                                prop:checked=is_auto
                                disabled=move || disabled.get()
                                on:change=move |ev| {
                                    if event_target_checked(&ev) {
                                        // The colour the app set after the mount counts as the
                                        // one picked last, so unticking gives it back.
                                        if let Some(now) = bind.value.get_untracked() {
                                            last.set_value(Some(now));
                                        }
                                        bind.set.run(None);
                                    } else {
                                        let back = last
                                            .get_value()
                                            .unwrap_or_else(|| {
                                                shown_color(None, fallback.get_untracked().as_deref())
                                            });
                                        bind.set.run(Some(back));
                                    }
                                }
                            />
                            <span>{move || auto_text.get()}</span>
                        </label>
                    }
                })}
        </div>
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_field_shows_the_chosen_colour_else_the_fallback_else_black() {
        assert_eq!(shown_color(Some("#2F6B3A"), Some("#ffffff")), "#2f6b3a");
        assert_eq!(shown_color(None, Some("#ABC")), "#aabbcc");
        assert_eq!(shown_color(Some("green"), Some("#ffffff")), "#ffffff");
        assert_eq!(shown_color(None, None), "#000000");
        assert_eq!(shown_color(None, Some("nonsense")), "#000000");
    }

    #[test]
    fn the_automatic_box_posts_under_the_fields_name() {
        assert_eq!(
            automatic_name(Some("accent".into())).as_deref(),
            Some("accent_auto")
        );
        assert_eq!(automatic_name(Some(String::new())), None);
        assert_eq!(automatic_name(None), None);
    }

    fn keys(text: &str, up: bool, times: u32, by: f64, lo: Option<f64>, hi: Option<f64>) -> String {
        step_text(text, up, times, by, lo, hi, false).unwrap_or_else(|| "none".to_string())
    }

    #[test]
    fn an_arrow_key_steps_the_text_by_one_step() {
        assert_eq!(keys("5", true, 1, 1.0, None, None), "6");
        assert_eq!(keys("5", false, 1, 1.0, None, None), "4");
        assert_eq!(keys("5", true, 1, 0.5, None, None), "5.5");
        assert_eq!(keys("72.5", false, 1, 2.5, None, None), "70");
        // Shift: ten steps.
        assert_eq!(keys("5", true, 10, 1.0, None, None), "15");
        assert_eq!(keys("20", true, 10, 2.5, None, None), "45");
        // A step that is not a float's friend lands exactly.
        assert_eq!(keys("0.2", true, 1, 0.1, None, None), "0.3");
    }

    #[test]
    fn an_arrow_key_keeps_the_separator_the_person_typed() {
        assert_eq!(keys("2,5", true, 1, 1.0, None, None), "3,5");
        assert_eq!(keys("2,5", false, 1, 0.25, None, None), "2,25");
        assert_eq!(keys("2.5", true, 1, 1.0, None, None), "3.5");
        // The typed decimals stay: 2,25 up by a whole step is 3,25, not 3.
        assert_eq!(keys("2,25", true, 1, 1.0, None, None), "3,25");
        // No separator typed: the page's language decides.
        assert_eq!(
            step_text("2", true, 1, 0.5, None, None, true).unwrap(),
            "2,5"
        );
        assert_eq!(
            step_text("2", true, 1, 0.5, None, None, false).unwrap(),
            "2.5"
        );
        assert_eq!(step_text("2", true, 1, 1.0, None, None, true).unwrap(), "3");
    }

    #[test]
    fn an_arrow_key_clamps_to_the_range() {
        assert_eq!(keys("9", true, 1, 5.0, Some(0.0), Some(10.0)), "10");
        assert_eq!(keys("10", true, 1, 5.0, Some(0.0), Some(10.0)), "none");
        assert_eq!(keys("3", false, 10, 1.0, Some(0.0), Some(10.0)), "0");
        assert_eq!(keys("0", false, 1, 1.0, Some(0.0), Some(10.0)), "none");
        // A value outside the range comes back in.
        assert_eq!(keys("500", true, 1, 1.0, Some(0.0), Some(100.0)), "100");
        assert_eq!(keys("500", false, 1, 1.0, Some(0.0), Some(100.0)), "100");
        assert_eq!(keys("-4", true, 1, 1.0, Some(0.0), None), "0");
        // An upside-down range is no range.
        assert_eq!(keys("5", true, 1, 1.0, Some(9.0), Some(1.0)), "6");
        assert_eq!(keys("-2", false, 1, 1.0, None, None), "-3");
    }

    #[test]
    fn an_arrow_key_starts_an_empty_field_from_zero() {
        assert_eq!(keys("", true, 1, 1.0, None, None), "1");
        assert_eq!(keys("", true, 1, 1.0, Some(5.0), None), "5");
        assert_eq!(keys("  ", false, 1, 1.0, None, None), "-1");
        assert_eq!(keys("-", true, 1, 1.0, None, None), "1");
        assert_eq!(keys("", false, 1, 1.0, Some(0.0), None), "none");
        assert_eq!(keys("abc", true, 1, 1.0, None, None), "none");
        assert_eq!(keys(".", true, 1, 1.0, None, None), "none");
        assert_eq!(keys("3,", true, 1, 1.0, None, None), "4");
    }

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
    fn a_value_in_a_group_is_not_listed_again_in_front() {
        let groups = vec![
            ("Stock".to_string(), vec![(2_i64, "Alto".to_string())]),
            ("Own".to_string(), vec![(7, "Mine".to_string())]),
        ];
        assert!(in_groups(&groups, &7) && in_groups(&groups, &2));
        assert!(!in_groups(&groups, &1));
        assert!(!in_groups(&[], &1));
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

    #[test]
    fn a_whole_number_field_wants_a_whole_step() {
        // no step, a whole step, a decimal field with any step
        assert!(step_fits(false, None));
        assert!(step_fits(false, Some(1.0)));
        assert!(step_fits(false, Some(5.0)));
        assert!(step_fits(true, Some(0.5)));
        // a fractional step on a whole-number field is refused
        assert!(!step_fits(false, Some(0.5)));
        assert!(!step_fits(false, Some(2.25)));
        // a step the field reads as 1 anyway is not a mistake of this kind
        assert!(step_fits(false, Some(0.0)));
        assert!(step_fits(false, Some(-0.5)));
        assert!(step_fits(false, Some(f64::NAN)));
    }
}
