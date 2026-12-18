//! An avatar (initials or a picture) and an image
//! that shows a fallback when it cannot load.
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
//!
//! 0.8.0: `ImageWithFallback` `fallback_icon` names the icon of the fallback frame (the Image
//! icon by default; fixture `widgets/image-fallback-icon`).
//!
//! 0.5.0:
//!
//! - `ImageWithFallback` `fill`: `.img.fill` and `.img-fallback.fill` fill a framed parent (no
//!   minimum height, no shape of their own; fixtures `widgets/image-fill`,
//!   `widgets/image-fallback-fill`).
//! - `Avatar` `colour`: the app's own colour (a card's) behind the initials or the picture, set
//!   through CSSOM (never a `style` attribute: the CSP), with the initials in black or white,
//!   whichever reads better on it ([`text_on`]).
//! - Two more sizes, [`AvatarSize::XLarge`] (96 px) and [`AvatarSize::Fill`] (the width of its
//!   box, square, for a tile's cover; fixture `widgets/avatar-fill`).
//! - `whole`: the whole picture in its own shape, not cut to a circle (`img.avatar.whole`;
//!   fixture `widgets/avatar-whole`).
//! - `crop`: a part of the picture, zoomed ([`AvatarCrop`]: a point and a scale): the picture
//!   sits in a frame (`span.avatar.crop[role=img] > img.avatar-picture`; fixture
//!   `widgets/avatar-crop`), its position and zoom set through CSSOM; `on_load` gives the app the
//!   picture's size to choose the crop by.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::common::{class_attr, join_class};
use crate::icon::{Icon, icon};
use crate::util::in_browser;

/// The letters an avatar shows for `name`: the first letter or digit of the first and of the
/// last word ("Kai Muster" is "KM"), that of a single word, `?` for no name. A sign in front of a
/// word (a quote, a bracket) is skipped, and a word with no letter or digit ("&") counts for
/// nothing: "(Group) name" is "GN".
pub fn initials(name: &str) -> String {
    let mut words = name
        .split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()));
    let first = words.next();
    let last = words.next_back();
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
    /// 96 px: the head of a person's or a card's own page (0.5.0).
    XLarge,
    /// The width of its box, square (with rounded corners, not a circle): a tile's cover (0.5.0).
    Fill,
}

impl AvatarSize {
    /// The picture's width and height in px (and the size the stylesheet gives the initials).
    /// For [`AvatarSize::Fill`] the size its picture is asked in (the stylesheet makes it as
    /// wide as its box).
    pub const fn pixels(self) -> u32 {
        match self {
            AvatarSize::Small => 28,
            AvatarSize::Medium => 40,
            AvatarSize::Large => 64,
            AvatarSize::XLarge => 96,
            AvatarSize::Fill => 256,
        }
    }

    /// The class beside `.avatar`; none for the medium size.
    pub const fn class(self) -> &'static str {
        match self {
            AvatarSize::Small => "avatar small",
            AvatarSize::Medium => "avatar",
            AvatarSize::Large => "avatar large",
            AvatarSize::XLarge => "avatar xlarge",
            AvatarSize::Fill => "avatar fill",
        }
    }
}

/// The part of an avatar's picture that shows: the point (in % of the picture's width and
/// height) that stays in view and the zoom around it. `AvatarCrop::new(50.0, 25.0, 1.7)` is a
/// portrait zoomed onto a face in its upper quarter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AvatarCrop {
    x: f32,
    y: f32,
    scale: f32,
}

impl Default for AvatarCrop {
    fn default() -> Self {
        AvatarCrop::CENTRE
    }
}

impl AvatarCrop {
    /// The middle of the picture, not zoomed: what an avatar without a crop shows.
    pub const CENTRE: AvatarCrop = AvatarCrop {
        x: 50.0,
        y: 50.0,
        scale: 1.0,
    };

    /// The point `x`, `y` (0 to 100 % of the picture, kept inside) zoomed by `scale` (1 to 4; a
    /// value outside, or not a number, is the nearest end, or 1).
    pub fn new(x: f32, y: f32, scale: f32) -> AvatarCrop {
        let percent = |v: f32| {
            if v.is_finite() {
                v.clamp(0.0, 100.0)
            } else {
                50.0
            }
        };
        AvatarCrop {
            x: percent(x),
            y: percent(y),
            scale: if scale.is_finite() {
                scale.clamp(1.0, 4.0)
            } else {
                1.0
            },
        }
    }

