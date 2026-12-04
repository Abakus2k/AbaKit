//! The registry of the gallery's pages, one file per worker (owner of this file: foundation).
//!
//! A worker adds pages only in its own file's `pages()`; this file joins them. Each page shows
//! every state of its widgets, each state in a [`state`] section that a browser test finds by
//! `[data-state="<name>"]`.

use leptos::prelude::*;

pub mod existing;
pub mod flows;
pub mod themes;
pub mod widgets;

/// An area of the gallery: one per worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    /// W1: the widgets of 0.3.
    Existing,
    /// W2: the new widgets.
    Widgets,
    /// W3: the flows.
    Flows,
    /// W5: the themes.
    Themes,
}

impl Area {
    pub const ALL: [Area; 4] = [Area::Existing, Area::Widgets, Area::Flows, Area::Themes];

    /// The first path segment: `/existing/...`.
    pub fn slug(self) -> &'static str {
        match self {
            Area::Existing => "existing",
            Area::Widgets => "widgets",
            Area::Flows => "flows",
            Area::Themes => "themes",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Area::Existing => "Existing widgets",
            Area::Widgets => "New widgets",
            Area::Flows => "Flows",
            Area::Themes => "Themes",
        }
    }

    pub fn parse(slug: &str) -> Option<Area> {
        Area::ALL.into_iter().find(|a| a.slug() == slug)
    }

    /// The area's pages, in the order its worker lists them.
    pub fn pages(self) -> Vec<PageDef> {
        match self {
            Area::Existing => existing::pages(),
            Area::Widgets => widgets::pages(),
            Area::Flows => flows::pages(),
            Area::Themes => themes::pages(),
        }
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

/// The line a page shows while its widgets are not built yet.
pub fn not_built(what: &'static str) -> AnyView {
    view! { <p class="muted">{format!("Not built yet: {what}.")}</p> }.into_any()
}
