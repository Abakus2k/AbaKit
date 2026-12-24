//! The registry of the gallery's pages, one file per area.
//!
//! An area adds its pages in its own file's `pages()`; this file joins them. Each page shows
//! every state of its widgets, each state in a [`state`] section that a browser test finds by
//! `[data-state="<name>"]`.

use leptos::prelude::*;

pub mod existing;
pub mod flows;
pub mod themes;
pub mod widgets;
// Since 0.5.0 `blocks.rs` and `choice.rs` add pages to any area.
pub mod blocks;
pub mod choice;
// Since 0.7.0 `shown.rs` adds the values that show (a signal's maximum, highlighted chips).
pub mod shown;
// Since 0.6.0 the charts and the data widgets have an area each.
pub mod charts;
pub mod data;
// Since 0.7.0 `dock.rs` adds the floating button and the dock.
pub mod dock;
// Since 0.7.0 `pwa.rs` shows the offline page of the installable-app module.
pub mod pwa;
// Since 0.9.0 `v090_theme.rs` shows the pill radius, the number field width and the delete
// flow's own copy.
pub mod v090_theme;
// Since 0.9.0 `menu.rs` adds the buttons that open something, the file picker and the action menu.
pub mod menu;
// Since 0.9.0 `v090_tiles.rs` shows the small avatar sizes, the stack, cards with a cover, the key
// and value list and a row's end icon.
pub mod v090_tiles;
// Since 0.9.0 `v090_fields.rs` shows the colour field, the text field that cancels on Escape, the
// radio group with a control beside each option and the editor whose Save can be held.
pub mod v090_fields;
// Since 0.10.0 `live.rs` shows the live displays, some of them with a feed of ten values a second.
pub mod live;
// Since 0.10.0 `live_charts.rs` shows the live chart, the ground track and the bearing pointer.
pub mod live_charts;
// Since 0.10.0 `tools.rs` shows the tools around live values.
pub mod tools;
// Since 0.11.0 `v0110_charts.rs` shows what the live chart got.
pub mod v0110_charts;
// Since 0.11.0 `v0110_track.rs` shows the ground track's areas, dots and moving marks.
pub mod v0110_track;
// Since 0.11.0 `v0110_sideview.rs` shows a thing drawn to scale from the side.
pub mod v0110_sideview;
// Since 0.11.0 `v0110_hold.rs` shows what the held button tells, its key, its gap and its sizes.
pub mod v0110_hold;
// Since 0.11.0 `v0110_live.rs` shows the problem step, the large bearing pointer, the big notice and
// the sun and moon icons.
pub mod v0110_live;
// Since 0.11.0 `v0110_rows.rs` shows the row body, the disclosure line, cards without a cover, the
// Stat that is a target, the colour key and two fields side by side.
pub mod v0110_rows;
// Since 0.11.0 `v0110_frame.rs` shows the app frame whose title comes from its navigation.
pub mod v0110_frame;
// Since 0.11.0 `v0110_pictures.rs` shows the picture strip, the full screen on its own, the
// picker's preview shapes and the upright covers.
pub mod v0110_pictures;
// Since 0.11.0 `v0110_buttons.rs` shows the count badge, link faces, busy buttons, the menu and a
// failing load.
pub mod v0110_buttons;
// Since 0.11.0 `v0110_data.rs` shows rows that keep their record, Markdown tables and meter texts.
pub mod v0110_data;
// Since 0.12.0 `v0120_over.rs` shows the notice over the page, a sheet and the pictures.
pub mod v0120_over;
// Since 0.12.0 `v0120_press.rs` shows readouts that are pressed and that keep the room of words.
pub mod v0120_press;
// Since 0.12.0 `v0120_fill.rs` shows the live chart that fills its box.
pub mod v0120_fill;
// Since 0.12.0 `v0120_fixed.rs` shows tables with widths and the lights for an answer.
pub mod v0120_fixed;
// `v0120_words.rs` shows the badge and the button that keep their size, and the fixed QR code.
pub mod v0120_words;
// Since 0.13.0 `v0130_nav.rs` shows the settings entry and five places in a phone's bar.
pub mod v0130_nav;
// Since 0.13.0 `v0130_head.rs` shows the head of a screen, the offline line and the start of the frame.
pub mod v0130_head;
// Since 0.13.0 `v0130_one_screen.rs` shows a page exactly one screen high that keeps the bar.
pub mod v0130_one_screen;
// Since 0.13.0 `v0130_layout.rs` holds the layout check's demo app and its wrong screen.
pub mod v0130_layout;
// Since 0.13.0 `v0130_rows.rs` shows lamps as links and in folds, and texts of fixed lines.
pub mod v0130_rows;
// Since 0.13.0 `v0130_uilog_section.rs` shows the usage log's settings section and what waits on the
// device.
pub mod v0130_uilog_section;
// Since 0.13.0 `v0130_uilog_names.rs` shows names on buttons and what widgets tell the usage log.
pub mod v0130_uilog_names;
// Since 0.13.0 `v0130_hold.rs` shows the held button: the finger is off, ended by the program, over a sheet.
pub mod v0130_hold;
// Since 0.13.0 `v0130_uilog.rs` holds the usage log's demo app (`/?demo=uilog`) and its quiet part.
pub mod v0130_uilog;

