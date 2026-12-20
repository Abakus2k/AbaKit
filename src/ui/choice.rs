//! Choices a plain form can make (markup contract, section 2): chips that filter or choose and a
//! group of large radio choices, all native inputs (checkbox, radio) inside a form: Tab and the
//! arrow keys, Space and the form's own submit are the browser's, so the page needs no script and
//! the look comes from `:checked` and `:focus-visible` in the stylesheet. And the star rating that
//! only shows (the one the person sets would need a script to follow a click: no twin).

use aba_core::{Icon, Lang, fill, texts};
use maud::{Markup, PreEscaped, Render, html};

use super::icon::icon;
use super::util::class_list;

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
/// whether it is chosen; from 0.5.0 also whether it is disabled, a class of the app on its
/// `label.chip` and a tooltip (the input's `title`, which a screen reader reads as the chip's
/// description), as aba-ui's `option_disabled`, `option_class` and `option_title`.
#[derive(Debug, Clone)]
pub struct ChoiceChip {
    value: String,
    text: String,
    checked: bool,
    disabled: bool,
    class: Option<String>,
    title: Option<String>,
    icon: Option<Icon>,
}

impl ChoiceChip {
    pub fn new(value: impl Into<String>, text: impl Into<String>) -> ChoiceChip {
        ChoiceChip {
            value: value.into(),
            text: text.into(),
            checked: false,
            disabled: false,
            class: None,
            title: None,
            icon: None,
        }
    }

    /// An icon before the text (0.9.0), as aba-ui's `option_icon`: the text still names the chip.
    /// In a group made with [`ChoiceChips::icons_only`] the icon is all that shows.
    pub fn icon(mut self, icon: Icon) -> ChoiceChip {
        self.icon = Some(icon);
        self
    }

    pub fn checked(mut self, checked: bool) -> ChoiceChip {
        self.checked = checked;
        self
    }

    /// The chip cannot be switched (0.5.0): it keeps its state, and a disabled input sends
    /// nothing with the form.
    pub fn disabled(mut self, disabled: bool) -> ChoiceChip {
        self.disabled = disabled;
        self
    }

    /// A class of the app on the chip's `label.chip` (0.5.0), to mark it ("off here").
    pub fn class(mut self, class: impl Into<String>) -> ChoiceChip {
        self.class = Some(class.into());
        self
    }

    /// The chip's tooltip and description (0.5.0); a blank text gives none.
    pub fn title(mut self, title: impl Into<String>) -> ChoiceChip {
        self.title = Some(title.into());
        self
    }
}

/// The legend of [`check_chips`] and [`radio_chips`]: a text names the group for a screen reader
/// only (as in 0.4); [`ChipsLegend::shown`] (0.5.0) shows it above the chips, as a field's label.
///
/// ```
/// use aba_kit::ui::{ChipsLegend, ChoiceChip, check_chips};
///
/// let hidden = check_chips("Diet", "diet", [ChoiceChip::new("veg", "Vegetarian")]).into_string();
/// assert!(hidden.contains(r#"<legend class="sr-only">Diet</legend>"#));
/// let shown = check_chips(ChipsLegend::shown("Diet"), "diet", [ChoiceChip::new("veg", "Vegetarian")]);
/// assert!(shown.into_string().contains("<legend>Diet</legend>"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChipsLegend {
    text: String,
    shown: bool,
}

impl ChipsLegend {
    /// A legend for a screen reader only (what a bare text gives).
    pub fn hidden(text: impl Into<String>) -> ChipsLegend {
        ChipsLegend {
            text: text.into(),
            shown: false,
        }
    }

    /// A legend that shows above the chips.
    pub fn shown(text: impl Into<String>) -> ChipsLegend {
        ChipsLegend {
            text: text.into(),
            shown: true,
        }
    }
}

impl From<&str> for ChipsLegend {
    fn from(text: &str) -> ChipsLegend {
        ChipsLegend::hidden(text)
    }
}

