//! Field rows (markup contract, section 1: TextField, NumberField, Select, TextArea, Checkbox and
//! switch): a label, the control, a help line and an error line, as a plain form posts them.
//!
//! The twins render what aba-ui's fields render: `div.field-group > label.field[for] + control +
//! p.hint + p.field-error[role=alert]`. A required field shows a star and has `aria-required`
//! (not the native `required`: the server checks the value and answers with the problem in
//! `error`, so the browser shows no validation bubble of its own). A form that posts and is
//! answered with a redirect (`?error=<code>`), which cannot hand the typed values back, opts into
//! the browser's own check with [`Field::native_required`]. `aria-describedby` names the lines
//! that are there (the unit, the help, the error). Every control has a `name` for the form post
//! and an `id` (made, or the app's).
//!
//! More, as on aba-ui's fields: [`Field::maxlength`], [`Field::autofocus`], a date's or time's
//! [`Field::min`] and [`Field::max`] (on a number field the range its arrow keys reach, with
//! [`Field::step`] and [`Field::range_hint`]; the keys come from `/aba/aba-number.js`), a phone keyboard ([`Field::inputmode`],
//! [`Field::enterkeyhint`]), option groups ([`Field::group`]), a label only a screen reader reads
//! ([`Field::hide_label`]), a label that holds markup ([`Field::label_markup`]), a control of the
//! app's beside the label ([`Field::label_aside`]), and a native file input ([`Field::file`],
//! maud only: `maud/field-file`).
//!
//! ```
//! use aba_kit::ui::Field;
//! use maud::Render;
//!
//! let field = Field::text("title", "Title").required().value("Soup")
//!     .error("The title is too long.").render().into_string();
//! assert!(field.contains(r#"aria-required="true" aria-invalid="true""#));
//! assert!(field.contains(r#"<p id=""#) && field.contains(r#"role="alert">The title is too long."#));
//! ```

use aba_core::Lang;
use maud::{Markup, Render, html};

use super::util::{error_id, help_id, uid};

/// What kind of control a [`Field`] draws.
#[derive(Debug, Clone)]
enum Control {
    Text {
        input_type: String,
    },
    Number {
        unit: Option<String>,
    },
    Textarea {
        rows: u32,
    },
    Select {
        options: Vec<(String, String)>,
        empty: Option<String>,
        /// `(name, options)`: an `<optgroup>` each, after `options`.
        groups: Vec<(String, Vec<(String, String)>)>,
    },
    Checkbox,
    Switch,
    /// A colour input, with the box "Automatic" when `automatic` holds its text.
    Color {
        automatic: Option<String>,
        fallback: Option<String>,
    },
    File {
        accept: Option<String>,
        multiple: bool,
    },
    Custom(Markup),
}

/// How wide a number field's input is (0.9.0): the whole line (the default), or a short box for a
/// small count. aba-ui's `NumberWidth` is the same three words.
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

/// A form field: a label and its control, with a help line and an error line when it has them.
#[derive(Debug, Clone)]
pub struct Field {
    control: Control,
    name: String,
    label: String,
    id: Option<String>,
    value: Option<String>,
    checked: bool,
    help: Option<String>,
    error: Option<String>,
    required: bool,
    disabled: bool,
    placeholder: Option<String>,
    autocomplete: Option<String>,
    native_required: bool,
    autofocus: bool,
    maxlength: Option<u32>,
    min: Option<String>,
    max: Option<String>,
    step: Option<f64>,
    range_hint: Option<Lang>,
    inputmode: Option<String>,
    enterkeyhint: Option<String>,
    hide_label: bool,
    label_markup: Option<Markup>,
    label_aside: Option<Markup>,
    width: NumberWidth,
}

impl Field {
    fn base(control: Control, name: impl Into<String>, label: impl Into<String>) -> Field {
        Field {
            control,
            name: name.into(),
            label: label.into(),
            id: None,
            value: None,
            checked: false,
            help: None,
            error: None,
            required: false,
            disabled: false,
            placeholder: None,
            autocomplete: None,
            native_required: false,
            autofocus: false,
            maxlength: None,
            min: None,
            max: None,
            step: None,
            range_hint: None,
            inputmode: None,
            enterkeyhint: None,
            hide_label: false,
            label_markup: None,
            label_aside: None,
            width: NumberWidth::Full,
        }
    }

    /// A line of text (`input.input[type=text]`; [`Field::input_type`] makes it an email, a
    /// date, a password).
    pub fn text(name: impl Into<String>, label: impl Into<String>) -> Field {
        Field::base(
            Control::Text {
                input_type: "text".into(),
            },
            name,
            label,
        )
    }

