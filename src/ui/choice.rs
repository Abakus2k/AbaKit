//! Choices a plain form can make (markup contract, section 2): chips that filter or choose and a
//! group of large radio choices, all native inputs (checkbox, radio) inside a form: Tab and the
//! arrow keys, Space and the form's own submit are the browser's, so the page needs no script and
//! the look comes from `:checked` and `:focus-visible` in the stylesheet. And the star rating that
//! only shows (the one the person sets would need a script to follow a click: no twin).

use aba_core::{Icon, Lang, fill, texts};
use maud::{Markup, Render, html};

use super::icon::icon;

// ---- chips that act ---------------------------------------------------------------------------

/// One chip of a [`link_chips`] bar.
#[derive(Debug, Clone)]
pub struct LinkChip {
    text: String,
    href: String,
    current: bool,
}

impl LinkChip {
    pub fn new(text: impl Into<String>, href: impl Into<String>) -> LinkChip {
        LinkChip {
            text: text.into(),
            href: href.into(),
            current: false,
        }
    }

    /// The page the person is on (`aria-current="page"`).
    pub fn current(mut self, current: bool) -> LinkChip {
        self.current = current;
        self
    }
}

/// Links as chips (`nav.chips > a.chip`), named `label` for a screen reader: categories, a
/// filter that is a page of its own.
///
/// ```
/// use aba_kit::ui::{LinkChip, link_chips};
///
/// let bar = link_chips("Categories", [LinkChip::new("Soup", "/c/soup").current(true)]);
/// assert!(bar.into_string().contains(r#"<a class="chip" href="/c/soup" aria-current="page">Soup</a>"#));
/// ```
pub fn link_chips(label: &str, items: impl IntoIterator<Item = LinkChip>) -> Markup {
    html! {
        nav class="chips" aria-label=(label) {
            @for chip in items {
                a class="chip" href=(chip.href) aria-current=[chip.current.then_some("page")] { (chip.text) }
            }
        }
    }
}

/// One chip of [`check_chips`] and [`radio_chips`]: the value the form sends, the text, and
/// whether it is chosen.
#[derive(Debug, Clone)]
pub struct ChoiceChip {
    value: String,
    text: String,
    checked: bool,
}

impl ChoiceChip {
    pub fn new(value: impl Into<String>, text: impl Into<String>) -> ChoiceChip {
        ChoiceChip {
            value: value.into(),
            text: text.into(),
            checked: false,
        }
    }

    pub fn checked(mut self, checked: bool) -> ChoiceChip {
        self.checked = checked;
        self
    }
}

fn input_chips(kind: &str, legend: &str, name: &str, items: Vec<ChoiceChip>) -> Markup {
    html! {
        fieldset class="chips" {
            legend class="sr-only" { (legend) }
            @for chip in items {
                label class="chip" {
                    input class="chip-input" type=(kind) name=(name) value=(chip.value) checked[chip.checked];
                    span { (chip.text) }
                }
            }
        }
    }
}

/// Several of a few, as checkboxes (a filter): `fieldset.chips` named `legend`, every chip sends
/// `name=value` when it is checked.
///
/// ```
/// use aba_kit::ui::{ChoiceChip, check_chips};
///
/// let html = check_chips("Diet", "diet", [ChoiceChip::new("veg", "Vegetarian").checked(true)]);
/// assert!(html.into_string().contains(r#"type="checkbox" name="diet" value="veg" checked"#));
/// ```
pub fn check_chips(
    legend: &str,
    name: &str,
    items: impl IntoIterator<Item = ChoiceChip>,
) -> Markup {
    input_chips("checkbox", legend, name, items.into_iter().collect())
}

/// One of a few, as radio buttons (the arrow keys move inside the group).
pub fn radio_chips(
    legend: &str,
    name: &str,
    items: impl IntoIterator<Item = ChoiceChip>,
) -> Markup {
    input_chips("radio", legend, name, items.into_iter().collect())
}

// ---- radio group ------------------------------------------------------------------------------