impl From<&String> for ChipsLegend {
    fn from(text: &String) -> ChipsLegend {
        ChipsLegend::hidden(text.as_str())
    }
}

impl From<String> for ChipsLegend {
    fn from(text: String) -> ChipsLegend {
        ChipsLegend::hidden(text)
    }
}

/// A group of choosing chips with every option the twin has (0.9.0): [`ChoiceChips::check`] (several
/// of a few) or [`ChoiceChips::radio`] (one of a few), [`ChoiceChips::chip`] for each option, and
/// [`ChoiceChips::icons_only`] for a row of toggles that show only their icon. [`check_chips`] and
/// [`radio_chips`] are this with no icon. It is the twin of aba-ui's `CheckChips` with
/// `option_icon` and `icons_only` (fixtures `widgets/chips-icons` and `widgets/chips-icons-only`),
/// and it needs no script: a form posts the chips as it always did.
///
/// An icon-only chip is a 44 px square (`label.chip.icon-only`); its text stays in the markup as
/// `span.sr-only`, which names it for a screen reader, and the input's `title` is the tooltip: the
/// chip's own [`ChoiceChip::title`], else its text. A chip without an icon in such a group shows
/// nothing but its hidden text, so give every chip one.
///
/// ```
/// use aba_kit::ui::{ChoiceChip, ChoiceChips, Icon};
/// use maud::Render;
///
/// let diet = ChoiceChips::check("Diet", "diet")
///     .icons_only()
///     .chip(ChoiceChip::new("veg", "Vegetarian").icon(Icon::Check).checked(true))
///     .chip(ChoiceChip::new("quick", "Quick").icon(Icon::Clock).title("Under 30 minutes"))
///     .render()
///     .into_string();
/// assert!(diet.contains(r#"<label class="chip icon-only"><input class="chip-input" type="checkbox" name="diet" value="veg" title="Vegetarian" checked>"#));
/// assert!(diet.contains(r#"<span class="sr-only">Quick</span>"#));
/// assert!(diet.contains(r#"title="Under 30 minutes""#));
/// ```
#[derive(Debug, Clone)]
pub struct ChoiceChips {
    kind: &'static str,
    legend: ChipsLegend,
    name: String,
    items: Vec<ChoiceChip>,
    icons_only: bool,
}

impl ChoiceChips {
    fn new(kind: &'static str, legend: impl Into<ChipsLegend>, name: &str) -> ChoiceChips {
        ChoiceChips {
            kind,
            legend: legend.into(),
            name: name.to_owned(),
            items: Vec::new(),
            icons_only: false,
        }
    }

    /// Several of a few, as checkboxes: every chosen chip sends `name=value`.
    pub fn check(legend: impl Into<ChipsLegend>, name: &str) -> ChoiceChips {
        ChoiceChips::new("checkbox", legend, name)
    }

    /// One of a few, as radio buttons.
    pub fn radio(legend: impl Into<ChipsLegend>, name: &str) -> ChoiceChips {
        ChoiceChips::new("radio", legend, name)
    }

    /// Adds an option.
    pub fn chip(mut self, chip: ChoiceChip) -> ChoiceChips {
        self.items.push(chip);
        self
    }

    /// Adds every option of `chips`.
    pub fn chips(mut self, chips: impl IntoIterator<Item = ChoiceChip>) -> ChoiceChips {
        self.items.extend(chips);
        self
    }

    /// Every chip shows its icon only (`label.chip.icon-only`, 44 px square): the text is for a
    /// screen reader, the input's `title` the tooltip.
    pub fn icons_only(mut self) -> ChoiceChips {
        self.icons_only = true;
        self
    }
}