    /// A number: a text input with the decimal keypad (`inputmode="decimal"`), so a comma and a
    /// minus sign are the person's own to type and the server parses them. [`Field::unit`] adds a
    /// suffix (`kg`).
    pub fn number(name: impl Into<String>, label: impl Into<String>) -> Field {
        Field::base(Control::Number { unit: None }, name, label)
    }

    /// Several lines of text (4 rows; [`Field::rows`] changes that).
    pub fn textarea(name: impl Into<String>, label: impl Into<String>) -> Field {
        Field::base(Control::Textarea { rows: 4 }, name, label)
    }

    /// A choice of one: `options` are `(value, text)`; [`Field::value`] is the chosen value and
    /// [`Field::empty_choice`] adds a first option with no value ("None").
    pub fn select<V: Into<String>, T: Into<String>>(
        name: impl Into<String>,
        label: impl Into<String>,
        options: impl IntoIterator<Item = (V, T)>,
    ) -> Field {
        let options = options
            .into_iter()
            .map(|(v, t)| (v.into(), t.into()))
            .collect();
        Field::base(
            Control::Select {
                options,
                empty: None,
                groups: Vec::new(),
            },
            name,
            label,
        )
    }

    /// A file to upload: a native `input.input[type=file]` in the field frame (label, help and
    /// error lines). [`Field::accept`] says which files the picker offers first; the form needs
    /// `enctype="multipart/form-data"`.
    ///
    /// ```
    /// use aba_kit::ui::Field;
    /// use maud::Render;
    ///
    /// let field = Field::file("savefile", "Save file").accept(".json,application/json")
    ///     .native_required().id("f").render().into_string();
    /// assert!(field.contains(r#"type="file" accept=".json,application/json""#));
    /// assert!(field.contains(" required"));
    /// ```
    pub fn file(name: impl Into<String>, label: impl Into<String>) -> Field {
        Field::base(
            Control::File {
                accept: None,
                multiple: false,
            },
            name,
            label,
        )
    }

    /// A colour (0.9.0): the browser's colour input in the field frame, `name` in the post.
    /// [`Field::value`] is the chosen colour (`#rrggbb`, or `#rgb`; it is written lower case with
    /// six digits, and anything else counts as none). With [`Field::automatic`] there is a box
    /// "Automatic" for a colour the app derives itself, posted as `<name>_auto`, ticked while
    /// there is no value; the input then shows [`Field::fallback`] (black by default). aba-ui's
    /// `ColorField` renders the same. Without a script, picking a colour does not untick the
    /// box: the server takes a ticked box as "automatic", whatever the input holds.
    ///
    /// ```
    /// use aba_kit::{Lang, ui::Field};
    /// use maud::Render;
    ///
    /// let field = Field::color("accent", "Accent").id("a").automatic(Lang::English)
    ///     .fallback("#2F6B3A").render().into_string();
    /// assert!(field.contains(r##"type="color" value="#2f6b3a""##));
    /// assert!(field.contains(r#"name="accent_auto" type="checkbox" checked"#));
    /// ```
    pub fn color(name: impl Into<String>, label: impl Into<String>) -> Field {
        Field::base(
            Control::Color {
                automatic: None,
                fallback: None,
            },
            name,
            label,
        )
    }

    /// A colour field's box "Automatic", in the built-in text of `lang`.
    pub fn automatic(self, lang: Lang) -> Field {
        self.automatic_label(aba_core::texts(lang).existing.color_automatic)
    }

    /// A colour field's box, with its own text.
    pub fn automatic_label(mut self, text: impl Into<String>) -> Field {
        if let Control::Color { automatic, .. } = &mut self.control {
            *automatic = Some(text.into());
        }
        self
    }

    /// The colour a colour field's input shows while there is no value (the one the app
    /// derives); black without it.
    pub fn fallback(mut self, color: impl Into<String>) -> Field {
        if let Control::Color { fallback, .. } = &mut self.control {
            *fallback = Some(color.into());
        }
        self
    }

    /// A checkbox with its label on one line (a 44 px target).
    pub fn checkbox(name: impl Into<String>, label: impl Into<String>) -> Field {
        Field::base(Control::Checkbox, name, label)
    }

    /// A checkbox that shows as a switch (`role="switch"`, the same checkbox underneath).
    pub fn switch(name: impl Into<String>, label: impl Into<String>) -> Field {
        Field::base(Control::Switch, name, label)
    }

