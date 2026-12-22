//! The maud gallery's page of the tools around live values of 0.10.0, served at `/maud/tools`.

use aba_kit::ui::{CheckItem, CheckList, GeoPoint, GroundTrack, LogTail, QrCode, TileLayer};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "tools",
    title: "Tools around live values",
    about: "0.10.0: the maud twins of the map under GroundTrack, of QrCode, LogTail and CheckList.",
    body: page,
}];

fn page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let map = TileLayer::new(
        "/tiles/{z}/{x}/{y}",
        GeoPoint::new(48.0, 11.0),
        "Map: drawn by the test server",
    )
    .credit_href("/maud/tools");
    let track = [(0.0, 0.0), (30.0, 80.0), (120.0, 90.0)];
    let list = CheckList::new(lang, "Before the start")
        .item(CheckItem::new("Valve closed").ticked("14:05:12"))
        .item(CheckItem::new(
            "Area clear, and everybody who is not needed is behind the fence",
        ))
        .item(CheckItem::new("Countdown"));
    html! {
        (state("track-map", GroundTrack::new(lang, "Ground track", &track).map(map).render()))
        (state("qr-code", QrCode::new(lang, "This page", "https://example.org/station")
            .caption("Open it on another phone").render()))
        (state("log", LogTail::new(lang, "Station",
            (0..40).map(|n| format!("12:00:{n:02} pump {}", if n % 2 == 0 { "on" } else { "off" }))).render()))
        (state("check-list", list.clone().action("/maud/tools").render()))
        (state("check-list-shown", list.render()))
    }
}