impl Render for ChoiceChips {
    fn render(&self) -> Markup {
        let base = if self.icons_only {
            "chip icon-only"
        } else {
            "chip"
        };
        html! {
            fieldset class="chips" {
                legend class=[(!self.legend.shown).then_some("sr-only")] { (self.legend.text) }
                @for chip in &self.items {
                    @let own_title = chip.title.as_deref().filter(|t| !t.trim().is_empty());
                    // An icon-only chip always has a tooltip: its text.
                    @let title = own_title.or_else(|| self.icons_only.then_some(chip.text.as_str()));
                    label class=(class_list(base, &[chip.class.as_deref()])) {
                        input class="chip-input" type=(self.kind) name=(self.name) value=(chip.value)
                            title=[title] disabled[chip.disabled] checked[chip.checked];
                        @if let Some(which) = chip.icon { (icon(which)) }
                        @if self.icons_only {
                            span class="sr-only" { (chip.text) }
                        } @else {
                            span { (chip.text) }
                        }
                    }
                }
            }
        }
    }
}

/// Several of a few, as checkboxes (a filter): `fieldset.chips` named `legend`, every chip sends
/// `name=value` when it is checked. The legend is a text (for a screen reader only) or a
/// [`ChipsLegend`] (0.5.0: [`ChipsLegend::shown`]).
///
/// ```
/// use aba_kit::ui::{ChoiceChip, check_chips};
///
/// let html = check_chips("Diet", "diet", [ChoiceChip::new("veg", "Vegetarian").checked(true)]);
/// assert!(html.into_string().contains(r#"type="checkbox" name="diet" value="veg" checked"#));
/// ```
pub fn check_chips(
    legend: impl Into<ChipsLegend>,
    name: &str,
    items: impl IntoIterator<Item = ChoiceChip>,
) -> Markup {
    ChoiceChips::check(legend, name).chips(items).render()
}

/// One of a few, as radio buttons (the arrow keys move inside the group, past a disabled chip).
pub fn radio_chips(
    legend: impl Into<ChipsLegend>,
    name: &str,
    items: impl IntoIterator<Item = ChoiceChip>,
) -> Markup {
    ChoiceChips::radio(legend, name).chips(items).render()
}

// ---- radio group ------------------------------------------------------------------------------

/// A group of large radio choices (`fieldset.radio-group`), each a title and an optional hint:
/// the choice of a plan, a mood, a size. One tap per choice. [`RadioGroup::row`] (0.5.0) puts up
/// to six short choices side by side (`fieldset.radio-group.inline`): a scale of 1 to 5 with "low"
/// and "high" as hints, one row that never wraps.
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
    options: Vec<RadioOption>,
    value: Option<String>,
    row: bool,
}

/// One choice of a [`RadioGroup`] with everything it can say about itself (0.5.2), for
/// [`RadioGroup::choice`]: the value the form sends, its title, a hint under the title, its own
/// words for a screen reader, a quiet chosen state and a class of the app. aba-ui's `RadioGroup`
/// has the same as `option_spoken`, `option_quiet` and `option_class`, with the same markup.
///
/// ```
/// use aba_kit::ui::{RadioGroup, RadioOption};
/// use maud::Render;
///
/// let sleep = RadioGroup::new("Sleep", "sleep").row()
///     .choice(RadioOption::new("", "–").spoken("no entry").quiet())
///     .option("1", "1", Some("low"))
///     .value("")
///     .render().into_string();
/// assert!(sleep.contains(r#"<label class="radio-card quiet">"#));
/// assert!(sleep.contains(r#"<span class="radio-card-title" aria-hidden="true">–</span><span class="sr-only">no entry</span>"#));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioOption {
    value: String,
    title: String,
    hint: Option<String>,
    spoken: Option<String>,
    quiet: bool,
    class: Option<String>,
    trailing: Option<String>,
}

impl RadioOption {
    /// A choice: the value the form sends and its title.
    pub fn new(value: impl Into<String>, title: impl Into<String>) -> RadioOption {
        RadioOption {
            value: value.into(),
            title: title.into(),
            hint: None,
            spoken: None,
            quiet: false,
            class: None,
            trailing: None,
        }
    }

