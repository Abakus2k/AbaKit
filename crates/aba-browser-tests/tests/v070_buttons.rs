//! 0.7.0: the buttons and the segmented control on the gallery page `/widgets/buttons-v070`, in
//! headless Chrome under the production CSP. One pause and resume button changes its icon and its
//! name while it stays the same element; a pressed toggle whose face is the app's own content is
//! named by its label and says which one is chosen; a segmented control whose options are data
//! keeps its place when an option is added, and its arrow keys, Home and End skip a disabled
//! option (which is no Tab stop either).

use aba_browser_tests::{Session, View};

/// A phone in English: the texts of the gallery.
const EN: View = View::phone().lang("en");

/// The section of a state on the open page.
fn st(name: &str) -> String {
    format!("[data-state='{name}']")
}

/// The drawing of the first icon in `selector`, as its `path` data.
fn drawing(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "[...document.querySelectorAll(\"{selector} svg.icon path\")].map(p => p.getAttribute('d')).join('|')"
    ))
}

/// The texts of the segmented control's buttons, and whether each is pressed, disabled, a Tab stop.
fn options(s: &Session) -> Vec<(String, bool, bool, bool)> {
    s.eval(&format!(
        "[...document.querySelectorAll(\"{} .segmented-options button\")].map(b => \
         [b.textContent.trim(), b.getAttribute('aria-pressed') === 'true', b.disabled, b.tabIndex === 0])",
        st("segmented-data")
    ))
}

fn chosen(s: &Session) -> String {
    s.text(&format!("{} [data-chosen]", st("segmented-data")))
}

#[test]
fn the_buttons_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page("/widgets/buttons-v070");
}

#[test]
fn one_toggle_changes_its_icon_and_its_name_and_stays_the_same_button() {
    let mut s = Session::new();
    s.open("/widgets/buttons-v070", EN);
    assert_eq!(s.count("[style]"), 0, "an inline style");
    let button = format!("{} button.btn", st("pause-toggle"));
    let icon_button = format!("{} button.icon-btn", st("pause-toggle"));
    assert_eq!(s.count(&button), 1, "one button, not two that take turns");
    assert_eq!(s.text(&button), "Pause");
    assert_eq!(s.attr(&icon_button, "aria-label").as_deref(), Some("Pause"));
    let pause_drawing = drawing(&s, &button);
    assert!(!pause_drawing.is_empty());
    // The same element survives the click (it is not rebuilt): a mark set on it stays.
    let _: bool = s.eval(&format!(
        "(() => {{ document.querySelector(\"{button}\").dataset.mark = 'same'; return true; }})()"
    ));
    s.click(&button);
    s.wait_until(
        &format!("document.querySelector(\"{button}\").textContent.trim() === 'Resume'"),
        3_000,
    );
    assert_eq!(s.attr(&button, "data-mark").as_deref(), Some("same"));
    assert_ne!(drawing(&s, &button), pause_drawing, "the icon follows");
    assert_eq!(s.count(&format!("{button} svg.icon")), 1, "one icon");
    assert_eq!(
        s.attr(&icon_button, "aria-label").as_deref(),
        Some("Resume")
    );
    assert_eq!(s.attr(&icon_button, "title").as_deref(), Some("Resume"));
    assert_ne!(drawing(&s, &icon_button), pause_drawing);
    s.assert_ax("button", "Resume");
    // The icon button toggles it back; the count is the number of clicks.
    s.click(&icon_button);
    s.wait_until(
        &format!("document.querySelector(\"{button}\").textContent.trim() === 'Pause'"),
        3_000,
    );
    assert_eq!(drawing(&s, &button), pause_drawing);
    assert_eq!(s.text(&format!("{} [data-count]", st("pause-toggle"))), "2");
    s.assert_clean();
}

