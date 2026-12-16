//! A tooltip and a list of short facts (markup contract, section 2: Tooltip, FactList; 0.8.0): the
//! twins of aba-ui's `Tooltip` and `FactList`, with the same markup and classes, so the stylesheet
//! (`assets/theme/51-tips.css`) styles both.
//!
//! A server-rendered page has no script: the tip shows by CSS alone (`.tip-anchor:hover .tip`,
//! `:focus-within`), at once, centred over the trigger and as wide as `min(20rem, 100vw - 16px)`.
//! It does not flip or slide into the viewport as the Leptos twin does; keep a tip short and put
//! the trigger away from the screen's edge. A trigger that is no control (text, an icon) says
//! [`Tooltip::focusable`], so the keyboard reaches it and a screen reader hears the tip; a trigger
//! that holds a control gives the control `aria-describedby` with [`Tooltip::id`] and
//! [`Tooltip::tip_id`]. The tip holds nothing interactive.

use aba_core::Icon;
use maud::{Markup, Render, html};

use super::badge::BadgeKind;
use super::icon::icon;
use super::util::{class_list, rendered, uid};

/// Where the tip stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TipPlace {
    /// Above the trigger.
    #[default]
    Above,
    /// Below the trigger (`.tip-below`).
    Below,
}

/// A tip on a word, an icon or a control (`span.tip-anchor > trigger + span.tip[role=tooltip]`).
///
/// ```
/// use aba_kit::ui::Tooltip;
/// use maud::Render;
///
/// let html = Tooltip::new("Quick", "Needs about 20 minutes").id("t1").focusable().render();
/// assert_eq!(
///     html.into_string(),
///     r#"<span class="tip-anchor" tabindex="0" aria-describedby="t1">Quick<span class="tip" role="tooltip" id="t1">Needs about 20 minutes</span></span>"#
/// );
/// ```
#[derive(Debug, Clone)]
pub struct Tooltip {
    trigger: Markup,
    tip: Markup,
    place: TipPlace,
    focusable: bool,
    id: String,
    class: Option<String>,
}

impl Tooltip {
    /// A tooltip `tip` on `trigger`; the id of the tip is made up ([`Tooltip::tip_id`]).
    pub fn new(trigger: impl Render, tip: impl Render) -> Tooltip {
        Tooltip {
            trigger: rendered(trigger),
            tip: rendered(tip),
            place: TipPlace::Above,
            focusable: false,
            id: uid("tip"),
            class: None,
        }
    }

    /// Above (the default) or below the trigger.
    pub fn place(mut self, place: TipPlace) -> Tooltip {
        self.place = place;
        self
    }

    /// The trigger is no control (text, an icon): the anchor takes `tabindex="0"` and
    /// `aria-describedby`, so the keyboard reaches it and a screen reader hears the tip.
    pub fn focusable(mut self) -> Tooltip {
        self.focusable = true;
        self
    }

    /// The tip's `id`, to put `aria-describedby` on the control inside the trigger.
    pub fn id(mut self, id: impl Into<String>) -> Tooltip {
        self.id = id.into();
        self
    }

