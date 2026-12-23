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
//!
//! From 0.7.0 a [`Button`] also takes [`Button::autofocus`] (the focus is on it when the page
//! loads; one per page), [`Button::pressed`] (a toggle: `aria-pressed`) and
//! [`Button::label_markup`] (the label's `span` holds the app's own markup: laid-out text, a
//! thumbnail), the twins of aba-ui's `autofocus`, `pressed` and children. With a markup face
//! the label text is only the accessible name.
//!
//! 0.13.0: [`Button::ui`], [`IconButton::ui`] and [`IconLinkButton::ui`] give a control a name for the
//! usage log, made with [`ui_name!`](crate::ui_name): `data-ui` on the button or link, as its last
//! attribute. The twin of aba-ui's `ui`.
//!
//! 0.11.0: a link ([`Button::href`]) that is [`Button::disabled`] is no link (`span.btn` with
//! `role="link"` and `aria-disabled`, as a pager's end); [`IconButton`] takes `pressed`, `class`,
//! a count [`IconButton::badge`] and a [`IconButton::description`].

use aba_core::count::{badge_text, counted_name};
use aba_core::kept::kept_words;
use aba_core::uilog::UiName;
use aba_core::{Icon, Lang, texts};
use maud::{Markup, Render, html};

use super::badge::kept_sizes;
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
    /// A rehearsal of an action, where nothing happens (0.11.0): stripes at both ends and a dashed
    /// edge. The area around it takes the class `practice-area`.
    Practice,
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
            ButtonKind::Practice => Some("practice"),
        }
    }
}

/// What a button opens (`aria-haspopup`, 0.9.0): the twin of aba-ui's `Haspopup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Haspopup {
    /// A menu of actions.
    Menu,
    /// A list to choose one value from.
    Listbox,
    /// A dialog or another panel of its own.
    Dialog,
}

impl Haspopup {
    /// The value of `aria-haspopup`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Haspopup::Menu => "menu",
            Haspopup::Listbox => "listbox",
            Haspopup::Dialog => "dialog",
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
    huge: bool,
    icon: Option<Icon>,
    href: Option<String>,
    download: Option<String>,
    submit: bool,
    named: Option<(String, String)>,
    disabled: bool,
    class: Option<String>,
    aria_label: Option<String>,
    title: Option<String>,
    autofocus: bool,
    pressed: Option<bool>,
    expanded: Option<bool>,
    haspopup: Option<Haspopup>,
    face: Option<Markup>,
    widest_of: Vec<String>,
    ui: Option<UiName>,
}

