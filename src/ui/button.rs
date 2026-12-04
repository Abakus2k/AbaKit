//! Buttons and links that look like buttons (markup contract, section 2: Button, IconButton,
//! LinkButton) and the one-button form (section 5: `maud/button-form`).
//!
//! A maud page has no script, so a button either submits the form it sits in or is a link:
//! [`Button`] renders `button.btn` (type `button` unless [`Button::submit`]) or, with
//! [`Button::href`], `a.btn`. [`button_form`] is the pattern every form-only page needs: one POST
//! button in its own form (done, delete, move up); from 0.5.0 it takes an [`IconButton`] too (any
//! [`FormButton`]).
//!
//! From 0.5.0 a [`Button`] takes [`Button::aria_label`] (a longer accessible name than its text,
//! "Move Mood up" for an "Up", written only when it differs from the text) and [`Button::title`]
//! (a tooltip), as aba-ui's `Button` and `LinkButton` do.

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
    aria_label: Option<String>,
    title: Option<String>,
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
            aria_label: None,
            title: None,
        }
    }

    /// The accessible name when the text alone does not say enough (0.5.0): an "Up" in a list
    /// of fields is "Move Mood up". It should start with the visible text (what a person says to
    /// a speech input). Written as `aria-label` only when it differs from the label.
    ///
    /// ```
    /// use aba_kit::ui::Button;
    /// use maud::Render;
    ///
    /// let up = Button::new("Up").aria_label("Move Mood up").title("One place up").render();
    /// assert!(up.into_string().contains(r#"aria-label="Move Mood up" title="One place up""#));
    /// let same = Button::new("Up").aria_label("Up").render().into_string();
    /// assert!(!same.contains("aria-label"));
    /// ```
    pub fn aria_label(mut self, name: impl Into<String>) -> Button {
        self.aria_label = Some(name.into());
        self
    }

    /// A tooltip (`title`, 0.5.0): more about what the button does. Not a name; a touch screen
    /// never shows it.
    pub fn title(mut self, title: impl Into<String>) -> Button {
        self.title = Some(title.into());
        self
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
        let aria_label = name_beyond_text(self.aria_label.as_deref(), &self.label);
        let title = self.title.as_deref();
        match &self.href {
            Some(href) => html! {
                a class=(class) href=(href) aria-label=[aria_label] title=[title] { (inside) }
            },
            None => {
                let name = self.named.as_ref().map(|(name, _)| name);
                let value = self.named.as_ref().map(|(_, value)| value);
                html! {
                    button class=(class) type=(if self.submit { "submit" } else { "button" })
                        aria-label=[aria_label] title=[title]
                        name=[name] value=[value] disabled[self.disabled] { (inside) }
                }
            }
        }
    }
}

/// The `aria-label` of a control with a visible text: the app's name for it, or none when there
/// is none or it says the same as the text (the text names the control then).
pub(crate) fn name_beyond_text<'a>(name: Option<&'a str>, text: &str) -> Option<&'a str> {
    name.filter(|name| !name.trim().is_empty() && *name != text)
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

/// A button [`button_form`] can hold (0.5.0): a [`Button`] or an [`IconButton`]. In the form it
/// becomes the submit button.
pub trait FormButton: Render {
    /// The same button as a form's submit button: `type="submit"`, never a link.
    fn into_submit(self) -> Self;
}

impl FormButton for Button {
    fn into_submit(self) -> Button {
        Button {
            href: None,
            ..self.submit()
        }
    }
}

impl FormButton for IconButton {
    fn into_submit(self) -> IconButton {
        self.submit()
    }
}

/// A form that is one button: `POST action` with the `hidden` fields (name and value; often
/// where to go back to) and `button` as its submit button. Inline, so several sit in one row.
/// The button is a [`Button`] or (0.5.0) an [`IconButton`].
///
/// ```
/// use aba_kit::ui::{Button, Icon, IconButton, button_form};
///
/// let form = button_form("/tasks/7/delete", &[("back", "/tasks")],
///     Button::new("Delete").danger().icon(Icon::Trash)).into_string();
/// assert!(form.starts_with(r#"<form class="btn-form" method="post" action="/tasks/7/delete">"#));
/// assert!(form.contains(r#"<input type="hidden" name="back" value="/tasks">"#));
/// assert!(form.contains(r#"type="submit""#));
/// let up = button_form("/fields/3/move", &[("to", "up")],
///     IconButton::new(Icon::ArrowUp, "Move Mood up")).into_string();
/// assert!(up.contains(r#"<button class="icon-btn" type="submit" aria-label="Move Mood up""#));
/// ```
pub fn button_form(action: &str, hidden: &[(&str, &str)], button: impl FormButton) -> Markup {
    // A form button always submits and is never a link.
    let button = button.into_submit();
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
    fn an_aria_label_and_a_title_go_on_a_button_and_on_a_link() {
        let button = Button::new("Replace")
            .aria_label("Replace Tomato soup")
            .title("Put another dish here")
            .render()
            .into_string();
        assert!(
            button.contains(r#"aria-label="Replace Tomato soup" title="Put another dish here""#),
            "{button}"
        );
        let link = Button::new("Open")
            .href("/goals/3")
            .aria_label("Open Run a 10k")
            .render()
            .into_string();
        assert!(
            link.starts_with(r#"<a class="btn" href="/goals/3" aria-label="Open Run a 10k">"#),
            "{link}"
        );
        // The same text as the label, or a blank one, is no second name.
        for same in ["Replace", " "] {
            let html = Button::new("Replace")
                .aria_label(same)
                .render()
                .into_string();
            assert!(!html.contains("aria-label"), "{html}");
        }
    }

    #[test]
    fn a_button_form_takes_an_icon_button_and_makes_it_submit() {
        let form = button_form(
            "/x",
            &[("to", "up")],
            IconButton::new(Icon::ArrowUp, "Move Mood up").named("go", "1"),
        )
        .into_string();
        assert!(
            form.contains(r#"<button class="icon-btn" type="submit" aria-label="Move Mood up" title="Move Mood up" name="go" value="1">"#),
            "{form}"
        );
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
