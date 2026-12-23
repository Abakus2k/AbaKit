//! The settings section of the usage log (0.13.0): fixtures `flows/usage-log*`, and the names a
//! row and a sheet carry for it. The sending, the answers and what moves are tested in the browser
//! (crates/aba-browser-tests/tests/v0130_uilog_section.rs).

use aba_ui::flows::settings::UiLogStill;

use super::*;

/// Every fixture this file compares.
pub(super) const TESTED: &[&str] = &[
    "flows/usage-log",
    "flows/usage-log-elsewhere",
    "flows/usage-log-on",
];

#[test]
fn the_usage_log_s_section_in_its_three_states() {
    let off = en(|| view! { <UiLogStill on=false /> }.to_html());
    check("flows/usage-log", &off);
    // 1766458683214 is 02:58 UTC; in a browser the time is the device's.
    let on = en(|| {
        view! { <UiLogStill on=true waiting=3 today=214 last=1_766_458_683_214.0 /> }.to_html()
    });
    check("flows/usage-log-on", &on);
    let elsewhere = en(|| view! { <UiLogStill records=true waiting=3 /> }.to_html());
    check("flows/usage-log-elsewhere", &elsewhere);
    let german = in_lang(Lang::German, || {
        view! { <UiLogStill on=true waiting=1 today=2 /> }.to_html()
    });
    for word in [
        "Nutzungsprotokoll",
        "Aufzeichnen beenden",
        "2 Zeilen heute",
        "1 warten",
        "Jetzt senden",
        "Protokoll und Export",
    ] {
        assert!(german.contains(word), "{word}: {german}");
    }
}

/// An address without the switch, and a device that does not record: no element at all.
#[test]
fn a_stranger_s_settings_page_has_nothing_of_the_log() {
    for html in [
        en(|| view! { <UiLogStill /> }.to_html()),
        en(|| view! { <UiLogSection /> }.to_html()),
        en(|| view! { <UiLogSection asks=true /> }.to_html()),
    ] {
        assert!(
            !html.contains('<') || aba_contract::norm(&html).is_empty(),
            "{html}"
        );
    }
}

/// `data-ui` stands on a row's link or button and on a sheet's `dialog`; without a
/// name there is none, and a row without a target has nothing to name.
#[test]
fn a_row_and_a_sheet_carry_their_name() {
    let mark = "data-ui=\"save-week.c9f0\"";
    let link =
        en(|| view! { <Row title="Week" link="/week" ui=ui_name!("save-week") /> }.to_html());
    let button = en(|| {
        view! { <Row title="Week" on_click=Callback::new(|()| ()) ui=ui_name!("save-week") /> }
            .to_html()
    });
    for html in [&link, &button] {
        // The attribute stands on the target itself, once.
        let target = html
            .split('<')
            .find(|tag| tag.contains("row-main"))
            .expect("a target");
        let tag = target.split('>').next().unwrap_or(target);
        assert!(tag.contains(mark), "{tag}");
        assert_eq!(html.matches("data-ui").count(), 1, "{html}");
    }
    let plain = en(|| view! { <Row title="Week" ui=ui_name!("save-week") /> }.to_html());
    let unnamed = en(|| view! { <Row title="Week" link="/week" /> }.to_html());
    for html in [plain, unnamed] {
        assert!(!html.contains("data-ui"), "{html}");
    }
    let sheet = |named: bool| {
        en(move || {
            let open = RwSignal::new(false);
            if named {
                view! { <Sheet open title="Week" ui=ui_name!("save-week")>"x"</Sheet> }.into_any()
            } else {
                view! { <Sheet open title="Week">"x"</Sheet> }.into_any()
            }
            .to_html()
        })
    };
    let named = sheet(true);
    let dialog = named
        .split('<')
        .find(|tag| tag.starts_with("dialog"))
        .and_then(|tag| tag.split('>').next())
        .expect("the dialog");
    assert!(dialog.contains(mark), "{named}");
    assert!(!sheet(false).contains("data-ui"));
}