impl Button {
    /// A plain button labelled `label`.
    pub fn new(label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            kind: ButtonKind::Default,
            big: false,
            huge: false,
            icon: None,
            href: None,
            download: None,
            submit: false,
            named: None,
            disabled: false,
            class: None,
            aria_label: None,
            title: None,
            autofocus: false,
            pressed: None,
            expanded: None,
            haspopup: None,
            face: None,
            widest_of: Vec::new(),
            ui: None,
        }
    }

    /// The button's name in the usage log (0.13.0): `data-ui`, the last attribute of the button or
    /// link. Without this call there is no attribute.
    ///
    /// ```
    /// use aba_kit::{ui::Button, ui_name};
    /// use maud::Render;
    ///
    /// let html = Button::new("Save").ui(ui_name!("save-week")).render().into_string();
    /// assert!(html.starts_with(r#"<button class="btn" type="button" data-ui="save-week.c9f0">"#));
    /// ```
    pub fn ui(mut self, name: UiName) -> Button {
        self.ui = Some(name);
        self
    }

    /// Every word the label can be, so a page drawn again keeps the button's size: it is as wide
    /// and high as the widest, the present word centred, as aba-ui's `widest_of`. Empty and blank
    /// words are skipped; without a word, on a link (`href`) and with a face of its own
    /// ([`Button::label_markup`]) the button is drawn as without this call. A server page has no
    /// busy spinner.
    ///
    /// ```
    /// use aba_kit::ui::Button;
    /// use maud::Render;
    ///
    /// let copy = Button::new("Copy").widest_of(["Copy", "Copied"]).render().into_string();
    /// assert!(copy.contains(r#"<span class="kept-size" aria-hidden="true">Copied</span>"#));
    /// assert!(copy.contains(r#"<span class="kept-now">Copy</span>"#));
    /// ```
    pub fn widest_of(mut self, words: impl IntoIterator<Item = impl Into<String>>) -> Button {
        self.widest_of = kept_words(words);
        self
    }

    /// The focus is on this button when the page loads (`autofocus`, 0.7.0; one per page). A
    /// page that asks a question puts it on the answer that is safe.
    ///
    /// ```
    /// use aba_kit::ui::Button;
    /// use maud::Render;
    ///
    /// let html = Button::new("No").autofocus().render().into_string();
    /// assert_eq!(html, r#"<button class="btn" type="button" autofocus><span>No</span></button>"#);
    /// ```
    pub fn autofocus(mut self) -> Button {
        self.autofocus = true;
        self
    }

    /// A toggle (`aria-pressed`, 0.7.0): `true` when it is on. Without it the button is no
    /// toggle. A link (`href`) is never a toggle, so it carries no `aria-pressed`.
    pub fn pressed(mut self, on: bool) -> Button {
        self.pressed = Some(on);
        self
    }

    /// The button opens something it controls (`aria-expanded`, 0.9.0): `true` while it is open.
    /// Written only when set, and only on a button: a link goes somewhere, it opens nothing.
    ///
    /// ```
    /// use aba_kit::ui::{Button, Haspopup};
    /// use maud::Render;
    ///
    /// let html = Button::new("Add").haspopup(Haspopup::Dialog).expanded(false).render().into_string();
    /// assert!(html.contains(r#"aria-haspopup="dialog" aria-expanded="false""#));
    /// ```
    pub fn expanded(mut self, open: bool) -> Button {
        self.expanded = Some(open);
        self
    }

    /// What the button opens (`aria-haspopup`, 0.9.0). Written only when set, and only on a
    /// button.
    pub fn haspopup(mut self, popup: Haspopup) -> Button {
        self.haspopup = Some(popup);
        self
    }

    /// The label's `span` holds `face`, the app's own markup (0.7.0): laid-out text, a
    /// thumbnail. The label text given to [`Button::new`] is then only the accessible name, and
    /// is always written as `aria-label` (the markup may have no text of its own), unless
    /// [`Button::aria_label`] gives another. The app escapes the markup it builds.
    ///
    /// ```
    /// use aba_kit::ui::Button;
    /// use maud::{Render, html};
    ///
    /// let pick = Button::new("Squat").pressed(true)
    ///     .label_markup(html! { img src="/squat.png" alt=""; })
    ///     .render().into_string();
    /// assert!(pick.starts_with(r#"<button class="btn face" type="button" aria-label="Squat" aria-pressed="true">"#));
    /// assert!(pick.contains(r#"<span><img src="/squat.png" alt=""></span>"#));
    /// ```
    pub fn label_markup(mut self, face: Markup) -> Button {
        self.face = Some(face);
        self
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

    /// A rehearsal of an action ([`ButtonKind::Practice`], 0.11.0).
    pub fn practice(self) -> Button {
        self.kind(ButtonKind::Practice)
    }

    /// The large size (`.btn.big`).
    pub fn big(mut self) -> Button {
        self.big = true;
        self
    }

    /// The largest size (`.btn.huge`, 0.11.0): at least 72 px high and as wide as its container.
    pub fn huge(mut self) -> Button {
        self.huge = true;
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

    /// A link that saves what it points at under `file_name` (`download`; an empty name keeps the
    /// server's). Only a link (`href`) has it: a button ignores it.
    pub fn download(mut self, file_name: impl Into<String>) -> Button {
        self.download = Some(file_name.into());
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

    /// Not available now. A button is `disabled`; a link (`href`) becomes a `span` that says it is
    /// a link and `aria-disabled`, as nothing can go to its page (0.11.0).
    ///
    /// ```
    /// use aba_kit::ui::Button;
    /// use maud::Render;
    ///
    /// let off = Button::new("Next").href("/2").disabled().render().into_string();
    /// assert_eq!(off, r#"<span class="btn" role="link" aria-disabled="true"><span>Next</span></span>"#);
    /// ```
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
                (self.big && !self.huge).then_some("big"),
                self.huge.then_some("huge"),
                self.face.is_some().then_some("face"),
                self.class.as_deref(),
            ],
        );
        let inside = html! {
            @if let Some(which) = self.icon { (icon(which)) }
            @if let Some(face) = &self.face {
                span { (face) }
            } @else if self.href.is_none() && !self.widest_of.is_empty() {
                span class="kept" {
                    (kept_sizes(&self.widest_of)) span class="kept-now" { (self.label) }
                }
            } @else {
                span { (self.label) }
            }
        };
        let aria_label = if self.face.is_some() {
            // No text of its own to name the button: the name is always written.
            self.aria_label
                .as_deref()
                .filter(|name| !name.trim().is_empty())
                .or(Some(self.label.as_str()))
                .filter(|name| !name.trim().is_empty())
        } else {
            name_beyond_text(self.aria_label.as_deref(), &self.label)
        };
        let pressed = self.pressed.map(|on| if on { "true" } else { "false" });
        let title = self.title.as_deref();
        let ui = self.ui.map(UiName::mark);
        match &self.href {
            Some(_) if self.disabled => html! {
                span class=(class) role="link" aria-disabled="true" aria-label=[aria_label]
                    title=[title] data-ui=[&ui] { (inside) }
            },
            Some(href) => html! {
                a class=(class) href=(href) download=[self.download.as_deref()]
                    aria-label=[aria_label] title=[title]
                    autofocus[self.autofocus] data-ui=[&ui] { (inside) }
            },
            None => {
                let name = self.named.as_ref().map(|(name, _)| name);
                let value = self.named.as_ref().map(|(_, value)| value);
                let expanded = self.expanded.map(|on| if on { "true" } else { "false" });
                let haspopup = self.haspopup.map(Haspopup::as_str);
                html! {
                    button class=(class) type=(if self.submit { "submit" } else { "button" })
                        aria-label=[aria_label] title=[title] aria-pressed=[pressed]
                        aria-haspopup=[haspopup] aria-expanded=[expanded]
                        name=[name] value=[value] disabled[self.disabled]
                        autofocus[self.autofocus] data-ui=[&ui] { (inside) }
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
    expanded: Option<bool>,
    haspopup: Option<Haspopup>,
    pressed: Option<bool>,
    class: Option<String>,
    badge: Option<(Lang, u32)>,
    badge_label: Option<String>,
    description: Option<String>,
    ui: Option<UiName>,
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
            expanded: None,
            haspopup: None,
            pressed: None,
            class: None,
            badge: None,
            badge_label: None,
            description: None,
            ui: None,
        }
    }

    /// The button's name in the usage log (0.13.0), as [`Button::ui`].
    pub fn ui(mut self, name: UiName) -> IconButton {
        self.ui = Some(name);
        self
    }

    /// A toggle (`aria-pressed`, 0.11.0): `true` when it is on. Without it the button is no
    /// toggle.
    pub fn pressed(mut self, on: bool) -> IconButton {
        self.pressed = Some(on);
        self
    }

    /// Extra classes of the app, for layout only (a margin, a grid place), never to restyle.
    pub fn class(mut self, class: impl Into<String>) -> IconButton {
        self.class = Some(class.into());
        self
    }

    /// A count in the button's upper corner (0.11.0): nothing at 0, "99+" above 99. The name says
    /// it too, in `lang` ("Inbox, 3 waiting") or in the words of [`IconButton::badge_label`].
    ///
    /// ```
    /// use aba_kit::Lang;
    /// use aba_kit::ui::{Icon, IconButton};
    /// use maud::Render;
    ///
    /// let html = IconButton::new(Icon::Image, "Make a picture")
    ///     .badge(Lang::English, 3).render().into_string();
    /// assert!(html.contains(r#"aria-label="Make a picture, 3 waiting""#));
    /// assert!(html.contains(r#"<span class="icon-badge" aria-hidden="true">3</span>"#));
    /// ```
    pub fn badge(mut self, lang: Lang, count: u32) -> IconButton {
        self.badge = Some((lang, count));
        self
    }

    /// The words of the count in the name, with `{n}` for the number: "{n} pictures to come".
    pub fn badge_label(mut self, words: impl Into<String>) -> IconButton {
        self.badge_label = Some(words.into());
        self
    }

    /// A second sentence about the button, apart from its name: its accessible description and
    /// its tooltip.
    pub fn description(mut self, text: impl Into<String>) -> IconButton {
        self.description = Some(text.into());
        self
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

    /// The button opens something it controls (`aria-expanded`, 0.9.0): `true` while it is open.
    pub fn expanded(mut self, open: bool) -> IconButton {
        self.expanded = Some(open);
        self
    }

    /// What the button opens (`aria-haspopup`, 0.9.0).
    pub fn haspopup(mut self, popup: Haspopup) -> IconButton {
        self.haspopup = Some(popup);
        self
    }
}

impl Render for IconButton {
    fn render(&self) -> Markup {
        let name = self.named.as_ref().map(|(name, _)| name);
        let value = self.named.as_ref().map(|(_, value)| value);
        let expanded = self.expanded.map(|on| if on { "true" } else { "false" });
        let haspopup = self.haspopup.map(Haspopup::as_str);
        let class = class_list("icon-btn", &[self.class.as_deref()]);
        let pressed = self.pressed.map(|on| if on { "true" } else { "false" });
        let count = self.badge.map_or(0, |(_, count)| count);
        let called = match self.badge {
            Some((lang, count)) => {
                let words = self
                    .badge_label
                    .as_deref()
                    .unwrap_or_else(|| texts(lang).widgets.badge_waiting);
                counted_name(&self.label, words, count)
            }
            None => self.label.clone(),
        };
        let title = self
            .description
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or(&called);
        html! {
            button class=(class) type=(if self.submit { "submit" } else { "button" })
                aria-label=(called) title=(title) name=[name] value=[value]
                aria-pressed=[pressed] aria-haspopup=[haspopup] aria-expanded=[expanded]
                disabled[self.disabled] data-ui=[self.ui.map(UiName::mark)] {
                (icon(self.icon))
                @if let Some(text) = badge_text(count) {
                    span class="icon-badge" aria-hidden="true" { (text) }
                }
            }
        }
    }
}

/// A link that looks like an [`IconButton`] (0.9.0): only an icon, for going somewhere; its name
/// is `aria-label`, the same text is its tooltip. The twin of aba-ui's `IconLinkButton`.
///
/// ```
/// use aba_kit::ui::{Icon, IconLinkButton};
/// use maud::Render;
///
/// let back = IconLinkButton::new(Icon::Back, "All recipes", "/recipes").render().into_string();
/// assert!(back.starts_with(r#"<a class="icon-btn" href="/recipes" aria-label="All recipes" title="All recipes">"#));
/// ```
#[derive(Debug, Clone)]
pub struct IconLinkButton {
    icon: Icon,
    label: String,
    href: String,
    class: Option<String>,
    ui: Option<UiName>,
}

impl IconLinkButton {
    /// A link to `href` that shows `icon` and is named `label` (what a screen reader says and the
    /// tooltip shows).
    pub fn new(icon: Icon, label: impl Into<String>, href: impl Into<String>) -> IconLinkButton {
        IconLinkButton {
            icon,
            label: label.into(),
            href: href.into(),
            class: None,
            ui: None,
        }
    }

    /// The link's name in the usage log (0.13.0), as [`Button::ui`].
    pub fn ui(mut self, name: UiName) -> IconLinkButton {
        self.ui = Some(name);
        self
    }

    /// Extra classes of the app, for layout only (a margin, a grid place), never to restyle.
    pub fn class(mut self, class: impl Into<String>) -> IconLinkButton {
        self.class = Some(class.into());
        self
    }
}

impl Render for IconLinkButton {
    fn render(&self) -> Markup {
        let class = class_list("icon-btn", &[self.class.as_deref()]);
        html! {
            a class=(class) href=(self.href) aria-label=(self.label) title=(self.label)
                data-ui=[self.ui.map(UiName::mark)] {
                (icon(self.icon))
            }
        }
    }
}

/// Which camera a [`FilePicker`] asks the phone to open (the input's `capture`): the twin of
/// aba-ui's `CameraSide`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraSide {
    /// The front camera, facing the person (`capture="user"`).
    User,
    /// The back camera (`capture="environment"`).
    Environment,
}

impl CameraSide {
    /// The value of the input's `capture` attribute.
    pub const fn attribute(self) -> &'static str {
        match self {
            CameraSide::User => "user",
            CameraSide::Environment => "environment",
        }
    }
}