/// A group of large radio choices (`fieldset.radio-group`), each a title and an optional hint:
/// the choice of a plan, a mood, a size. One tap per choice.
///
/// ```
/// use aba_kit::ui::RadioGroup;
/// use maud::Render;
///
/// let group = RadioGroup::new("Plan", "plan")
///     .option("light", "Light", Some("Three days a week"))
///     .option("full", "Full", None)
///     .value("light")
///     .render()
///     .into_string();
/// assert!(group.contains(r#"<input type="radio" name="plan" value="light" checked>"#));
/// assert!(group.contains("Three days a week"));
/// ```
#[derive(Debug, Clone)]
pub struct RadioGroup {
    legend: String,
    name: String,
    options: Vec<(String, String, Option<String>)>,
    value: Option<String>,
}

impl RadioGroup {
    /// A group named `legend` whose choice is sent as `name`.
    pub fn new(legend: impl Into<String>, name: impl Into<String>) -> RadioGroup {
        RadioGroup {
            legend: legend.into(),
            name: name.into(),
            options: Vec::new(),
            value: None,
        }
    }

    /// A choice: the value the form sends, its title and an optional hint.
    pub fn option(
        mut self,
        value: impl Into<String>,
        title: impl Into<String>,
        hint: Option<&str>,
    ) -> RadioGroup {
        self.options
            .push((value.into(), title.into(), hint.map(str::to_string)));
        self
    }

    /// The chosen value.
    pub fn value(mut self, value: impl Into<String>) -> RadioGroup {
        self.value = Some(value.into());
        self
    }
}

impl Render for RadioGroup {
    fn render(&self) -> Markup {
        html! {
            fieldset class="radio-group" {
                legend { (self.legend) }
                @for (value, title, hint) in &self.options {
                    label class="radio-card" {
                        input type="radio" name=(self.name) value=(value)
                            checked[self.value.as_deref() == Some(value.as_str())];
                        span class="radio-card-text" {
                            span class="radio-card-title" { (title) }
                            @if let Some(hint) = hint { span class="radio-card-hint" { (hint) } }
                        }
                    }
                }
            }
        }
    }
}

// ---- stars ------------------------------------------------------------------------------------

/// A rating that only shows (`span.stars.readonly`): one image named "4 of 5 stars" for a screen
/// reader, `max` stars of which `value` are filled.
///
/// ```
/// use aba_kit::{Lang, ui::stars};
///
/// let html = stars(Lang::English, 4, 5).into_string();
/// assert!(html.contains(r#"role="img" aria-label="4 of 5 stars""#));
/// assert_eq!(html.matches(r#"class="star on""#).count(), 4);
/// ```
pub fn stars(lang: Lang, value: u8, max: u8) -> Markup {
    let value = value.min(max);
    let name = fill(
        texts(lang).widgets.stars_of,
        &[("n", &value.to_string()), ("max", &max.to_string())],
    );
    html! {
        span class="stars readonly" role="img" aria-label=(name) {
            @for n in 1..=max {
                span class=(if n <= value { "star on" } else { "star" }) { (icon(Icon::Star)) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_checked_unless_said() {
        let html = check_chips("Diet", "diet", [ChoiceChip::new("a", "A")]).into_string();
        assert!(!html.contains("checked"), "{html}");
        let html = RadioGroup::new("Plan", "plan")
            .option("a", "A", None)
            .render()
            .into_string();
        assert!(!html.contains("checked"), "{html}");
    }

    #[test]
    fn only_the_current_link_chip_says_so() {
        let html = link_chips(
            "Categories",
            [
                LinkChip::new("Soup", "/s").current(true),
                LinkChip::new("Bread", "/b"),
            ],
        )
        .into_string();
        assert_eq!(html.matches("aria-current").count(), 1, "{html}");
    }

    #[test]
    fn the_stars_are_counted_in_the_pages_language() {
        let de = stars(Lang::German, 2, 5).into_string();
        assert!(de.contains("2 von 5 Sternen"), "{de}");
        assert_eq!(de.matches("star on").count(), 2, "{de}");
    }

    #[test]
    fn a_value_beyond_the_maximum_is_held() {
        let html = stars(Lang::English, 9, 5).into_string();
        assert!(html.contains("5 of 5 stars"), "{html}");
        assert_eq!(html.matches("star on").count(), 5, "{html}");
    }
}