    /// A control beside the choice (0.9.0), a play button or a link: it is drawn after the card,
    /// outside its `label`, so a tap on the card does not also press it. The option is then a
    /// `div.radio-option` with the card and a `span.radio-option-trailing`. The stacked form
    /// only (the row form ignores it); give the control a name that says which option it
    /// belongs to. aba-ui's `RadioGroup` has the same as `option_trailing`.
    pub fn trailing(mut self, control: impl Render) -> RadioOption {
        self.trailing = Some(control.render().into_string());
        self
    }

    /// A hint under the title ("low" under 1).
    pub fn hint(mut self, hint: impl Into<String>) -> RadioOption {
        self.hint = Some(hint.into());
        self
    }

    /// The choice's own words for a screen reader, read in place of its title (the title gets
    /// `aria-hidden`, a `span.sr-only` with the words follows it): "no entry" for a "–". A blank
    /// text is none.
    pub fn spoken(mut self, words: impl Into<String>) -> RadioOption {
        self.spoken = Some(words.into());
        self
    }

    /// A choice that is no answer: chosen, it is drawn quiet (`label.radio-card.quiet`), not filled
    /// like an answer.
    pub fn quiet(mut self) -> RadioOption {
        self.quiet = true;
        self
    }

    /// A class of the app on the choice's `label.radio-card`; a blank text is none.
    pub fn class(mut self, class: impl Into<String>) -> RadioOption {
        self.class = Some(class.into());
        self
    }
}

impl RadioGroup {
    /// A group named `legend` whose choice is sent as `name`.
    pub fn new(legend: impl Into<String>, name: impl Into<String>) -> RadioGroup {
        RadioGroup {
            legend: legend.into(),
            name: name.into(),
            options: Vec::new(),
            value: None,
            row: false,
        }
    }

    /// The row form (0.5.0): up to six short choices side by side with equal widths, a hint
    /// under its title, the legend above; the row never wraps. Six fit whole at 320 px even
    /// inside a card with titles of at most two digits and hints of at most about seven letters
    /// ("niedrig"; fewer choices leave room for longer ones).
    ///
    /// ```
    /// use aba_kit::ui::RadioGroup;
    /// use maud::Render;
    ///
    /// let scale = RadioGroup::new("Mood", "mood").row()
    ///     .option("1", "1", Some("low")).option("2", "2", None).option("3", "3", Some("high"))
    ///     .render().into_string();
    /// assert!(scale.starts_with(r#"<fieldset class="radio-group inline"><legend>Mood</legend>"#));
    /// ```
    pub fn row(mut self) -> RadioGroup {
        self.row = true;
        self
    }

    /// A choice: the value the form sends, its title and an optional hint.
    pub fn option(
        self,
        value: impl Into<String>,
        title: impl Into<String>,
        hint: Option<&str>,
    ) -> RadioGroup {
        let option = RadioOption::new(value, title);
        self.choice(match hint {
            Some(hint) => option.hint(hint),
            None => option,
        })
    }