/// A button that picks files (0.9.0), the twin of aba-ui's `FilePicker`: a `label.btn.file-btn`
/// with an icon and a text around a hidden `input[type=file]`. A server-rendered page has no
/// script to read the file, so the input belongs to a form the page posts (`multipart/form-data`)
/// with [`FilePicker::name`]; the label shows the focus (`:has(input:focus-visible)`).
///
/// ```
/// use aba_kit::ui::{FilePicker, Icon};
/// use maud::Render;
///
/// let html = FilePicker::new("Choose an audio file")
///     .icon(Icon::SoundFile).accept("audio/*").name("clip").render().into_string();
/// assert!(html.starts_with(r#"<label class="btn file-btn">"#));
/// assert!(html.contains(r#"<input class="sr-only" type="file" name="clip" accept="audio/*">"#));
/// ```
#[derive(Debug, Clone)]
pub struct FilePicker {
    label: String,
    icon: Option<Icon>,
    accept: Option<String>,
    capture: Option<CameraSide>,
    multiple: bool,
    disabled: bool,
    name: Option<String>,
    kind: ButtonKind,
    class: Option<String>,
}

impl FilePicker {
    /// A picker with the text `label`.
    pub fn new(label: impl Into<String>) -> FilePicker {
        FilePicker {
            label: label.into(),
            icon: None,
            accept: None,
            capture: None,
            multiple: false,
            disabled: false,
            name: None,
            kind: ButtonKind::Default,
            class: None,
        }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> FilePicker {
        self.icon = Some(icon);
        self
    }

    /// The input's `accept` list (`audio/*`, `.json`).
    pub fn accept(mut self, accept: impl Into<String>) -> FilePicker {
        self.accept = Some(accept.into());
        self
    }

    /// Opens the camera at once on a phone (`capture`).
    pub fn capture(mut self, side: CameraSide) -> FilePicker {
        self.capture = Some(side);
        self
    }

    /// More than one file at a time.
    pub fn multiple(mut self) -> FilePicker {
        self.multiple = true;
        self
    }

    /// The input is disabled and the picker looks it.
    pub fn disabled(mut self) -> FilePicker {
        self.disabled = true;
        self
    }

    /// The field's `name` in the form that carries the file.
    pub fn name(mut self, name: impl Into<String>) -> FilePicker {
        self.name = Some(name.into());
        self
    }

    /// How the button looks (the plain one by default).
    pub fn kind(mut self, kind: ButtonKind) -> FilePicker {
        self.kind = kind;
        self
    }

    /// Extra classes of the app, for layout only, never to restyle.
    pub fn class(mut self, class: impl Into<String>) -> FilePicker {
        self.class = Some(class.into());
        self
    }
}

impl Render for FilePicker {
    fn render(&self) -> Markup {
        let class = class_list(
            "btn",
            &[self.kind.class(), Some("file-btn"), self.class.as_deref()],
        );
        html! {
            label class=(class) {
                @if let Some(which) = self.icon { (icon(which)) }
                span { (self.label) }
                input class="sr-only" type="file" name=[self.name.as_deref()]
                    accept=[self.accept.as_deref()]
                    capture=[self.capture.map(CameraSide::attribute)]
                    multiple[self.multiple]
                    disabled[self.disabled] aria-busy=[self.disabled.then_some("true")];
            }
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
    fn autofocus_is_an_attribute_on_a_button_and_on_a_link() {
        let button = Button::new("No").autofocus().render().into_string();
        assert_eq!(
            button,
            r#"<button class="btn" type="button" autofocus><span>No</span></button>"#
        );
        let link = Button::new("Back")
            .href("/x")
            .autofocus()
            .render()
            .into_string();
        assert_eq!(
            link,
            r#"<a class="btn" href="/x" autofocus><span>Back</span></a>"#
        );
        let none = Button::new("No").render().into_string();
        assert!(!none.contains("autofocus"), "{none}");
    }

    #[test]
    fn a_toggle_says_whether_it_is_pressed_and_a_link_never_does() {
        let on = Button::new("Bold").pressed(true).render().into_string();
        assert!(on.contains(r#"aria-pressed="true""#), "{on}");
        let off = Button::new("Bold").pressed(false).render().into_string();
        assert!(off.contains(r#"aria-pressed="false""#), "{off}");
        let link = Button::new("Bold")
            .href("/x")
            .pressed(true)
            .render()
            .into_string();
        assert!(!link.contains("aria-pressed"), "{link}");
    }

    #[test]
    fn a_markup_label_goes_into_the_span_and_the_text_names_the_button() {
        let face = html! { strong { "Yes" } " " small { "the long text of this answer" } };
        let html = Button::new("Yes").label_markup(face).render().into_string();
        assert_eq!(
            html,
            r#"<button class="btn face" type="button" aria-label="Yes"><span><strong>Yes</strong> <small>the long text of this answer</small></span></button>"#
        );
        // The app's own name wins; a blank label and no name write none.
        let named = Button::new("Squat")
            .aria_label("Squat, back view")
            .label_markup(html! { "x" })
            .render()
            .into_string();
        assert!(
            named.contains(r#"aria-label="Squat, back view""#),
            "{named}"
        );
        let nameless = Button::new(" ")
            .label_markup(html! { "x" })
            .render()
            .into_string();
        assert!(!nameless.contains("aria-label"), "{nameless}");
        // The text (not the markup) is escaped; the markup is the app's.
        let escaped = Button::new("<b>")
            .label_markup(html! { "<i>" })
            .render()
            .into_string();
        assert!(
            escaped.contains(r#"aria-label="&lt;b&gt;""#) && escaped.contains("&lt;i&gt;"),
            "{escaped}"
        );
    }

    #[test]
    fn a_name_for_the_usage_log_is_the_last_attribute_of_the_control() {
        let name = aba_core::ui_name!("save-week");
        let mark = r#" data-ui="save-week.c9f0">"#;
        let start = |html: Markup| {
            let html = html.into_string();
            html[..=html.find('>').unwrap_or(0)].to_string()
        };
        let all = [
            start(Button::new("Save").autofocus().ui(name).render()),
            start(Button::new("Save").href("/x").ui(name).render()),
            start(Button::new("Save").href("/x").disabled().ui(name).render()),
            start(
                IconButton::new(Icon::Edit, "Edit")
                    .disabled()
                    .ui(name)
                    .render(),
            ),
            start(
                IconLinkButton::new(Icon::Edit, "Edit", "/x")
                    .ui(name)
                    .render(),
            ),
        ];
        for tag in all {
            assert!(tag.ends_with(mark), "{tag}");
        }
        let form = button_form("/x", &[], IconButton::new(Icon::Edit, "Edit").ui(name));
        assert!(form.into_string().contains(r#"data-ui="save-week.c9f0""#));
        let none = [
            Button::new("Save").render(),
            IconButton::new(Icon::Edit, "Edit").render(),
            IconLinkButton::new(Icon::Edit, "Edit", "/x").render(),
        ];
        for html in none {
            assert!(!html.into_string().contains("data-ui"));
        }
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
