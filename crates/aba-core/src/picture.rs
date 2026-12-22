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
    /// The picture's width and height in pixels (0.11.0), when the app knows them: its place has
    /// its shape before it has loaded.
    pub size: Option<(u32, u32)>,
    /// The name under which the full screen's save link puts the picture away (0.11.0); without
    /// one the browser names it after its address.
    pub file_name: Option<String>,
}

impl Picture {
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Picture {
        Picture {
            src: src.into(),
            alt: alt.into(),
            caption: None,
            full: None,
            size: None,
            file_name: None,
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

    /// The picture's width and height in pixels.
    pub fn size(mut self, width: u32, height: u32) -> Picture {
        self.size = Some((width, height));
        self
    }

    /// The name of the file the full screen's save link writes.
    pub fn file_name(mut self, name: impl Into<String>) -> Picture {
        self.file_name = Some(name.into());
        self
    }

    /// The larger version when there is one, else the picture itself.
    pub fn large(&self) -> &str {
        self.full.as_deref().unwrap_or(&self.src)
    }
}

/// The shape of the covers in a grid of cards (0.11.0; aba-ui's `CoverTiles`, aba-kit's
/// `cover_tiles_shaped`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CoverShape {
    /// A square that the picture fills (0.9.0).
    #[default]
    Square,
    /// Upright, 2:3, with the whole picture in it: a portrait keeps its head.
    Portrait,
}

impl CoverShape {
    /// The classes of the grid's list.
    pub const fn class(self) -> &'static str {
        match self {
            CoverShape::Square => "tiles covers",
            CoverShape::Portrait => "tiles covers portrait-covers",
        }
    }
}