    /// The tip's `id` (made up unless [`Tooltip::id`] set it).
    pub fn tip_id(&self) -> &str {
        &self.id
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Tooltip {
        self.class = Some(class.into());
        self
    }
}

impl Render for Tooltip {
    fn render(&self) -> Markup {
        let below = (self.place == TipPlace::Below).then_some("tip-below");
        html! {
            span class=(class_list("tip-anchor", &[below, self.class.as_deref()]))
                tabindex=[self.focusable.then_some("0")]
                aria-describedby=[self.focusable.then_some(self.id.as_str())] {
                (self.trigger)
                span class="tip" role="tooltip" id=(self.id) { (self.tip) }
            }
        }
    }
}

/// One short fact of a [`FactList`]: a text with an icon, a label and a tone. The label says what
/// the value is ("Time"): it is the item's tooltip and what a screen reader hears before the
/// text. The tone colours the item; the text or icon carries the meaning too.
#[derive(Debug, Clone)]
pub struct Fact {
    text: Markup,
    icon: Option<Icon>,
    label: Option<String>,
    tone: BadgeKind,
}

impl Fact {
    /// A fact that says `text` ("25 min").
    pub fn new(text: impl Render) -> Fact {
        Fact {
            text: rendered(text),
            icon: None,
            label: None,
            tone: BadgeKind::Neutral,
        }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> Fact {
        self.icon = Some(icon);
        self
    }

    /// What the value is: the tooltip and the screen reader's lead ("Time").
    pub fn label(mut self, label: impl Into<String>) -> Fact {
        self.label = Some(label.into());
        self
    }

    /// The tone: neutral (none), ok, warn, danger or info.
    pub fn tone(mut self, tone: BadgeKind) -> Fact {
        self.tone = tone;
        self
    }
}

/// A row of short facts that wraps (`ul.fact-list > li.fact-item`): a time, a count, a level.
///
/// ```
/// use aba_kit::ui::{Fact, FactList, Icon};
/// use maud::Render;
///
/// let list = FactList::new().fact(Fact::new("25 min").icon(Icon::Clock).label("Time"));
/// let html = list.render().into_string();
/// assert!(html.starts_with(r#"<ul class="fact-list"><li class="fact-item" title="Time"><svg"#));
/// assert!(html.ends_with(r#"<span class="sr-only">Time: </span><span class="fact-text">25 min</span></li></ul>"#));
/// ```
#[derive(Debug, Clone, Default)]
pub struct FactList {
    facts: Vec<Fact>,
    class: Option<String>,
}

impl FactList {
    /// An empty list.
    pub fn new() -> FactList {
        FactList::default()
    }

    /// Adds a fact.
    pub fn fact(mut self, fact: Fact) -> FactList {
        self.facts.push(fact);
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> FactList {
        self.class = Some(class.into());
        self
    }
}

impl Render for FactList {
    fn render(&self) -> Markup {
        html! {
            ul class=(class_list("fact-list", &[self.class.as_deref()])) {
                @for fact in &self.facts {
                    @let tone = fact.tone.class().map(|t| format!("tone-{t}"));
                    li class=(class_list("fact-item", &[tone.as_deref()])) title=[fact.label.as_deref()] {
                        @if let Some(which) = fact.icon { (icon(which)) }
                        @if let Some(label) = &fact.label {
                            span class="sr-only" { (label) ": " }
                        }
                        span class="fact-text" { (fact.text) }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tooltip_on_a_control_has_no_tabindex_of_its_own() {
        let html = Tooltip::new("x", "y").id("t").render().into_string();
        assert_eq!(
            html,
            r#"<span class="tip-anchor">x<span class="tip" role="tooltip" id="t">y</span></span>"#
        );
    }

    #[test]
    fn a_tip_below_and_the_apps_class_are_classes_of_the_anchor() {
        let html = Tooltip::new("x", "y")
            .id("t")
            .place(TipPlace::Below)
            .class("end")
            .render()
            .into_string();
        assert!(
            html.starts_with(r#"<span class="tip-anchor tip-below end">"#),
            "{html}"
        );
    }

    #[test]
    fn tips_get_their_own_ids_and_text_is_escaped() {
        let (a, b) = (Tooltip::new("a", "<b>"), Tooltip::new("a", "x"));
        assert_ne!(a.tip_id(), b.tip_id());
        assert!(a.render().into_string().contains("&lt;b&gt;"));
    }

    #[test]
    fn a_fact_without_a_label_has_no_title_and_no_spoken_lead() {
        let html = FactList::new()
            .fact(Fact::new("Easy").tone(BadgeKind::Ok))
            .render()
            .into_string();
        assert_eq!(
            html,
            r#"<ul class="fact-list"><li class="fact-item tone-ok"><span class="fact-text">Easy</span></li></ul>"#
        );
    }
}