/// An area of the gallery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    /// The widgets of 0.3.
    Existing,
    /// The new widgets.
    Widgets,
    /// The flows.
    Flows,
    /// The themes.
    Themes,
    /// The charts of 0.6.0 (`charts.rs`).
    Charts,
    /// The data widgets of 0.6.0 (`data.rs`).
    Data,
}

impl Area {
    pub const ALL: [Area; 6] = [
        Area::Existing,
        Area::Widgets,
        Area::Flows,
        Area::Themes,
        Area::Charts,
        Area::Data,
    ];

    /// The first path segment: `/existing/...`.
    pub fn slug(self) -> &'static str {
        match self {
            Area::Existing => "existing",
            Area::Widgets => "widgets",
            Area::Flows => "flows",
            Area::Themes => "themes",
            Area::Charts => "charts",
            Area::Data => "data",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Area::Existing => "Existing widgets",
            Area::Widgets => "New widgets",
            Area::Flows => "Flows",
            Area::Themes => "Themes",
            Area::Charts => "Charts",
            Area::Data => "Data widgets",
        }
    }

    pub fn parse(slug: &str) -> Option<Area> {
        Area::ALL.into_iter().find(|a| a.slug() == slug)
    }

    /// The area's pages, in the order its file lists them, then the pages the 0.5.0 files
    /// (`choice.rs`, `blocks.rs`) add to it.
    pub fn pages(self) -> Vec<PageDef> {
        let mut pages = match self {
            Area::Existing => existing::pages(),
            Area::Widgets => widgets::pages(),
            Area::Flows => flows::pages(),
            Area::Themes => themes::pages(),
            Area::Charts | Area::Data => Vec::new(),
        };
        pages.extend(choice::pages(self));
        pages.extend(shown::pages(self));
        pages.extend(blocks::pages(self));
        pages.extend(charts::pages(self));
        pages.extend(data::pages(self));
        pages.extend(dock::pages(self));
        pages.extend(pwa::pages(self));
        pages.extend(v090_theme::pages(self));
        pages.extend(menu::pages(self));
        pages.extend(v090_tiles::pages(self));
        pages.extend(v090_fields::pages(self));
        pages.extend(live::pages(self));
        pages.extend(live_charts::pages(self));
        pages.extend(tools::pages(self));
        pages.extend(v0110_charts::pages(self));
        pages.extend(v0110_track::pages(self));
        pages.extend(v0110_sideview::pages(self));
        pages.extend(v0110_hold::pages(self));
        pages.extend(v0110_live::pages(self));
        pages.extend(v0110_rows::pages(self));
        pages.extend(v0110_frame::pages(self));
        pages.extend(v0110_pictures::pages(self));
        pages.extend(v0110_buttons::pages(self));
        pages.extend(v0110_data::pages(self));
        pages.extend(v0120_over::pages(self));
        pages.extend(v0120_press::pages(self));
        pages.extend(v0120_fill::pages(self));
        pages.extend(v0120_fixed::pages(self));
        pages.extend(v0120_words::pages(self));
        pages.extend(v0130_nav::pages(self));
        pages.extend(v0130_head::pages(self));
        pages.extend(v0130_one_screen::pages(self));
        pages.extend(v0130_layout::pages(self));
        pages.extend(v0130_rows::pages(self));
        pages.extend(v0130_uilog_section::pages(self));
        pages.extend(v0130_uilog_names::pages(self));
        pages.extend(v0130_hold::pages(self));
        pages.extend(v0130_uilog::pages(self));
        pages
    }
}

/// How a page sits in the gallery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    /// Below the gallery's bar, inside its `<main>`: for widgets.
    Gallery,
    /// Alone on the page, no bar and no `<main>` around it: for a page that brings its own shell
    /// (Shell, AppFrame). The switches still follow `?scheme=`, `?palette=` and `?lang=`.
    Bare,
}

/// One page of the gallery.
#[derive(Clone, Copy)]
pub struct PageDef {
    /// The second path segment, unique in the area: `/widgets/<slug>`.
    pub slug: &'static str,
    /// The page's heading.
    pub title: &'static str,
    /// One line on what it shows (in the lists).
    pub about: &'static str,
    pub frame: Frame,
    /// The page's content (below its heading for [`Frame::Gallery`]).
    pub view: fn() -> AnyView,
}

/// The page at `/<area>/<slug>`.
pub fn find(area: &str, slug: &str) -> Option<(Area, PageDef)> {
    let area = Area::parse(area)?;
    area.pages()
        .into_iter()
        .find(|p| p.slug == slug)
        .map(|p| (area, p))
}

/// One state of a widget on a page: a section with a small heading, found by a test as
/// `[data-state="<name>"]`. `name` is unique on its page (kebab-case: `primary-busy`).
pub fn state(name: &'static str, body: impl IntoView + 'static) -> impl IntoView {
    view! {
        <section class="gallery-state" data-state=name>
            <h2>{name}</h2>
            {body}
        </section>
    }
}
