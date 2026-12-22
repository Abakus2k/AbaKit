//! Pictures on a server-rendered page (0.10.0): a row that is scrolled sideways, one picture at a
//! time, without a script. It is what a page without WebAssembly has in the place of aba-ui's
//! `PictureViewer` (whose arrows, zoom and full screen need one); a picture links to its larger
//! version, which the browser shows with its own zoom.

pub use aba_core::picture::Picture;
use aba_core::{Lang, fill, texts};
use maud::{Markup, Render, html};

use super::util::class_list;

/// A row of pictures that snaps to one at a time.
///
/// ```
/// use aba_kit::{Lang, ui::{Picture, PictureStrip}};
///
/// let strip = PictureStrip::new(Lang::English, "Pictures of the dam", [
///     Picture::new("/img/a.jpg", "The dam from the south").caption("Before the rain"),
///     Picture::new("/img/b.jpg", "The spillway").full("/img/b-large.jpg"),
/// ]);
/// let html = maud::Render::render(&strip).into_string();
/// assert!(html.contains("1 of 2") && html.contains(r#"href="/img/b-large.jpg""#));
/// ```
#[derive(Debug, Clone)]
pub struct PictureStrip {
    lang: Lang,
    label: String,
    pictures: Vec<Picture>,
    class: Option<String>,
}

impl PictureStrip {
    pub fn new(
        lang: Lang,
        label: impl Into<String>,
        pictures: impl IntoIterator<Item = Picture>,
    ) -> PictureStrip {
        PictureStrip {
            lang,
            label: label.into(),
            pictures: pictures.into_iter().collect(),
            class: None,
        }
    }

    /// An extra class of the app (layout only).
    pub fn class(mut self, class: impl Into<String>) -> PictureStrip {
        self.class = Some(class.into());
        self
    }
}

impl Render for PictureStrip {
    fn render(&self) -> Markup {
        let count = self.pictures.len().to_string();
        let position = |i: usize| {
            fill(
                texts(self.lang).widgets.position,
                &[("i", &(i + 1).to_string()), ("n", &count)],
            )
        };
        html! {
            div class=(class_list("photo-strip", &[self.class.as_deref()]))
                role="group" aria-label=(self.label) {
                @if self.pictures.is_empty() {
                    p class="photos-none" { (texts(self.lang).live.no_pictures) }
                }
                @for (i, picture) in self.pictures.iter().enumerate() {
                    figure class="photo-strip-item" {
                        a href=(picture.large()) {
                            img class="img" src=(picture.src) alt=(picture.alt)
                                loading=(if i == 0 { "eager" } else { "lazy" });
                        }
                        figcaption {
                            @if self.pictures.len() > 1 {
                                span class="photos-count" { (position(i)) }
                            }
                            @if let Some(caption) = &picture.caption {
                                span { (caption) }
                            }
                        }
                    }
                }
            }
        }
    }
}