    /// A choice with its own words for a screen reader, a quiet state or the app's class
    /// (0.5.2): a [`RadioOption`].
    pub fn choice(mut self, option: RadioOption) -> RadioGroup {
        self.options.push(option);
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
            fieldset class=(if self.row { "radio-group inline" } else { "radio-group" }) {
                legend { (self.legend) }
                @for option in &self.options {
                    @let spoken = option.spoken.as_deref().filter(|s| !s.trim().is_empty());
                    @let own = if option.quiet { "radio-card quiet" } else { "radio-card" };
                    @let card = html! {
                        label class=(class_list(own, &[option.class.as_deref().map(str::trim)])) {
                            input type="radio" name=(self.name) value=(option.value)
                                checked[self.value.as_deref() == Some(option.value.as_str())];
                            span class="radio-card-text" {
                                span class="radio-card-title" aria-hidden=[spoken.map(|_| "true")] {
                                    (option.title)
                                }
                                @if let Some(words) = spoken { span class="sr-only" { (words) } }
                                @if let Some(hint) = &option.hint {
                                    span class="radio-card-hint" { (hint) }
                                }
                            }
                        }
                    };
                    @match option.trailing.as_ref().filter(|_| !self.row) {
                        Some(control) => {
                            div class="radio-option" {
                                (card)
                                span class="radio-option-trailing" { (PreEscaped(control.as_str())) }
                            }
                        }
                        None => { (card) }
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
    fn a_chip_may_be_disabled_marked_and_described() {
        let html = radio_chips(
            ChipsLegend::shown("Kind"),
            "kind",
            [
                ChoiceChip::new("a", "A")
                    .disabled(true)
                    .class("off")
                    .title("Not here"),
                ChoiceChip::new("b", "B").title("  "),
            ],
        )
        .into_string();
        assert!(html.contains("<legend>Kind</legend>"), "{html}");
        assert!(
            html.contains(r#"<label class="chip off"><input class="chip-input" type="radio" name="kind" value="a" title="Not here" disabled>"#),
            "{html}"
        );
        assert_eq!(
            html.matches("title=").count(),
            1,
            "a blank title is none: {html}"
        );
        assert_eq!(html.matches("disabled").count(), 1, "{html}");
    }

    #[test]
    fn a_legend_is_hidden_from_a_text_and_shown_when_asked() {
        let owned = String::from("Diet");
        for legend in [
            ChipsLegend::from("Diet"),
            ChipsLegend::from(&owned),
            ChipsLegend::from(owned.clone()),
        ] {
            assert_eq!(legend, ChipsLegend::hidden("Diet"));
        }
        assert_ne!(ChipsLegend::shown("Diet"), ChipsLegend::hidden("Diet"));
    }

    #[test]
    fn the_row_form_is_a_second_class() {
        let html = RadioGroup::new("Mood", "mood")
            .row()
            .option("1", "1", Some("low"))
            .render()
            .into_string();
        assert!(
            html.starts_with(r#"<fieldset class="radio-group inline">"#),
            "{html}"
        );
        let stacked = RadioGroup::new("Mood", "mood").render().into_string();
        assert!(
            stacked.starts_with(r#"<fieldset class="radio-group">"#),
            "{stacked}"
        );
    }

    #[test]
    fn a_radio_option_speaks_its_own_words_is_quiet_and_carries_a_class() {
        let html = RadioGroup::new("Sleep", "sleep")
            .choice(RadioOption::new("", "–").spoken("no entry").quiet())
            .choice(RadioOption::new("1", "1").hint("low").class(" late "))
            .choice(RadioOption::new("2", "2").spoken("  ").class(""))
            .value("")
            .render()
            .into_string();
        assert!(
            html.contains(r#"<label class="radio-card quiet"><input type="radio" name="sleep" value="" checked><span class="radio-card-text"><span class="radio-card-title" aria-hidden="true">–</span><span class="sr-only">no entry</span></span></label>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<label class="radio-card late"><input type="radio" name="sleep" value="1"><span class="radio-card-text"><span class="radio-card-title">1</span><span class="radio-card-hint">low</span>"#),
            "{html}"
        );
        // Blank words and a blank class are none: the title is read, the card has its own class.
        assert!(
            html.contains(r#"<label class="radio-card"><input type="radio" name="sleep" value="2"><span class="radio-card-text"><span class="radio-card-title">2</span></span></label>"#),
            "{html}"
        );
        assert_eq!(html.matches("aria-hidden").count(), 1, "{html}");
        // `option` is a choice without the extras.
        assert_eq!(
            RadioGroup::new("A", "a")
                .option("x", "X", Some("y"))
                .render()
                .into_string(),
            RadioGroup::new("A", "a")
                .choice(RadioOption::new("x", "X").hint("y"))
                .render()
                .into_string()
        );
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