    /// The CSS `object-position` (and `transform-origin`) of the picture: `50% 25%`.
    pub fn position(self) -> String {
        format!("{}% {}%", round(self.x), round(self.y))
    }

    /// The CSS `transform` of the picture: `scale(1.7)`.
    pub fn transform(self) -> String {
        format!("scale({})", round(self.scale))
    }
}

/// `v` with at most two decimals, written plainly (`50`, `1.7`).
fn round(v: f32) -> String {
    let v = (f64::from(v) * 100.0).round() / 100.0;
    format!("{v}")
}

/// The colour the initials take on `background` (`#rrggbb` or `#rgb`): black or white, whichever
/// contrasts more (WCAG 2). `None` for a colour that is not written in hex: the initials keep the
/// theme's colour, so give such a colour only where that reads.
pub fn text_on(background: &str) -> Option<&'static str> {
    use aba_core::contrast::{Rgb, ratio};
    let back = Rgb::parse_hex(background)?;
    let on_black = ratio(back, Rgb(0, 0, 0));
    let on_white = ratio(back, Rgb(255, 255, 255));
    Some(if on_black >= on_white {
        "#000000"
    } else {
        "#ffffff"
    })
}

/// A person's or a thing's avatar: a picture when there is one, else their initials.
///
/// ```ignore
/// <Avatar name="Kai Muster" />
/// <Avatar name="Kai Muster" src="/img/kai.png" size=AvatarSize::Large />
/// // A card's own colour, its portrait zoomed onto the face once its size is known:
/// <Avatar name=card.name colour=card.colour src=card.portrait size=AvatarSize::XLarge
///     crop=crop on_load=Callback::new(move |(w, h)| crop.set(face_crop(w, h))) />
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
    /// The app's own colour behind the initials or the picture (a card's colour: `#7a3e9d`), set
    /// through CSSOM; the initials are black or white, whichever reads better on it
    /// ([`text_on`]; a colour not written in hex keeps the theme's text colour).
    #[prop(optional, into)]
    colour: MaybeProp<String>,
    /// The whole picture in its own shape (a portrait stays a portrait, with rounded corners),
    /// not cut to a circle: `img.avatar.whole`. For the head of a page.
    #[prop(optional)]
    whole: bool,
    /// Shows a part of the picture, zoomed: the picture sits in a frame
    /// (`span.avatar.crop > img.avatar-picture`) and follows this crop.
    #[prop(optional, into)]
    crop: Option<Signal<AvatarCrop>>,
    /// Runs when the picture has loaded, with its natural width and height (to choose a crop by
    /// its shape).
    #[prop(optional)]
    on_load: Option<Callback<(u32, u32)>>,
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
    // The colours and the crop go through CSSOM (Leptos' `style:`), and only in a browser: on the
    // host (the markup tests) the markup carries no style attribute, as the CSP wants.
    let background = move || colour.get().filter(|_| in_browser());
    let foreground = move || {
        colour
            .get()
            .filter(|_| in_browser())
            .and_then(|c| text_on(&c))
            .map(str::to_string)
    };
    let crop_position = move || {
        crop.filter(|_| in_browser())
            .map(|crop| crop.get().position())
    };
    let crop_transform = move || {
        crop.filter(|_| in_browser())
            .map(|crop| crop.get().transform())
    };
    let loaded = move |ev: web_sys::Event| {
        let Some(callback) = on_load else {
            return;
        };
        if let Some(img) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlImageElement>().ok())
        {
            callback.run((img.natural_width(), img.natural_height()));
        }
    };
    move || {
        let picture = src.get().filter(|_| !failed.get());
        match picture {
            Some(url) if crop.is_some() => {
                let framed = format!("{own} crop");
                view! {
                    <span
                        class=move || join_class(&framed, class.get())
                        role=(!decorative).then_some("img")
                        aria-label=move || (!decorative).then(|| name.get())
                        aria-hidden=decorative.then_some("true")
                        style:background-color=background
                    >
                        <img
                            class="avatar-picture"
                            src=url
                            alt=""
                            width=pixels
                            height=pixels
                            style:object-position=crop_position
                            style:transform-origin=crop_position
                            style:transform=crop_transform
                            on:load=loaded
                            on:error=move |_| failed.set(true)
                        />
                    </span>
                }
                .into_any()
            }
            Some(url) => {
                let shape = if whole {
                    format!("{own} whole")
                } else {
                    own.to_string()
                };
                view! {
                    <img
                        class=move || join_class(&shape, class.get())
                        src=url
                        alt=move || if decorative { String::new() } else { name.get() }
                        width=pixels
                        height=pixels
                        style:background-color=background
                        on:load=loaded
                        on:error=move |_| failed.set(true)
                    />
                }
                .into_any()
            }
            None => view! {
                <span
                    class=class_attr(own, class)
                    role=(!decorative).then_some("img")
                    aria-label=move || (!decorative).then(|| name.get())
                    aria-hidden=decorative.then_some("true")
                    style:background-color=background
                    style:color=foreground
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
/// <div class="thumb"><ImageWithFallback src=url alt="" fill=true /></div>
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
    /// Fills a framed parent (a thumbnail's frame with its own size and edge): the picture
    /// covers it and the fallback takes its whole place, with no shape or minimum height of its
    /// own (`.img.fill`, `.img-fallback.fill`).
    #[prop(optional)]
    fill: bool,
    /// The icon the frame shows when the picture is missing or failed (0.8.0): [`Icon::Image`] by
    /// default; an app that knows what the picture would show (a food group) names a matching one.
    #[prop(optional)]
    fallback_icon: Option<Icon>,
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
    let (img_class, fallback_class) = if fill {
        ("img fill", "img-fallback fill")
    } else {
        ("img", "img-fallback")
    };
    move || {
        if failed.get() {
            view! {
                <span
                    class=class_attr(fallback_class, class)
                    role=move || named().then_some("img")
                    aria-label=move || named().then(|| alt.get())
                    aria-hidden=move || (!named()).then_some("true")
                >
                    {icon(fallback_icon.unwrap_or(Icon::Image))}
                </span>
            }
            .into_any()
        } else {
            view! {
                <img
                    class=class_attr(img_class, class)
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
        // a sign in front of a word is skipped; a word of signs only counts for nothing
        assert_eq!(initials("\"Quoted\" name"), "QN");
        assert_eq!(initials("(Group) name"), "GN");
        assert_eq!(initials("Kai & Muster"), "KM");
        assert_eq!(initials("7 Eleven"), "7E");
        assert_eq!(initials("((("), "?");
    }

    #[test]
    fn a_size_has_its_pixels_and_class() {
        assert_eq!(AvatarSize::default(), AvatarSize::Medium);
        assert_eq!(AvatarSize::Medium.pixels(), 40);
        assert_eq!(AvatarSize::Medium.class(), "avatar");
        assert_eq!(AvatarSize::Large.class(), "avatar large");
        assert_eq!(AvatarSize::XLarge.pixels(), 96);
        assert_eq!(AvatarSize::XLarge.class(), "avatar xlarge");
        assert_eq!(AvatarSize::Fill.class(), "avatar fill");
    }

    #[test]
    fn the_initials_are_black_or_white_by_contrast() {
        assert_eq!(text_on("#ffffff"), Some("#000000"));
        assert_eq!(text_on("#fff"), Some("#000000"));
        assert_eq!(text_on("#f5d76e"), Some("#000000"));
        assert_eq!(text_on("#1a1a40"), Some("#ffffff"));
        assert_eq!(text_on("#7a3e9d"), Some("#ffffff"));
        assert_eq!(text_on("rebeccapurple"), None);
        assert_eq!(text_on("#12345"), None);
    }

    #[test]
    fn a_crop_is_kept_inside_the_picture_and_written_for_css() {
        let face = AvatarCrop::new(50.0, 25.0, 1.7);
        assert_eq!(face.position(), "50% 25%");
        assert_eq!(face.transform(), "scale(1.7)");
        let wild = AvatarCrop::new(-5.0, 140.0, 9.0);
        assert_eq!(wild.position(), "0% 100%");
        assert_eq!(wild.transform(), "scale(4)");
        let nan = AvatarCrop::new(f32::NAN, 33.333, f32::INFINITY);
        assert_eq!(nan.position(), "50% 33.33%");
        assert_eq!(nan.transform(), "scale(1)");
        assert_eq!(AvatarCrop::default(), AvatarCrop::CENTRE);
        assert_eq!(AvatarCrop::new(10.0, 10.0, 0.5).transform(), "scale(1)");
    }
}