#[test]
fn a_pose_face_is_named_by_its_label_and_says_which_is_chosen() {
    let mut s = Session::new();
    s.open("/widgets/buttons-v070", EN);
    let face = |n: usize| format!("{} .btn.face:nth-child({n})", st("pose-face"));
    assert_eq!(s.count(&format!("{} .btn.face", st("pose-face"))), 3);
    assert_eq!(s.attr(&face(1), "aria-pressed").as_deref(), Some("true"));
    assert_eq!(s.attr(&face(2), "aria-pressed").as_deref(), Some("false"));
    // The face (an icon and a word) is content; the name is the label.
    assert_eq!(s.attr(&face(2), "aria-label").as_deref(), Some("Lunge"));
    s.assert_ax("button", "Lunge");
    let node = s.ax_of(&face(1));
    assert_eq!(node.name, "Squat");
    assert_eq!(node.prop("pressed"), "true");
    // A face is at least a 44 px target.
    let height: f64 = s.eval(&format!(
        "document.querySelector(\"{}\").getBoundingClientRect().height",
        face(2)
    ));
    assert!(height >= 44.0, "{height}");
    s.click(&face(2));
    s.wait_until(
        &format!(
            "document.querySelector(\"{}\").getAttribute('aria-pressed') === 'true'",
            face(2)
        ),
        3_000,
    );
    assert_eq!(s.attr(&face(1), "aria-pressed").as_deref(), Some("false"));
    assert_eq!(
        s.text(&format!("{} [data-chosen]", st("pose-face"))),
        "Lunge"
    );
    // A keyboard does the same: the focus on the third, Enter.
    s.focus(&face(3));
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector(\"{}\").getAttribute('aria-pressed') === 'true'",
            face(3)
        ),
        3_000,
    );
    assert_eq!(
        s.text(&format!("{} [data-chosen]", st("pose-face"))),
        "Plank"
    );
    s.assert_clean();
}

#[test]
fn the_arrow_keys_skip_a_disabled_option_and_it_is_no_tab_stop() {
    let mut s = Session::new();
    s.open("/widgets/buttons-v070", EN);
    assert_eq!(
        options(&s),
        [
            ("Day".to_string(), false, false, false),
            ("Week".to_string(), true, false, true),
            ("Month".to_string(), false, true, false),
        ]
    );
    let buttons = format!("{} .segmented-options button", st("segmented-data"));
    s.focus(&format!("{buttons}:nth-child(2)"));
    // Right from Week: Month is off, so the choice wraps to Day.
    s.press("ArrowRight");
    s.wait_until(
        &format!(
            "document.querySelector(\"{buttons}:nth-child(1)\").getAttribute('aria-pressed') === 'true'"
        ),
        3_000,
    );
    assert_eq!(chosen(&s), "1");
    assert_eq!(s.focused().text, "Day", "the focus moved with the choice");
    // Left from Day wraps past the disabled Month to Week.
    s.press("ArrowLeft");
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Week'",
        3_000,
    );
    assert_eq!(chosen(&s), "7");
    // End goes to the last option that is on: Week.
    s.press("Home");
    s.wait_until("document.activeElement.textContent.trim() === 'Day'", 3_000);
    s.press("End");
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Week'",
        3_000,
    );
    assert_eq!(chosen(&s), "7");
    assert_eq!(
        s.text(&format!("{} [data-changes]", st("segmented-data"))),
        "1,7,1,7",
        "every key choice ran on_change"
    );
    // Exactly one Tab stop.
    let stops = options(&s).iter().filter(|o| o.3).count();
    assert_eq!(stops, 1);
    s.assert_clean();
}

#[test]
fn options_that_are_data_keep_the_choice_and_a_switched_on_option_is_reachable() {
    let mut s = Session::new();
    s.open("/widgets/buttons-v070", EN);
    let add = format!("{} .btn-row button:nth-child(1)", st("segmented-data"));
    let data = format!("{} .btn-row button:nth-child(2)", st("segmented-data"));
    s.click(&add);
    s.wait_until(
        &format!(
            "document.querySelectorAll(\"{} .segmented-options button\").length === 4",
            st("segmented-data")
        ),
        3_000,
    );
    let now = options(&s);
    assert_eq!(now[3].0, "Year");
    assert!(now[1].1, "Week is still chosen");
    assert!(now[2].2 && !now[3].2, "Month is off, Year is on");
    // The month gets its data: the option is on at once, and the arrow key reaches it.
    s.click(&data);
    s.wait_until(
        &format!(
            "!document.querySelector(\"{} .segmented-options button:nth-child(3)\").disabled",
            st("segmented-data")
        ),
        3_000,
    );
    s.focus(&format!(
        "{} .segmented-options button:nth-child(2)",
        st("segmented-data")
    ));
    s.press("ArrowRight");
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Month'",
        3_000,
    );
    assert_eq!(chosen(&s), "30");
    s.press("ArrowRight");
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Year'",
        3_000,
    );
    assert_eq!(chosen(&s), "365");
    s.assert_clean();
}
