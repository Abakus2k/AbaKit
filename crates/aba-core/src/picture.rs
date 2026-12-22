//! One picture of a series (0.10.0): what aba-ui's `PictureViewer` and aba-kit's `PictureStrip`
//! show.

/// A picture: its address, what it shows and, where there is more to say, a caption.
///
/// ```
/// use aba_core::picture::Picture;
///
/// let dam = Picture::new("/img/dam-800.jpg", "The dam from the south")
///     .full("/img/dam-4000.jpg")
///     .caption("Water level 12.4 m");
/// assert_eq!(dam.large(), "/img/dam-4000.jpg");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Picture {
    pub src: String,
    /// What the picture shows, for whoever does not see it.
    pub alt: String,
    pub caption: Option<String>,
    /// The address of a larger version, for the full screen and its zoom.
    pub full: Option<String>,
}

impl Picture {
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Picture {
        Picture {
            src: src.into(),
            alt: alt.into(),
            caption: None,
            full: None,
        }
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Picture {
        self.caption = Some(caption.into());
        self
    }

    pub fn full(mut self, src: impl Into<String>) -> Picture {
        self.full = Some(src.into());
        self
    }

    /// The larger version when there is one, else the picture itself.
    pub fn large(&self) -> &str {
        self.full.as_deref().unwrap_or(&self.src)
    }
}
