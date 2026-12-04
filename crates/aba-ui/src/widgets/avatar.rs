//! Owner: W2. An avatar (initials or a picture) and an image that shows a fallback when it cannot
//! load.
//!
//! Markup: docs/markup-contract.md, section 2 (Avatar, ImageWithFallback):
//!
//! - [`Avatar`]: initials are `span.avatar[role=img][aria-label=<name>]`, a picture is
//!   `img.avatar[alt][width][height]`; a decorative avatar (the name stands next to it) is
//!   `aria-hidden` instead. A picture that fails shows the initials.
//! - [`ImageWithFallback`]: `img.img[alt][loading=lazy]`; after an error
//!   `span.img-fallback[role=img][aria-label=<alt>]` with the Image icon, so a missing picture
//!   leaves a calm frame and the name is still read; with an empty `alt` (a decorative picture)
//!   the frame is `span.img-fallback[aria-hidden=true]`, no unnamed image.

use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon};

/// The letters an avatar shows for `name`: the first letter of the first and of the last word
/// ("Kai Muster" is "KM"), the first letter of a single word, `?` for no name.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.last().and_then(|w| w.chars().next());
    let letters: String = first.into_iter().chain(last).collect();
    if letters.is_empty() {
        "?".to_string()
    } else {
        letters.to_uppercase()
    }
}

/// How large an avatar is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
    /// 28 px.
    Small,
    /// 40 px.
    #[default]
    Medium,
    /// 64 px.
    Large,
}

impl AvatarSize {
    /// The picture's width and height in px (and the size the stylesheet gives the initials).
    pub const fn pixels(self) -> u32 {
        match self {
            AvatarSize::Small => 28,
            AvatarSize::Medium => 40,
            AvatarSize::Large => 64,
        }
    }

    /// The class beside `.avatar`; none for the medium size.
    pub const fn class(self) -> &'static str {
        match self {
            AvatarSize::Small => "avatar small",
            AvatarSize::Medium => "avatar",
            AvatarSize::Large => "avatar large",
        }
    }
}

/// A person's or a thing's avatar: a picture when there is one, else their initials.
///
/// ```ignore
/// <Avatar name="Kai Muster" />
/// <Avatar name="Kai Muster" src="/img/kai.png" size=AvatarSize::Large />
/// ```
#[component]
pub fn Avatar(
    /// The name: it makes the initials, and it is the accessible name.
    #[prop(into)]
    name: Signal<String>,
    /// The picture (a same-origin or `data:` URL); initials without it or when it fails to load.
    #[prop(optional, into)]
    src: MaybeProp<String>,
    #[prop(optional)] size: AvatarSize,
    /// The name stands next to the avatar: it is hidden from a screen reader.
    #[prop(optional)]
    decorative: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let failed = RwSignal::new(false);
    // A new picture gets its chance.
    Effect::new(move |_| {
        let _ = src.get();
        failed.set(false);
    });
    let pixels = size.pixels();
    let own = size.class();
    move || {
        let picture = src.get().filter(|_| !failed.get());
        match picture {
            Some(url) => view! {
                <img
                    class=class_attr(own, class)
                    src=url
                    alt=move || if decorative { String::new() } else { name.get() }
                    width=pixels
                    height=pixels
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any(),
            None => view! {
                <span
                    class=class_attr(own, class)
                    role=(!decorative).then_some("img")
                    aria-label=move || (!decorative).then(|| name.get())
                    aria-hidden=decorative.then_some("true")
                >
                    {move || initials(&name.get())}
                </span>
            }
            .into_any(),
        }
    }
}

/// A picture that shows a calm frame with an icon when it cannot load: the frame is named like the
/// picture, so a missing picture still says what it was.
///
/// ```ignore
/// <ImageWithFallback src="/img/soup.jpg" alt="Tomato soup" />
/// ```
#[component]
pub fn ImageWithFallback(
    #[prop(into)] src: Signal<String>,
    /// What the picture shows (the fallback frame uses it as its name). An empty text makes
    /// the picture decorative.
    #[prop(into)]
    alt: Signal<String>,
    /// For a sharp picture at every density: the `srcset` and `sizes` of the image.
    #[prop(optional, into)]
    srcset: MaybeProp<String>,
    #[prop(optional, into)] sizes: MaybeProp<String>,
    /// The picture's size in px, so the page does not jump while it loads.
    #[prop(optional)]
    width: Option<u32>,
    #[prop(optional)] height: Option<u32>,
    /// Loads at once (the picture at the top of a page); lazily by default.
    #[prop(optional)]
    eager: bool,
    /// Whether the picture failed: set when it does, and set it to `false` to try again. Read it
    /// to show something else in its place.
    #[prop(optional)]
    failed: Option<RwSignal<bool>>,
    /// Layout classes (a size, a place in a grid) for the picture and for its fallback frame.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let failed = failed.unwrap_or_else(|| RwSignal::new(false));
    // A new address gets its chance.
    Effect::new(move |previous: Option<String>| {
        let now = src.get();
        if previous.as_ref().is_some_and(|before| *before != now) {
            failed.set(false);
        }
        now
    });
    // A decorative picture (an empty alt) leaves a decorative frame: hidden from screen
    // readers, never an image without a name.
    let named = move || !alt.with(String::is_empty);
    move || {
        if failed.get() {
            view! {
                <span
                    class=class_attr("img-fallback", class)
                    role=move || named().then_some("img")
                    aria-label=move || named().then(|| alt.get())
                    aria-hidden=move || (!named()).then_some("true")
                >
                    {icon(Icon::Image)}
                </span>
            }
            .into_any()
        } else {
            view! {
                <img
                    class=class_attr("img", class)
                    src=move || src.get()
                    srcset=move || srcset.get()
                    sizes=move || sizes.get()
                    alt=move || alt.get()
                    width=width
                    height=height
                    loading=if eager { "eager" } else { "lazy" }
                    on:error=move |_| failed.set(true)
                />
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_come_from_the_first_and_the_last_word() {
        assert_eq!(initials("Kai Muster"), "KM");
        assert_eq!(initials("kai de muster"), "KM");
        assert_eq!(initials("  Kai  "), "K");
        assert_eq!(initials("élan"), "É");
        assert_eq!(initials(""), "?");
        assert_eq!(initials("   "), "?");
    }

    #[test]
    fn a_size_has_its_pixels_and_class() {
        assert_eq!(AvatarSize::default(), AvatarSize::Medium);
        assert_eq!(AvatarSize::Medium.pixels(), 40);
        assert_eq!(AvatarSize::Medium.class(), "avatar");
        assert_eq!(AvatarSize::Large.class(), "avatar large");
    }
}
