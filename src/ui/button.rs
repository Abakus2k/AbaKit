//! Buttons and links that look like buttons (markup contract, section 2: Button, IconButton,
//! LinkButton) and the one-button form (section 5: `maud/button-form`).
//!
//! A maud page has no script, so a button either submits the form it sits in or is a link:
//! [`Button`] renders `button.btn` (type `button` unless [`Button::submit`]) or, with
//! [`Button::href`], `a.btn`. [`button_form`] is the pattern every form-only page needs: one POST
//! button in its own form (done, delete, move up).

use aba_core::Icon;
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

/// How a button looks: the kind class of `.btn`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonKind {
    /// The plain button.
    #[default]
    Default,
    /// The one main action of a page or a card.
    Primary,
    /// An action that deletes or cannot be undone.
    Danger,
    /// A quiet button: no border until hovered.
    Ghost,
    /// Red text, no fill: a delete that must not shout.
    DangerText,
}

impl ButtonKind {
    /// The class that follows `btn` (none for the plain button).
    pub const fn class(self) -> Option<&'static str> {
        match self {
            ButtonKind::Default => None,
            ButtonKind::Primary => Some("primary"),
            ButtonKind::Danger => Some("danger"),
            ButtonKind::Ghost => Some("ghost"),
            ButtonKind::DangerText => Some("danger-text"),
        }
    }
}

/// A button, or a link that looks like one ([`Button::href`]). The label sits in a `span`, an
/// optional icon before it.
///
/// ```
/// use aba_kit::ui::{Button, Icon};
/// use maud::Render;
///
/// let save = Button::new("Save").primary().icon(Icon::Check).submit().render().into_string();
/// assert!(save.starts_with(r#"<button class="btn primary" type="submit">"#));
/// let all = Button::new("All recipes").ghost().href("/recipes").render().into_string();
/// assert!(all.starts_with(r#"<a class="btn ghost" href="/recipes">"#));
/// ```
#[derive(Debug, Clone)]
pub struct Button {
    label: String,
    kind: ButtonKind,
    big: bool,
    icon: Option<Icon>,
    href: Option<String>,
    submit: bool,
    named: Option<(String, String)>,
    disabled: bool,
    class: Option<String>,
}

impl Button {
    /// A plain button labelled `label`.
    pub fn new(label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            kind: ButtonKind::Default,
            big: false,
            icon: None,
            href: None,
            submit: false,
            named: None,
            disabled: false,
            class: None,
        }
    }

    pub fn kind(mut self, kind: ButtonKind) -> Button {
        self.kind = kind;
        self
    }

    pub fn primary(self) -> Button {
        self.kind(ButtonKind::Primary)
    }

    pub fn danger(self) -> Button {
        self.kind(ButtonKind::Danger)
    }

    pub fn ghost(self) -> Button {
        self.kind(ButtonKind::Ghost)
    }

    pub fn danger_text(self) -> Button {
        self.kind(ButtonKind::DangerText)
    }

    /// The large size (`.btn.big`).
    pub fn big(mut self) -> Button {
        self.big = true;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> Button {
        self.icon = Some(icon);
        self
    }

    /// Makes it a link (`a.btn`) to `href`.
    pub fn href(mut self, href: impl Into<String>) -> Button {
        self.href = Some(href.into());
        self
    }

    /// The button submits its form (`type="submit"`).
    pub fn submit(mut self) -> Button {
        self.submit = true;
        self
    }

    /// `name` and `value` of a submit button: the form carries them when this button is the one
    /// pressed, which tells a form with several buttons which one it was.
    pub fn named(mut self, name: impl Into<String>, value: impl Into<String>) -> Button {
        self.named = Some((name.into(), value.into()));
        self
    }

    pub fn disabled(mut self) -> Button {
        self.disabled = true;
        self
    }

    /// Extra classes of the app, for layout only (a margin, a grid place), never to restyle.
    pub fn class(mut self, class: impl Into<String>) -> Button {
        self.class = Some(class.into());
        self
    }
}

impl Render for Button {
    fn render(&self) -> Markup {
        let class = class_list(
            "btn",
            &[
                self.kind.class(),
                self.big.then_some("big"),
                self.class.as_deref(),
            ],
        );
        let inside = html! {
            @if let Some(which) = self.icon { (icon(which)) }
            span { (self.label) }
        };
        match &self.href {
            Some(href) => html! { a class=(class) href=(href) { (inside) } },
            None => {
                let name = self.named.as_ref().map(|(name, _)| name);
                let value = self.named.as_ref().map(|(_, value)| value);
                html! {
                    button class=(class) type=(if self.submit { "submit" } else { "button" })
                        name=[name] value=[value] disabled[self.disabled] { (inside) }
                }
            }
        }
    }
}

