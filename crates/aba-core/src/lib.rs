//! aba-core: the plain data that the maud side ([aba-kit]) and the Leptos side ([aba-ui]) share,
//! so a server-rendered page and a client-rendered page say, draw and colour the same thing.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`lang`] | [`Lang`], the [`strings!`] macro, [`fill`], [`plural`], [`check_entries`] |
//! | [`texts`] | the built-in German and English texts of every widget, one table per area |
//! | [`avatar`] | `initials` and `AvatarSize`: what the avatar of both twins shares (0.9.0) |
//! | [`icon`](mod@icon) | [`Icon`]: the drawings of the icon set |
//! | [`theme`] | the palettes, the schemes and the `aba_theme` cookie value |
//! | [`tokens`] | the token table and the token CSS generated from it |
//! | [`checklist`] | items ticked off by hand in their order (0.10.0) |
//! | [`contrast`] | the contrast ratio of two colours |
//! | [`bearing`] | directions, compass words and distances on the ground (0.10.0) |
//! | [`chart`] | the chart geometry both chart twins share: scales, ticks, paths, line and bar layouts (0.6.0) |
//! | [`count`] | the count on an icon button: what the badge shows and how the name says it (0.11.0) |
//! | [`gauge`] | the geometry of the gauge: zones, marker, bar and arc (0.10.0) |
//! | [`key`] | a colour key outside a chart: swatch colours and shapes (0.11.0) |
//! | [`kept`] | the words whose room a badge or a button keeps (`widest_of`, 0.12.0) |
//! | [`picture`] | one picture of a series (0.10.0) |
//! | [`sideview`] | the geometry of a thing drawn to scale from the side: outlines, marks, labels, ruler (0.11.0) |
//! | [`scrub`] | the marks and the selected part along a slider over a time (0.10.0) |
//! | [`timeline`] | the steps of an expected sequence and where it stands (0.10.0) |
//! | [`live`] | the states of a live value, their words and icons (0.10.0) |
//! | [`meter`] | what a progress bar and a meter of both twins share: harmless numbers and the value text (0.11.0) |
//! | [`nav`] | where the entries of the navigation go: settings last, at most five places (0.13.0) |
//! | [`tiles`] | places on the earth, and which map tiles lie under a plan view (0.10.0) |
//! | [`track`] | the geometry of a plan view in metres around an origin (0.10.0) |
//! | [`answer`] | an answer as a light: yes, no or not known, its sign, state and word (0.12.0) |
//! | [`table`] | the classes of a table with fixed columns (0.12.0) |
//! | [`format`] | numbers, money, percent and durations as a page writes them, in both languages (0.6.0) |
//! | `markdown` | `to_html` and `safe_url`: the Markdown renderer of both twins (feature `markdown`) |
//! | `qr` | a text as the drawing of a QR code (feature `qr`, 0.10.0) |
//! | [`uilog`] | the usage log: its words, its lines and its rules (0.13.0) |
//!
//! No dependencies without features: it builds for `wasm32-unknown-unknown` and for the host.
//! The feature `markdown` adds pulldown-cmark, `qr` adds qrcode without its pictures (both pure
//! Rust); aba-ui and aba-kit turn them on.
//!
//! [aba-kit]: https://github.com/Abakus2k/AbaKit
//! [aba-ui]: https://github.com/Abakus2k/AbaKit/tree/main/crates/aba-ui

pub mod answer;
pub mod avatar;
pub mod bearing;
pub mod chart;
pub mod checklist;
pub mod contrast;
pub mod count;
pub mod format;
pub mod gauge;
pub mod icon;
pub mod kept;
pub mod key;
pub mod lang;
pub mod live;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod meter;
pub mod nav;
pub mod picture;
#[cfg(feature = "qr")]
pub mod qr;
pub mod scrub;
pub mod sideview;
pub mod table;
pub mod texts;
pub mod theme;
pub mod tiles;
pub mod timeline;
pub mod tokens;
pub mod track;
pub mod uilog;

pub use icon::Icon;
pub use lang::{Lang, check_entries, fill, placeholders, plural};
pub use texts::{Texts, texts};
