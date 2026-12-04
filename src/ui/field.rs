//! Field rows (markup contract, section 1: TextField, NumberField, Select, TextArea, Checkbox and
//! switch): a label, the control, a help line and an error line, as a plain form posts them.
//!
//! The twins render what aba-ui's fields render: `div.field-group > label.field[for] + control +
//! p.hint + p.field-error[role=alert]`. A required field shows a star and has `aria-required`
//! (never the native `required`: the server checks the value and answers with the problem in
//! `error`, so the browser shows no validation bubble of its own). `aria-describedby` names the
//! lines that are there (the unit, the help, the error). Every control has a `name` for the form
//! post and an `id` (made, or the app's).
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
    },
    Checkbox,
    Switch,
    Custom(Markup),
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
            },
            name,
            label,
        )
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
        let described = describedby(
            &id,
            unit.is_some(),
            self.help.is_some(),
            self.error.is_some(),
        );
        let required = self.required.then_some("true");
        let invalid = self.error.is_some().then_some("true");
        let value = self.value.as_deref();
        let name = self.name.as_str();
        let placeholder = self.placeholder.as_deref();
        let autocomplete = self.autocomplete.as_deref();
        let toggle_like = matches!(self.control, Control::Checkbox | Control::Switch);

        let lines = html! {
            @if let Some(help) = &self.help { p id=(help_id(&id)) class="hint" { (help) } }
            @if let Some(error) = &self.error {
                p id=(error_id(&id)) class="field-error" role="alert" { (error) }
            }
        };

        html! {
            div class="field-group" {
                @if !toggle_like {
                    label class="field" for=(id) {
                        (self.label)
                        @if self.required { span class="req" aria-hidden="true" { " *" } }
                    }
                }
                @match &self.control {
                    Control::Text { input_type } => {
                        input id=(id) name=(name) class="input" type=(input_type) value=[value]
                            placeholder=[placeholder] autocomplete=[autocomplete]
                            aria-required=[required] aria-invalid=[invalid]
                            aria-describedby=[described] disabled[self.disabled];
                    }
                    Control::Number { unit } => {
                        div class="input-unit" {
                            input id=(id) name=(name) class="input" type="text" inputmode="decimal"
                                autocomplete=(autocomplete.unwrap_or("off")) value=[value]
                                placeholder=[placeholder] aria-required=[required]
                                aria-invalid=[invalid] aria-describedby=[described]
                                disabled[self.disabled];
                            @if let Some(unit) = unit {
                                span id={ (id) "-unit" } class="unit" { (unit) }
                            }
                        }
                    }
                    Control::Textarea { rows } => {
                        // The parser drops one newline right after the tag: write one, so a value
                        // that starts with a newline keeps it.
                        textarea id=(id) name=(name) class="input" rows=(rows)
                            placeholder=[placeholder] aria-required=[required]
                            aria-invalid=[invalid] aria-describedby=[described]
                            disabled[self.disabled] { "\n" (value.unwrap_or("")) }
                    }
                    Control::Select { options, empty } => {
                        select id=(id) name=(name) class="input" aria-required=[required]
                            aria-invalid=[invalid] aria-describedby=[described]
                            disabled[self.disabled] {
                            @if let Some(empty) = empty { option value="" { (empty) } }
                            @for (option_value, text) in options {
                                option value=(option_value)
                                    selected[value == Some(option_value.as_str())] { (text) }
                            }
                        }
                    }
                    Control::Checkbox | Control::Switch => {
                        @let switch = matches!(self.control, Control::Switch);
                        label class=(if switch { "check-line toggle" } else { "check-line" }) {
                            input id=(id) name=(name) type="checkbox"
                                role=[switch.then_some("switch")] checked[self.checked]
                                aria-describedby=[described] disabled[self.disabled];
                            @if switch { span class="toggle-track" aria-hidden="true" {} }
                            span { (self.label) }
                        }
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