    /// A control of the app's own inside the field frame: `control` must carry `id` (the label's
    /// `for`) and may use [`describedby`]'s ids.
    pub fn custom(label: impl Into<String>, id: impl Into<String>, control: Markup) -> Field {
        let mut field = Field::base(Control::Custom(control), "", label);
        field.id = Some(id.into());
        field
    }

    /// The control's id (otherwise one is made; a custom control brings its own).
    pub fn id(mut self, id: impl Into<String>) -> Field {
        self.id = Some(id.into());
        self
    }

    /// The value: the text, the number as written, the chosen option's value.
    pub fn value(mut self, value: impl Into<String>) -> Field {
        self.value = Some(value.into());
        self
    }

    /// A checkbox or switch that is on.
    pub fn checked(mut self, checked: bool) -> Field {
        self.checked = checked;
        self
    }

    /// A line of help under the control.
    pub fn help(mut self, help: impl Into<String>) -> Field {
        self.help = Some(help.into());
        self
    }

    /// What is wrong with the value: a line under the control, read out when it appears and
    /// marked on the control (`aria-invalid`).
    pub fn error(mut self, error: impl Into<String>) -> Field {
        self.error = Some(error.into());
        self
    }

    /// Shows the star and sets `aria-required`.
    pub fn required(mut self) -> Field {
        self.required = true;
        self
    }

