//! The maud twins of the tools around live values of 0.10.0: the map under a ground track, the QR
//! code, the log and the check list. `check` and `EN` come from the parent file.

use super::*;

use aba_kit::ui::{CheckItem, CheckList, GeoPoint, GroundTrack, LogTail, QrCode, TileLayer};

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &[
    "maud/check-list",
    "maud/check-list-shown",
    "maud/log",
    "maud/qr-code",
    "maud/track-map",
    "tools/qr-code",
    "tools/qr-code-size",
    "tools/qr-code-size-empty",
    "tools/qr-code-too-long",
];

#[test]
fn a_ground_track_on_a_map_names_its_source() {
    let map = TileLayer::new(
        "/tiles/{z}/{x}/{y}.png",
        GeoPoint::new(48.0, 11.0),
        "Map: the survey office",
    )
    .credit_href("/about/map");
    check(
        "maud/track-map",
        GroundTrack::new(EN, "Ground track", &[(0.0, 0.0), (120.0, 90.0)])
            .map(map)
            .render(),
    );
}

#[test]
fn a_qr_code_with_and_without_its_text() {
    check(
        "tools/qr-code",
        QrCode::new(EN, "This page", "https://example.org/a")
            .caption("Open it on another phone")
            .hide_text()
            .render(),
    );
    check("maud/qr-code", QrCode::new(EN, "This page", "A").render());
    check(
        "tools/qr-code-too-long",
        QrCode::new(EN, "This page", "x".repeat(4000))
            .hide_text()
            .render(),
    );
}

#[test]
fn a_qr_code_at_a_fixed_size_keeps_its_square() {
    check(
        "tools/qr-code-size",
        QrCode::new(EN, "This page", "https://example.org/a")
            .size(224.0)
            .hide_text()
            .render(),
    );
    check(
        "tools/qr-code-size-empty",
        QrCode::new(EN, "This page", "")
            .size(224.0)
            .hide_text()
            .render(),
    );
    // A size that is none is as no size.
    let plain = QrCode::new(EN, "This page", "A").render().into_string();
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        let sized = QrCode::new(EN, "This page", "A").size(bad).render();
        assert_eq!(sized.into_string(), plain, "{bad}");
    }
}

#[test]
fn the_last_lines_of_a_log() {
    check(
        "maud/log",
        LogTail::new(EN, "Station", ["12:00:01 pump on", "12:00:02 <valve> off"]).render(),
    );
    let empty = LogTail::new(EN, "Station", Vec::<String>::new()).render();
    assert!(empty.into_string().contains("No lines yet."));
}

#[test]
fn a_check_list_posts_its_ticks() {
    check(
        "maud/check-list",
        CheckList::new(EN, "Before the start")
            .item(CheckItem::new("Valve closed").ticked("14:05:12"))
            .item(CheckItem::new("Area clear"))
            .item(CheckItem::new("Countdown"))
            .action("/checks")
            .render(),
    );
    check(
        "maud/check-list-shown",
        CheckList::new(EN, "Packed")
            .any_order()
            .item(CheckItem::new("Keys").ticked("09:00"))
            .render(),
    );
}
