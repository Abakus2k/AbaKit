//! A log of what is pressed and what changes on the screen (0.13.0): its words, its lines and its rules, shared by the
//! capture in a browser app (aba-ui), the script of server pages (assets/aba-log.js) and the receiver (aba-kit).
//! Nothing here can hold a text of a page.

pub mod flow;
pub mod line;
pub mod place;
pub mod words;

pub use flow::{Cause, Key, Raw, Recorder, Start};
pub use line::{
    By, ClipKind, CloseHow, EditKind, Event, FaultKind, GoHow, Input, LayerKind, Line, Load, Mode,
    Outcome, Refused, SizeKind, Version,
};
pub use place::{
    BLOCKS, Block, KINDS, Kind, LAYS, Lay, Place, SIDE_FROM, VARIANTS, Variant, ZONES, Zone,
};
pub use words::{Device, Level, Mark, Note, Route, Session, UiName, UiRoutes, Wait, Word};

/// Where lines are sent (`POST`) and where the page of the log is (`GET`), on the app's own address.
pub const LOG_PATH: &str = "/aba/log";
/// Whether this person may record, and what is there: JSON (docs/ui-log.md).
pub const STATE_PATH: &str = "/aba/log/state";
/// The readable cookie that tells a page whether to capture; its value is a [`Mark`].
pub const MARK_COOKIE: &str = "aba_uilog";
/// The device's own cookie: 32 hex digits, `HttpOnly`. No page can read it.
pub const DEVICE_COOKIE: &str = "aba_uilog_id";
/// Lines that wait on the device: one `localStorage` entry per session, this prefix and the session, one line per
/// text line.
pub const WAITING_PREFIX: &str = "aba-uilog:";
/// The count of the day: `YYYY-MM-DD:<lines>` in `localStorage`. Not under [`WAITING_PREFIX`].
pub const DAY_KEY: &str = "aba-uilog.day";
/// In `localStorage`, value `1`: at this address a device must have been switched on by a press ([`Mark::Pressed`]).
/// Not under [`WAITING_PREFIX`].
pub const PRESS_KEY: &str = "aba-uilog.press";
/// One send holds at most this many lines and bytes.
pub const SEND_LINES: usize = 50;
pub const SEND_BYTES: usize = 16 * 1024;
/// What may wait on the device, all sessions together. The oldest lines go first.
pub const WAITING_BYTES: usize = 256 * 1024;
/// Lines a device may write in an app per day, and in one session.
pub const DAY_LINES: u32 = 10_000;
pub const SESSION_LINES: u32 = 3_000;

/// The mark in `cookies` (`document.cookie`, or a `Cookie` header); `None` without one or with an unknown value.
pub fn mark(cookies: &str) -> Option<Mark> {
    cookies.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        if name == MARK_COOKIE {
            Mark::parse(value)
        } else {
            None
        }
    })
}

/// Whether the device records: [`Mark::Itself`] or [`Mark::Pressed`].
pub fn is_marked(cookies: &str) -> bool {
    matches!(mark(cookies), Some(Mark::Itself | Mark::Pressed))
}

/// The cookie lines that store `mark` for a page on `host`, each one `Set-Cookie` header or one assignment to
/// `document.cookie`: readable, `Path=/`, one year, `SameSite=Lax`, `Secure` when `secure`, the domain as
/// `theme::set_cookie_headers` does it.
pub fn mark_lines(mark: Mark, host: &str, secure: bool) -> Vec<String> {
    let secure = if secure { "; Secure" } else { "" };
    let mut lines = Vec::new();
    let domain = crate::theme::cookie_domain(host);
    if domain.is_some() {
        lines.push(format!(
            "{MARK_COOKIE}=; Path=/; Max-Age=0; SameSite=Lax{secure}"
        ));
    }
    let domain = domain.map_or(String::new(), |d| format!("; Domain={d}"));
    lines.push(format!(
        "{MARK_COOKIE}={}; Path=/; Max-Age={}; SameSite=Lax{secure}{domain}",
        mark.word(),
        crate::theme::COOKIE_MAX_AGE
    ));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_reads_three_values_and_no_other() {
        assert_eq!(mark("aba_uilog=itself"), Some(Mark::Itself));
        assert_eq!(mark("a=1; aba_uilog=on; b=2"), Some(Mark::Pressed));
        assert_eq!(mark("aba_uilog=off"), Some(Mark::Off));
        for other in [
            "",
            "aba_uilog=",
            "aba_uilog=yes",
            "aba_uilog=ON",
            "aba_uilog=on ",
            "aba_uilog_id=on",
            "xaba_uilog=on",
            "aba_uilog on",
        ] {
            // A trailing blank is trimmed with the pair, as a browser writes it.
            if other == "aba_uilog=on " {
                assert_eq!(mark(other), Some(Mark::Pressed));
            } else {
                assert_eq!(mark(other), None, "{other}");
            }
        }
        assert!(is_marked("aba_uilog=itself"));
        assert!(is_marked("aba_uilog=on"));
        assert!(!is_marked("aba_uilog=off"));
        assert!(!is_marked(""));
    }

    #[test]
    fn the_mark_lines_for_a_shared_host_a_plain_host_and_a_local_one() {
        let shared = crate::theme::SHARED_DOMAIN;
        let host = format!("pantry.{shared}");
        assert_eq!(
            mark_lines(Mark::Itself, &host, true),
            [
                "aba_uilog=; Path=/; Max-Age=0; SameSite=Lax; Secure".to_string(),
                format!(
                    "aba_uilog=itself; Path=/; Max-Age=31536000; SameSite=Lax; Secure; Domain={shared}"
                ),
            ]
        );
        assert_eq!(
            mark_lines(Mark::Pressed, &host, false),
            [
                "aba_uilog=; Path=/; Max-Age=0; SameSite=Lax".to_string(),
                format!("aba_uilog=on; Path=/; Max-Age=31536000; SameSite=Lax; Domain={shared}"),
            ]
        );
        assert_eq!(
            mark_lines(Mark::Off, "box.example.net", true),
            ["aba_uilog=off; Path=/; Max-Age=31536000; SameSite=Lax; Secure"]
        );
        assert_eq!(
            mark_lines(Mark::Itself, "box.example.net:8443", false),
            ["aba_uilog=itself; Path=/; Max-Age=31536000; SameSite=Lax"]
        );
        assert_eq!(
            mark_lines(Mark::Itself, "127.0.0.1:8080", true),
            ["aba_uilog=itself; Path=/; Max-Age=31536000; SameSite=Lax; Secure"]
        );
        assert_eq!(
            mark_lines(Mark::Pressed, "127.0.0.1:8080", false),
            ["aba_uilog=on; Path=/; Max-Age=31536000; SameSite=Lax"]
        );
    }
}