    pub fn disabled(mut self) -> Field {
        self.disabled = true;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Field {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The `autocomplete` token (`email`, `new-password`, `off`).
    pub fn autocomplete(mut self, token: impl Into<String>) -> Field {
        self.autocomplete = Some(token.into());
        self
    }

    /// A text field's `type` (`email`, `password`, `date`, `time`, `url`, `search`).
    pub fn input_type(mut self, input_type: impl Into<String>) -> Field {
        if let Control::Text {
            input_type: current,
        } = &mut self.control
        {
            *current = input_type.into();
        }
        self
    }

    /// A number field's unit, shown after the control and read as its description.
    pub fn unit(mut self, unit: impl Into<String>) -> Field {
        if let Control::Number { unit: current } = &mut self.control {
            *current = Some(unit.into());
        }
        self
    }

    /// A textarea's number of rows.
    pub fn rows(mut self, rows: u32) -> Field {
        if let Control::Textarea { rows: current } = &mut self.control {
            *current = rows;
        }
        self
    }

    /// A select's first option, the one with no value ("None", "Choose ...").
    pub fn empty_choice(mut self, text: impl Into<String>) -> Field {
        if let Control::Select { empty, .. } = &mut self.control {
            *empty = Some(text.into());
        }
        self
    }

    /// A select's group of options under `label` (`<optgroup>`), after the plain options and the
    /// groups before it; [`Field::value`] may choose an option of any group.
    pub fn group<V: Into<String>, T: Into<String>>(
        mut self,
        label: impl Into<String>,
        options: impl IntoIterator<Item = (V, T)>,
    ) -> Field {
        if let Control::Select { groups, .. } = &mut self.control {
            let options = options
                .into_iter()
                .map(|(v, t)| (v.into(), t.into()))
                .collect();
            groups.push((label.into(), options));
        }
        self
    }

    /// The browser's own check of a required value as well (the native `required`, and the star
    /// and `aria-required` of [`Field::required`]): for a form that posts and is answered with a
    /// redirect, which cannot hand the typed values back.
    pub fn native_required(mut self) -> Field {
        self.required = true;
        self.native_required = true;
        self
    }

    /// The focus on this control when the page loads (`autofocus`; one per page).
    pub fn autofocus(mut self) -> Field {
        self.autofocus = true;
        self
    }

    /// At most `n` characters (a text field, a number or a text area: `maxlength`; the number
    /// since 0.5.2). The server still checks.
    pub fn maxlength(mut self, n: u32) -> Field {
        self.maxlength = Some(n);
        self
    }

    /// How wide a number field's input is (0.9.0): [`NumberWidth::Narrow`] (8 characters) or
    /// [`NumberWidth::Medium`] (16) keep a small count from stretching over a wide screen; the
    /// default is the whole line. The input gets the class `w-narrow` or `w-medium`, never wider
    /// than its row. Only a number field takes it.
    pub fn width(mut self, width: NumberWidth) -> Field {
        self.width = width;
        self
    }

    /// The earliest value of a date or time field (`min`: `YYYY-MM-DD`, `HH:MM`); the browser's
    /// picker offers nothing before it. On a number field the lowest value the arrow keys reach,
    /// written as a number (`"0"`, `"0.5"`; see [`Field::step`]). The server still checks.
    pub fn min(mut self, value: impl Into<String>) -> Field {
        self.min = Some(value.into());
        self
    }

    /// The latest value of a date or time field (`max`); on a number field the highest value the
    /// arrow keys reach.
    pub fn max(mut self, value: impl Into<String>) -> Field {
        self.max = Some(value.into());
        self
    }

    /// A number field's arrow-key step (`data-step`; 1 when only [`Field::min`] or
    /// [`Field::max`] is given). A number field with a step or a range is a `spinbutton`
    /// (`aria-valuemin`, `aria-valuemax`) and the page's `/aba/aba-number.js` (`NUMBER_PATH` of
    /// `aba_kit::theme`, loaded with `defer`) lets ArrowUp and ArrowDown change the number by
    /// one step (Shift: ten), kept within the range, in the separator the person typed. The
    /// same attributes as aba-ui's `NumberField` writes. Without the script the field is the
    /// text field it was; the server still checks the range.
    pub fn step(mut self, step: f64) -> Field {
        self.step = Some(step);
        self
    }

    /// Adds the number field's range as a sentence to its help line ("Between 0 and 500.",
    /// "Zwischen 0 und 500."), in `lang`; nothing without [`Field::min`] or [`Field::max`].
    pub fn range_hint(mut self, lang: Lang) -> Field {
        self.range_hint = Some(lang);
        self
    }

    /// The keyboard a phone shows for a text field or a text area (`inputmode`: `numeric`,
    /// `decimal`, `tel`, `email`, `url`, `search`, `none`).
    pub fn inputmode(mut self, mode: impl Into<String>) -> Field {
        self.inputmode = Some(mode.into());
        self
    }

    /// The label of a phone keyboard's Enter key in a text field or a text area (`enterkeyhint`:
    /// `done`, `go`, `next`, `search`, `send`).
    pub fn enterkeyhint(mut self, hint: impl Into<String>) -> Field {
        self.enterkeyhint = Some(hint.into());
        self
    }

    /// The label for a screen reader only (`label.field.sr-only`): a row of fields under a
    /// heading that already names them. A checkbox or a switch keeps its label line.
    pub fn hide_label(mut self) -> Field {
        self.hide_label = true;
        self
    }

    /// The label as markup in place of its text (a formula with a subscript); escape what is the
    /// person's own.
    pub fn label_markup(mut self, label: impl Render) -> Field {
        self.label_markup = Some(label.render());
        self
    }

    /// A small control of the app's beside the label, at the end of its row (a row editor's
    /// remove button): the label and the aside go into `div.field-head`. Not for a checkbox or a
    /// switch (their label is the whole line).
    pub fn label_aside(mut self, aside: impl Render) -> Field {
        self.label_aside = Some(aside.render());
        self
    }

    /// The files a file field's picker offers first (`accept`: `image/*`, `.json`, a list).
    pub fn accept(mut self, types: impl Into<String>) -> Field {
        if let Control::File { accept, .. } = &mut self.control {
            *accept = Some(types.into());
        }
        self
    }

    /// A file field that takes several files (`multiple`).
    pub fn multiple(mut self) -> Field {
        if let Control::File { multiple, .. } = &mut self.control {
            *multiple = true;
        }
        self
    }
}

/// The ids a control's `aria-describedby` names, in reading order: the unit, the help, the error.
pub fn describedby(id: &str, unit: bool, help: bool, error: bool) -> Option<String> {
    let ids: Vec<String> = [
        unit.then(|| format!("{id}-unit")),
        help.then(|| help_id(id)),
        error.then(|| error_id(id)),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!ids.is_empty()).then(|| ids.join(" "))
}

impl Render for Field {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("f"));
        let unit = match &self.control {
            Control::Number { unit } => unit.as_deref(),
            _ => None,
        };
        let stepping = matches!(self.control, Control::Number { .. })
            && (self.step.is_some() || self.min.is_some() || self.max.is_some());
        let help_text = match (&self.help, self.range_hint) {
            (help, Some(lang)) if matches!(self.control, Control::Number { .. }) => {
                let limit = |text: &Option<String>| text.as_deref()?.trim().parse::<f64>().ok();
                match (
                    help,
                    aba_core::format::range(lang, limit(&self.min), limit(&self.max)),
                ) {
                    (Some(help), Some(range)) => Some(format!("{help} {range}")),
                    (help, range) => help.clone().or(range),
                }
            }
            (help, _) => help.clone(),
        };
        let described = describedby(
            &id,
            unit.is_some(),
            help_text.is_some(),
            self.error.is_some(),
        );
        let required = self.required.then_some("true");
        let invalid = self.error.is_some().then_some("true");
        let value = self.value.as_deref();
        let name = self.name.as_str();
        let placeholder = self.placeholder.as_deref();
        let autocomplete = self.autocomplete.as_deref();
        let toggle_like = matches!(self.control, Control::Checkbox | Control::Switch);
        let (native, focus) = (self.native_required, self.autofocus);
        let label_text = match &self.label_markup {
            Some(markup) => markup.clone(),
            None => html! { (self.label) },
        };

        let lines = html! {
            @if let Some(help) = &help_text { p id=(help_id(&id)) class="hint" { (help) } }
            @if let Some(error) = &self.error {
                p id=(error_id(&id)) class="field-error" role="alert" { (error) }
            }
        };
        let label = html! {
            label class=(if self.hide_label { "field sr-only" } else { "field" }) for=(id) {
                (label_text)
                @if self.required { span class="req" aria-hidden="true" { " *" } }
            }
        };
        let head = match &self.label_aside {
            Some(aside) => html! {
                div class="field-head" { (label) div class="field-aside" { (aside) } }
            },
            None => label,
        };

        let colour = matches!(self.control, Control::Color { .. });
        html! {
            div class=(if colour { "field-group color-field" } else { "field-group" }) {
                @if !toggle_like { (head) }
                @match &self.control {
                    Control::Text { input_type } => {
                        input id=(id) name=(name) class="input" type=(input_type) value=[value]
                            placeholder=[placeholder] autocomplete=[autocomplete]
                            maxlength=[self.maxlength] min=[self.min.as_deref()]
                            max=[self.max.as_deref()] inputmode=[self.inputmode.as_deref()]
                            enterkeyhint=[self.enterkeyhint.as_deref()] autofocus[focus]
                            required[native] aria-required=[required] aria-invalid=[invalid]
                            aria-describedby=[described] disabled[self.disabled];
                    }
                    Control::Number { unit } => {
                        div class="input-unit" {
                            input id=(id) name=(name) class=(self.width.class()) type="text"
                                role=[stepping.then_some("spinbutton")]
                                aria-valuemin=[self.min.as_deref()]
                                aria-valuemax=[self.max.as_deref()]
                                data-step=[self.step.map(|step| step.to_string())]
                                inputmode="decimal"
                                autocomplete=(autocomplete.unwrap_or("off")) value=[value]
                                placeholder=[placeholder] maxlength=[self.maxlength]
                                autofocus[focus] required[native]
                                aria-required=[required] aria-invalid=[invalid]
                                aria-describedby=[described] disabled[self.disabled];
                            @if let Some(unit) = unit {
                                span id={ (id) "-unit" } class="unit" { (unit) }
                            }
                        }
                    }
                    Control::Textarea { rows } => {
                        // The parser drops one newline right after the tag: write one, so a value
                        // that starts with a newline keeps it.
                        textarea id=(id) name=(name) class="input" rows=(rows)
                            placeholder=[placeholder] maxlength=[self.maxlength]
                            inputmode=[self.inputmode.as_deref()]
                            enterkeyhint=[self.enterkeyhint.as_deref()] autofocus[focus] required[native] aria-required=[required]
                            aria-invalid=[invalid] aria-describedby=[described]
                            disabled[self.disabled] { "\n" (value.unwrap_or("")) }
                    }
                    Control::Select { options, empty, groups } => {
                        select id=(id) name=(name) class="input" autofocus[focus]
                            required[native] aria-required=[required]
                            aria-invalid=[invalid] aria-describedby=[described]
                            disabled[self.disabled] {
                            @if let Some(empty) = empty { option value="" { (empty) } }
                            @for (option_value, text) in options {
                                option value=(option_value)
                                    selected[value == Some(option_value.as_str())] { (text) }
                            }
                            @for (group, options) in groups {
                                optgroup label=(group) {
                                    @for (option_value, text) in options {
                                        option value=(option_value)
                                            selected[value == Some(option_value.as_str())] { (text) }
                                    }
                                }
                            }
                        }
                    }
                    Control::Checkbox | Control::Switch => {
                        @let switch = matches!(self.control, Control::Switch);
                        label class=(if switch { "check-line toggle" } else { "check-line" }) {
                            input id=(id) name=(name) type="checkbox"
                                role=[switch.then_some("switch")] checked[self.checked]
                                autofocus[focus] required[native] aria-required=[required]
                                aria-invalid=[invalid] aria-describedby=[described]
                                disabled[self.disabled];
                            @if switch { span class="toggle-track" aria-hidden="true" {} }
                            span { (label_text) }
                        }
                    }
                    Control::Color { automatic, fallback } => {
                        @let shown = value
                            .and_then(aba_core::contrast::hex_colour)
                            .or_else(|| fallback.as_deref().and_then(aba_core::contrast::hex_colour))
                            .unwrap_or_else(|| "#000000".to_string());
                        @let auto = value.and_then(aba_core::contrast::hex_colour).is_none();
                        div class="color-row" {
                            input id=(id) name=(name) class="color-input" type="color"
                                value=(shown) autofocus[focus] aria-invalid=[invalid]
                                aria-describedby=[described] disabled[self.disabled];
                            @if let Some(text) = automatic {
                                label class="check-line color-auto" {
                                    input id={ (id) "-auto" } name={ (name) "_auto" }
                                        type="checkbox" checked[auto] disabled[self.disabled];
                                    span { (text) }
                                }
                            }
                        }
                    }
                    Control::File { accept, multiple } => {
                        input id=(id) name=(name) class="input" type="file" accept=[accept]
                            multiple[*multiple] autofocus[focus] required[native]
                            aria-required=[required] aria-invalid=[invalid]
                            aria-describedby=[described] disabled[self.disabled];
                    }
                    Control::Custom(control) => { (control) }
                }
                (lines)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describedby_lists_the_lines_that_exist_in_reading_order() {
        assert_eq!(describedby("f", false, false, false), None);
        assert_eq!(
            describedby("f", true, false, false).as_deref(),
            Some("f-unit")
        );
        assert_eq!(
            describedby("f", true, true, true).as_deref(),
            Some("f-unit f-help f-error")
        );
        assert_eq!(
            describedby("f", false, false, true).as_deref(),
            Some("f-error")
        );
    }

    #[test]
    fn a_plain_field_has_no_attributes_it_does_not_need() {
        let html = Field::text("title", "Title").id("t").render().into_string();
        assert_eq!(
            html,
            r#"<div class="field-group"><label class="field" for="t">Title</label><input id="t" name="title" class="input" type="text"></div>"#
        );
    }

    #[test]
    fn the_required_star_is_not_read_and_the_browser_does_not_validate() {
        let html = Field::text("t", "T").required().render().into_string();
        assert!(
            html.contains(r#"<span class="req" aria-hidden="true"> *</span>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"aria-required="true""#) && !html.contains(" required"),
            "{html}"
        );
    }

    #[test]
    fn an_error_is_marked_and_announced() {
        let html = Field::text("t", "T")
            .id("t")
            .error("Too long.")
            .render()
            .into_string();
        assert!(
            html.contains(r#"aria-invalid="true" aria-describedby="t-error""#),
            "{html}"
        );
        assert!(
            html.contains(r#"<p id="t-error" class="field-error" role="alert">Too long.</p>"#),
            "{html}"
        );
    }

    #[test]
    fn values_and_texts_are_escaped() {
        let html = Field::text("t", "A & B")
            .value(r#"x" onfocus="y"#)
            .render()
            .into_string();
        assert!(
            html.contains("A &amp; B") && html.contains("&quot; onfocus=&quot;"),
            "{html}"
        );
        assert!(!html.contains(r#"" onfocus=""#), "{html}");
    }

    #[test]
    fn a_number_field_with_a_step_or_a_range_is_a_spinbutton() {
        let html = Field::number("w", "Weight")
            .step(0.25)
            .min("0")
            .max("500")
            .render()
            .into_string();
        assert!(html.contains(r#"role="spinbutton""#), "{html}");
        assert!(
            html.contains(r#"aria-valuemin="0" aria-valuemax="500" data-step="0.25""#),
            "{html}"
        );
        // A range alone steps by one: no data-step, the script's default.
        let ranged = Field::number("n", "N").max("12").render().into_string();
        assert!(ranged.contains(r#"role="spinbutton""#), "{ranged}");
        assert!(ranged.contains(r#"aria-valuemax="12""#), "{ranged}");
        assert!(!ranged.contains("data-step"), "{ranged}");
        // A whole step is written without a point.
        let whole = Field::number("n", "N").step(1.0).render().into_string();
        assert!(whole.contains(r#"data-step="1""#), "{whole}");
        // Without any of them the field is what it was.
        let plain = Field::number("n", "N").render().into_string();
        for word in ["role=", "aria-value", "data-"] {
            assert!(!plain.contains(word), "{plain}");
        }
        // A date field keeps its own min and max.
        let day = Field::text("d", "Day")
            .input_type("date")
            .min("2026-03-01")
            .render()
            .into_string();
        assert!(
            !day.contains("spinbutton") && !day.contains("data-"),
            "{day}"
        );
    }

    #[test]
    fn a_number_field_may_show_its_range_in_the_help_line() {
        let field = |lang| {
            Field::number("w", "Weight")
                .id("w")
                .min("0")
                .max("500")
                .range_hint(lang)
        };
        let en = field(Lang::English).render().into_string();
        assert!(
            en.contains(r#"<p id="w-help" class="hint">Between 0 and 500.</p>"#),
            "{en}"
        );
        assert!(en.contains(r#"aria-describedby="w-help""#), "{en}");
        let de = field(Lang::German).render().into_string();
        assert!(de.contains(">Zwischen 0 und 500.</p>"), "{de}");
        // The app's own help comes first.
        let both = field(Lang::English)
            .help("Your body weight.")
            .render()
            .into_string();
        assert!(
            both.contains(">Your body weight. Between 0 and 500.</p>"),
            "{both}"
        );
        // No limit: no sentence. Not a number field: none either.
        let none = Field::number("w", "Weight")
            .range_hint(Lang::English)
            .render()
            .into_string();
        assert!(!none.contains("class=\"hint\""), "{none}");
        let text = Field::text("t", "T")
            .min("2026-03-01")
            .range_hint(Lang::English)
            .render()
            .into_string();
        assert!(!text.contains("class=\"hint\""), "{text}");
    }

    #[test]
    fn a_number_field_keeps_a_minus_sign_and_a_comma_and_has_its_unit_described() {
        let html = Field::number("change", "Change")
            .id("c")
            .value("-2,5")
            .unit("kg")
            .render()
            .into_string();
        assert!(
            html.contains(r#"inputmode="decimal""#) && html.contains(r#"value="-2,5""#),
            "{html}"
        );
        assert!(html.contains(r#"aria-describedby="c-unit""#), "{html}");
        assert!(
            html.contains(r#"<span id="c-unit" class="unit">kg</span>"#),
            "{html}"
        );
    }

    #[test]
    fn a_select_marks_the_chosen_option_and_may_start_empty() {
        let html = Field::select("place", "Place", [("1", "Home"), ("2", "Work")])
            .value("2")
            .empty_choice("None")
            .render()
            .into_string();
        assert!(html.contains(r#"<option value="">None</option>"#), "{html}");
        assert!(
            html.contains(r#"<option value="2" selected>Work</option>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<option value="1">Home</option>"#),
            "{html}"
        );
    }

    #[test]
    fn a_textarea_keeps_a_leading_newline_and_escapes() {
        let html = Field::textarea("n", "Notes")
            .value("\n<b>")
            .render()
            .into_string();
        assert!(
            html.contains("rows=\"4\">\n\n&lt;b&gt;</textarea>"),
            "{html}"
        );
    }

    #[test]
    fn a_switch_is_a_checkbox_with_a_role_and_a_track() {
        let on = Field::switch("remind", "Remind me")
            .checked(true)
            .help("x")
            .id("r")
            .render()
            .into_string();
        assert!(
            on.contains(r#"role="switch" checked aria-describedby="r-help""#),
            "{on}"
        );
        assert!(
            on.contains(r#"<span class="toggle-track" aria-hidden="true"></span>"#),
            "{on}"
        );
        let plain = Field::checkbox("agree", "Agree").render().into_string();
        assert!(
            !plain.contains("role=") && !plain.contains("toggle"),
            "{plain}"
        );
        assert!(!plain.contains("checked"), "{plain}");
    }

    #[test]
    fn a_custom_control_gets_the_frame() {
        let control = html! { input id="d" name="day" type="date"; };
        let html = Field::custom("Day", "d", control)
            .help("When.")
            .render()
            .into_string();
        assert!(
            html.contains(r#"<label class="field" for="d">Day</label>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<p id="d-help" class="hint">When.</p>"#),
            "{html}"
        );
    }

    #[test]
    fn a_text_field_takes_limits_a_keyboard_and_the_focus() {
        let html = Field::text("due", "Due")
            .id("d")
            .input_type("date")
            .min("2026-03-01")
            .max("2026-12-31")
            .render()
            .into_string();
        assert!(
            html.contains(r#"type="date" min="2026-03-01" max="2026-12-31">"#),
            "{html}"
        );
        let html = Field::text("code", "Code")
            .id("c")
            .maxlength(6)
            .inputmode("numeric")
            .enterkeyhint("go")
            .autofocus()
            .render()
            .into_string();
        assert!(
            html.contains(r#"maxlength="6" inputmode="numeric" enterkeyhint="go" autofocus>"#),
            "{html}"
        );
        let area = Field::textarea("n", "Notes")
            .maxlength(500)
            .autofocus()
            .render()
            .into_string();
        assert!(area.contains(r#"maxlength="500" autofocus"#), "{area}");
        // 0.5.2: a number (a text input with the decimal keypad) keeps its limit too; it wrote
        // none before, so an app took a text field for a number with a limit.
        let number = Field::number("w", "Weight")
            .maxlength(12)
            .render()
            .into_string();
        assert!(
            number.contains(r#"inputmode="decimal" autocomplete="off" maxlength="12">"#),
            "{number}"
        );
        assert!(
            !Field::number("w", "Weight")
                .render()
                .into_string()
                .contains("maxlength"),
            "no limit unless asked"
        );
    }

    #[test]
    fn only_native_required_lets_the_browser_check() {
        for field in [
            Field::text("t", "T"),
            Field::number("n", "N"),
            Field::textarea("a", "A"),
            Field::select("s", "S", [("1", "One")]),
            Field::checkbox("c", "C"),
            Field::file("f", "F"),
        ] {
            let plain = field.clone().required().render().into_string();
            assert!(
                plain.contains(r#"aria-required="true""#) && !plain.contains(" required"),
                "{plain}"
            );
            let native = field.native_required().render().into_string();
            assert!(
                native.contains(r#" required aria-required="true""#),
                "{native}"
            );
        }
    }

    #[test]
    fn a_select_lists_its_groups_after_the_plain_options() {
        let html = Field::select("voice", "Voice", [("auto", "Automatic")])
            .group("Stock", [("alto", "Alto"), ("tenor", "Tenor")])
            .group("Own", [("mine", "Mine")])
            .value("tenor")
            .render()
            .into_string();
        assert!(
            html.contains(concat!(
                r#"<option value="auto">Automatic</option><optgroup label="Stock">"#,
                r#"<option value="alto">Alto</option><option value="tenor" selected>Tenor</option>"#,
                r#"</optgroup><optgroup label="Own"><option value="mine">Mine</option></optgroup>"#
            )),
            "{html}"
        );
        // A group belongs to a select only.
        let text = Field::text("t", "T").group("G", [("1", "One")]).render();
        assert!(!text.into_string().contains("optgroup"));
    }

    #[test]
    fn a_label_can_hide_hold_markup_and_have_an_aside() {
        let hidden = Field::select("r", "Result", [("ok", "Worked")])
            .id("r")
            .hide_label()
            .render()
            .into_string();
        assert!(
            hidden.contains(r#"<label class="field sr-only" for="r">Result</label>"#),
            "{hidden}"
        );
        let formula = Field::checkbox("k", "ignored")
            .label_markup(html! { "H" sub { "2" } "O" })
            .render()
            .into_string();
        assert!(
            formula.contains("<span>H<sub>2</sub>O</span>") && !formula.contains("ignored"),
            "{formula}"
        );
        let aside = Field::text("line", "Line 2")
            .id("l")
            .label_aside(html! { button class="btn" type="button" { "Remove" } })
            .render()
            .into_string();
        assert!(
            aside.contains(concat!(
                r#"<div class="field-head"><label class="field" for="l">Line 2</label>"#,
                r#"<div class="field-aside"><button class="btn" type="button">Remove</button></div></div>"#
            )),
            "{aside}"
        );
    }

    #[test]
    fn a_file_field_is_a_native_input_in_the_frame() {
        let html = Field::file("photos", "Photos")
            .id("p")
            .accept("image/*")
            .multiple()
            .help("Up to ten.")
            .render()
            .into_string();
        assert_eq!(
            html,
            concat!(
                r#"<div class="field-group"><label class="field" for="p">Photos</label>"#,
                r#"<input id="p" name="photos" class="input" type="file" accept="image/*" multiple aria-describedby="p-help">"#,
                r#"<p id="p-help" class="hint">Up to ten.</p></div>"#
            )
        );
    }

    #[test]
    fn a_required_checkbox_says_so_like_its_twin() {
        let html = Field::checkbox("agree", "Agree")
            .id("a")
            .required()
            .error("Tick the box.")
            .render()
            .into_string();
        assert!(
            html.contains(
                r#"aria-required="true" aria-invalid="true" aria-describedby="a-error">"#
            ),
            "{html}"
        );
    }

    #[test]
    fn two_fields_get_two_ids() {
        let id = |html: String| {
            html.split(r#"for=""#)
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .to_string()
        };
        assert_ne!(
            id(Field::text("a", "A").render().into_string()),
            id(Field::text("b", "B").render().into_string())
        );
    }
}