/// A button that has only an icon: its name is `aria-label`, the same text is its tooltip.
#[derive(Debug, Clone)]
pub struct IconButton {
    icon: Icon,
    label: String,
    submit: bool,
    named: Option<(String, String)>,
    disabled: bool,
}

impl IconButton {
    /// An icon button named `label` (what a screen reader says and the tooltip shows).
    pub fn new(icon: Icon, label: impl Into<String>) -> IconButton {
        IconButton {
            icon,
            label: label.into(),
            submit: false,
            named: None,
            disabled: false,
        }
    }

    pub fn submit(mut self) -> IconButton {
        self.submit = true;
        self
    }

    pub fn named(mut self, name: impl Into<String>, value: impl Into<String>) -> IconButton {
        self.named = Some((name.into(), value.into()));
        self
    }

    pub fn disabled(mut self) -> IconButton {
        self.disabled = true;
        self
    }
}

impl Render for IconButton {
    fn render(&self) -> Markup {
        let name = self.named.as_ref().map(|(name, _)| name);
        let value = self.named.as_ref().map(|(_, value)| value);
        html! {
            button class="icon-btn" type=(if self.submit { "submit" } else { "button" })
                aria-label=(self.label) title=(self.label) name=[name] value=[value]
                disabled[self.disabled] { (icon(self.icon)) }
        }
    }
}

/// A form that is one button: `POST action` with the `hidden` fields (name and value; often
/// where to go back to) and `button` as its submit button. Inline, so several sit in one row.
///
/// ```
/// use aba_kit::ui::{Button, Icon, button_form};
///
/// let form = button_form("/tasks/7/delete", &[("back", "/tasks")],
///     Button::new("Delete").danger().icon(Icon::Trash)).into_string();
/// assert!(form.starts_with(r#"<form class="btn-form" method="post" action="/tasks/7/delete">"#));
/// assert!(form.contains(r#"<input type="hidden" name="back" value="/tasks">"#));
/// assert!(form.contains(r#"type="submit""#));
/// ```
pub fn button_form(action: &str, hidden: &[(&str, &str)], button: Button) -> Markup {
    // A form button always submits and is never a link.
    let button = Button {
        href: None,
        ..button.submit()
    };
    html! {
        form class="btn-form" method="post" action=(action) {
            @for (name, value) in hidden {
                input type="hidden" name=(name) value=(value);
            }
            (button)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_button_does_not_submit() {
        let html = Button::new("Cancel").render().into_string();
        assert_eq!(
            html,
            r#"<button class="btn" type="button"><span>Cancel</span></button>"#
        );
    }

    #[test]
    fn the_label_is_escaped() {
        let html = Button::new("<b>").render().into_string();
        assert!(
            html.contains("&lt;b&gt;") && !html.contains("<b>"),
            "{html}"
        );
    }

    #[test]
    fn a_name_and_a_disabled_state_are_attributes() {
        let html = Button::new("Up")
            .submit()
            .named("move", "up")
            .disabled()
            .render();
        let html = html.into_string();
        assert!(html.contains(r#"name="move" value="up""#), "{html}");
        assert!(html.contains("disabled"), "{html}");
    }

    #[test]
    fn a_form_button_is_never_a_link() {
        let form = button_form("/x", &[], Button::new("Go").href("/elsewhere")).into_string();
        assert!(
            form.contains(r#"type="submit""#) && !form.contains("href"),
            "{form}"
        );
    }

    #[test]
    fn the_hidden_fields_are_escaped() {
        let form = button_form("/x", &[("back", r#"/a?b="c""#)], Button::new("Go")).into_string();
        assert!(form.contains(r#"value="/a?b=&quot;c&quot;""#), "{form}");
    }

    #[test]
    fn an_icon_button_has_a_name_and_a_tooltip() {
        let html = IconButton::new(Icon::Edit, "Edit").render().into_string();
        assert!(html.contains(r#"aria-label="Edit" title="Edit""#), "{html}");
        assert!(
            html.starts_with(r#"<button class="icon-btn" type="button""#),
            "{html}"
        );
    }
}
