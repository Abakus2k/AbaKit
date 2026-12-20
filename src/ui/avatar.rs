//! The avatar twin (0.9.0): initials or a picture, and a stack of overlapping faces. The same
//! markup as aba-ui's `Avatar` and `AvatarStack` (docs/markup-contract.md, section 2 and 5e).
//!
//! A server-rendered page has no script, so what the Leptos avatar does at run time is not here:
//! a picture that fails to load shows the browser's own broken-image frame and the `alt` text
//! (aba-ui's avatar swaps in the initials), and the app's colour and a crop (both are CSSOM, the
//! CSP forbids a `style` attribute) do not exist. A page whose pictures may be missing shows
//! initials, and one that has a picture passes it in.

use aba_core::{Lang, avatar::initials, fill, texts};
use maud::{Markup, Render, html};

pub use aba_core::avatar::AvatarSize;

use super::util::class_list;

/// A person's or a thing's avatar: a picture when there is one, else the initials of `name`.
///
/// ```
/// use aba_kit::ui::{Avatar, AvatarSize};
/// use maud::Render;
///
/// let initials = Avatar::new("Kai Muster").render().into_string();
/// assert_eq!(initials, r#"<span class="avatar" role="img" aria-label="Kai Muster">KM</span>"#);
/// let face = Avatar::new("Kai Muster").src("/img/kai.png").size(AvatarSize::Compact).lazy();
/// let face = face.render().into_string();
/// assert!(face.contains(r#"class="avatar compact""#) && face.contains(r#"loading="lazy""#));
/// ```
#[derive(Debug, Clone)]
pub struct Avatar {
    name: String,
    src: Option<String>,
    size: AvatarSize,
    decorative: bool,
    whole: bool,
    lazy: bool,
    class: Option<String>,
}

impl Avatar {
    /// An avatar for `name`: it makes the initials, and it is the accessible name.
    pub fn new(name: impl Into<String>) -> Avatar {
        Avatar {
            name: name.into(),
            src: None,
            size: AvatarSize::Medium,
            decorative: false,
            whole: false,
            lazy: false,
            class: None,
        }
    }

    /// The picture (a same-origin or `data:` URL); initials without it.
    pub fn src(mut self, src: impl Into<String>) -> Avatar {
        self.src = Some(src.into());
        self
    }

    /// How large it is (the medium size by default).
    pub fn size(mut self, size: AvatarSize) -> Avatar {
        self.size = size;
        self
    }

    /// The name stands next to the avatar: it is hidden from a screen reader.
    pub fn decorative(mut self) -> Avatar {
        self.decorative = true;
        self
    }

    /// The whole picture in its own shape, not cut to a circle (`img.avatar.whole`).
    pub fn whole(mut self) -> Avatar {
        self.whole = true;
        self
    }

    /// Loads the picture lazily: `loading="lazy" decoding="async"`, for a grid of many portraits.
    pub fn lazy(mut self) -> Avatar {
        self.lazy = true;
        self
    }

    /// An extra class for layout (a place in a grid).
    pub fn class(mut self, class: impl Into<String>) -> Avatar {
        self.class = Some(class.into());
        self
    }
}

impl Render for Avatar {
    fn render(&self) -> Markup {
        let own = self.size.class();
        let pixels = self.size.pixels();
        let extra = self.class.as_deref();
        match &self.src {
            Some(src) => {
                let class = class_list(own, &[self.whole.then_some("whole"), extra]);
                html! {
                    img class=(class) src=(src)
                        alt=(if self.decorative { "" } else { self.name.as_str() })
                        width=(pixels) height=(pixels)
                        loading=[self.lazy.then_some("lazy")]
                        decoding=[self.lazy.then_some("async")];
                }
            }
            None => html! {
                span class=(class_list(own, &[extra]))
                    role=[(!self.decorative).then_some("img")]
                    aria-label=[(!self.decorative).then_some(self.name.as_str())]
                    aria-hidden=[self.decorative.then_some("true")] {
                    (initials(&self.name))
                }
            },
        }
    }
}

/// A few avatars that overlap, with a `+n` for the people left out (`span.avatar-stack`).
///
/// The page decides how many faces show: it adds those with [`face`](AvatarStack::face) and
/// gives the number of the others to [`more`](AvatarStack::more). Faces of a stack that has a
/// [`label`](AvatarStack::label) are best [`decorative`](Avatar::decorative).
///
/// ```
/// use aba_kit::{Lang, ui::{Avatar, AvatarSize, AvatarStack}};
/// use maud::Render;
///
/// let stack = AvatarStack::new(Lang::English)
///     .face(Avatar::new("Anna").size(AvatarSize::Small))
///     .more(2);
/// let stack = stack.render().into_string();
/// assert!(stack.starts_with(r#"<span class="avatar-stack">"#));
/// assert!(stack.contains(r#"aria-label="2 more">+2</span>"#));
/// ```
#[derive(Debug, Clone)]
pub struct AvatarStack {
    lang: Lang,
    faces: Vec<Avatar>,
    more: usize,
    size: AvatarSize,
    label: Option<String>,
    class: Option<String>,
}

impl AvatarStack {
    /// An empty stack on a page in `lang` (the words of the `+n` counter).
    pub fn new(lang: Lang) -> AvatarStack {
        AvatarStack {
            lang,
            faces: Vec::new(),
            more: 0,
            size: AvatarSize::Medium,
            label: None,
            class: None,
        }
    }

    /// Adds a face; the later ones lie over the earlier ones.
    pub fn face(mut self, avatar: Avatar) -> AvatarStack {
        self.faces.push(avatar);
        self
    }

    /// How many more people the group has than the faces shown: `+n` after the last face.
    pub fn more(mut self, more: usize) -> AvatarStack {
        self.more = more;
        self
    }

    /// The size of the `+n` counter, the same as the faces' (the medium size by default).
    pub fn size(mut self, size: AvatarSize) -> AvatarStack {
        self.size = size;
        self
    }

    /// Names the group for a screen reader (`role="group"`).
    pub fn label(mut self, label: impl Into<String>) -> AvatarStack {
        self.label = Some(label.into());
        self
    }

    /// An extra class for layout.
    pub fn class(mut self, class: impl Into<String>) -> AvatarStack {
        self.class = Some(class.into());
        self
    }
}

impl Render for AvatarStack {
    fn render(&self) -> Markup {
        let counter = (self.more > 0).then(|| {
            let n = self.more.to_string();
            (
                format!("{} avatar-more", self.size.class()),
                fill(texts(self.lang).widgets.avatar_more, &[("n", &n)]),
                format!("+{n}"),
            )
        });
        html! {
            span class=(class_list("avatar-stack", &[self.class.as_deref()]))
                role=[self.label.as_ref().map(|_| "group")]
                aria-label=[self.label.as_deref()] {
                @for face in &self.faces { (face) }
                @if let Some((class, name, text)) = &counter {
                    span class=(class) role="img" aria-label=(name) { (text) }
                }
            }
        }
    }
}
