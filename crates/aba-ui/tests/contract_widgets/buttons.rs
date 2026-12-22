//! The markup contract of the buttons of 0.7.0 (docs/markup-contract.md, section 2): the
//! button's own face (children), `autofocus`, an icon that is a signal, and the segmented
//! control with options that are data and options that are switched off. Each widget is
//! rendered on the host (Leptos' `ssr`) and compared with its fixture in
//! tests/contract/widgets/, which the maud twin matches too (tests/contract_maud/buttons.rs of
//! aba-kit). What a click or a key does is tested in the browser
//! (crates/aba-browser-tests/tests/v070_buttons.rs).
//!
//! The buttons add no built-in text: the label, the name and the options are the app's own, so
//! the German and the English page differ only where the app's texts do (the second test of each
//! kind below renders in German to show that nothing is written in English by the widget).

use super::*;

/// Every fixture this file compares; the coverage test in `contract_widgets.rs` joins it with
/// the others.
pub(super) const TESTED: &[&str] = &[
    "widgets/action-menu-closed",
    "widgets/action-menu-open",
    "widgets/button-autofocus",
    "widgets/button-disclosure",
    "widgets/button-expanded",
    "widgets/button-expanded-open",
    "widgets/button-face",
    "widgets/button-face-named",
    "widgets/button-practice",
    "widgets/file-picker",
    "widgets/file-picker-busy",
    "widgets/file-picker-camera",
    "widgets/icon-button-menu",
    "widgets/icon-link-button",
    "widgets/action-menu-choices",
    "widgets/button-link-off",
    "widgets/file-picker-waiting",
    "widgets/icon-button-badge",
    "widgets/icon-button-badge-many",
    "widgets/icon-button-busy",
    "widgets/icon-button-pressed",
    "widgets/link-button-face",
    "widgets/menu-maud-choices",
    "widgets/scroll-more-failed",
];

#[test]
fn a_button_with_children_is_a_pressed_toggle_named_by_its_label() {
    check("widgets/button-face", || {
        view! {
            <Button label="Squat" pressed=true>
                <img src="/squat.png" alt="" />
            </Button>
        }
    });
    // Not pressed: `aria-pressed="false"`, the face and the name stay.
    let off = render(Lang::English, || {
        view! {
            <Button label="Squat" pressed=false>
                <img src="/squat.png" alt="" />
            </Button>
        }
    });
    assert!(off.contains(r#"aria-pressed="false""#), "{off}");
    assert!(off.contains(r#"aria-label="Squat""#), "{off}");
    // The label is not shown as text when the children are the face.
    assert!(!off.contains("<span>Squat</span>"), "{off}");
}

#[test]
fn a_face_takes_the_apps_own_name_and_markup() {
    check("widgets/button-face-named", || {
        view! {
            <Button label="Yes" aria_label="Yes, move it">
                <strong>"Yes"</strong>
                " "
                <small>"move it to tomorrow"</small>
            </Button>
        }
    });
}

#[test]
fn a_face_with_a_label_the_same_as_its_name_still_writes_the_name() {
    // A text button leaves out an aria-label that repeats its text; a face has no text.
    let plain = render(Lang::German, || view! { <Button label="Hocke" /> });
    assert!(!plain.contains("aria-label"), "{plain}");
    let face = render(Lang::German, || {
        view! {
            <Button label="Hocke" aria_label="Hocke">
                <img src="/squat.png" alt="" />
            </Button>
        }
    });
    assert!(face.contains(r#"aria-label="Hocke""#), "{face}");
}

#[test]
fn autofocus_is_the_attribute_and_only_when_asked() {
    check("widgets/button-autofocus", || {
        view! { <Button label="No" autofocus=true /> }
    });
    let plain = render(Lang::English, || view! { <Button label="No" /> });
    assert!(!plain.contains("autofocus"), "{plain}");
}

#[test]
fn the_icon_of_a_button_may_be_a_signal_a_value_or_none() {
    let paused = RwSignal::new(true);
    let icon = Signal::derive(move || {
        if paused.get() {
            Icon::Play
        } else {
            Icon::Pause
        }
    });
    let play = render(Lang::English, || view! { <Button label="Go" icon /> });
    paused.set(false);
    let pause = render(Lang::English, || view! { <Button label="Go" icon /> });
    assert_ne!(play, pause, "the drawing follows the signal");
    let fixed = render(Lang::English, || {
        view! { <Button label="Go" icon=Icon::Pause /> }
    });
    assert_eq!(pause, fixed, "a signal draws what the same value draws");
    let nothing: Option<Icon> = None;
    let none = render(Lang::English, || {
        view! { <Button label="Go" icon=nothing /> }
    });
    assert!(!none.contains("<svg"), "{none}");
    // IconButton and LinkButton take the same.
    let icon_only = render(Lang::English, || view! { <IconButton icon label="Go" /> });
    assert!(icon_only.contains("<svg"), "{icon_only}");
    let link = render(Lang::English, || {
        view! { <LinkButton href="/x" label="Go" icon /> }
    });
    assert!(link.contains("<svg"), "{link}");
}

// ---- Segmented -----------------------------------------------------------------------------

fn ranges() -> Vec<(u8, Signal<String>)> {
    [(1u8, "Day"), (7, "Week"), (30, "Month")]
        .into_iter()
        .map(|(value, text)| (value, Signal::stored(text.to_string())))
        .collect()
}

/// The `disabled` and `tabindex` of each button, in order, read out of the markup.
fn buttons_of(html: &str) -> Vec<(bool, String)> {
    html.split("<button")
        .skip(1)
        .map(|part| {
            let head = part.split('>').next().unwrap_or_default();
            let tab = head
                .split("tabindex=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or_default()
                .to_string();
            (head.contains("disabled"), tab)
        })
        .collect()
}

#[test]
fn segmented_options_may_be_a_vec_or_a_signal() {
    let chosen = RwSignal::new(7u8);
    let from_vec = render(Lang::English, || {
        view! { <Segmented label="Range" options=ranges() value=chosen /> }
    });
    let from_signal = render(Lang::English, || {
        let options = RwSignal::new(ranges());
        view! { <Segmented label="Range" options value=chosen /> }
    });
    assert_eq!(
        from_vec.replace("<!---->", ""),
        from_signal.replace("<!---->", "")
    );
    assert_eq!(from_vec.matches("<button").count(), 3, "{from_vec}");
    assert!(
        from_vec.contains(r#"aria-pressed="true""#) && from_vec.contains("Week"),
        "{from_vec}"
    );
}

#[test]
fn a_disabled_option_is_a_disabled_button_and_never_the_tab_stop() {
    let chosen = RwSignal::new(1u8);
    let html = render(Lang::English, || {
        view! {
            <Segmented
                label="Range"
                options=ranges()
                value=chosen
                option_disabled=Callback::new(|range: u8| range == 1 || range == 30)
            />
        }
    });
    // Day is chosen but off: the first option that is on takes the Tab stop.
    assert_eq!(
        buttons_of(&html),
        vec![
            (true, "-1".to_string()),
            (false, "0".to_string()),
            (true, "-1".to_string())
        ],
        "{html}"
    );
    let on = RwSignal::new(30u8);
    let html = render(Lang::German, || {
        view! {
            <Segmented
                label="Zeitraum"
                options=ranges()
                value=on
                option_disabled=Callback::new(|range: u8| range == 7)
            />
        }
    });
    assert_eq!(
        buttons_of(&html),
        vec![
            (false, "-1".to_string()),
            (true, "-1".to_string()),
            (false, "0".to_string())
        ],
        "{html}"
    );
}

#[test]
fn a_disabled_control_disables_every_option() {
    let chosen = RwSignal::new(1u8);
    let html = render(Lang::English, || {
        view! { <Segmented label="Range" options=ranges() value=chosen disabled=true /> }
    });
    assert!(buttons_of(&html).iter().all(|(off, _)| *off), "{html}");
    // Nothing can have the focus: the chosen one stays the nominal stop, as before 0.7.0.
    assert_eq!(buttons_of(&html)[0].1, "0", "{html}");
}

// ---- 0.9.0: a button that opens something -------------------------------------------------

#[test]
fn a_button_that_opens_a_popup_says_what_and_whether_it_is_open() {
    check("widgets/button-expanded", || {
        view! { <Button label="Add" haspopup=Haspopup::Dialog expanded=false /> }
    });
    check("widgets/button-expanded-open", || {
        view! { <Button label="Options" haspopup=Haspopup::Menu expanded=true /> }
    });
}

#[test]
fn expanded_follows_a_signal_and_a_disclosure_has_no_haspopup() {
    check("widgets/button-disclosure", || {
        view! { <Button label="Filters" expanded=true /> }
    });
    let open = RwSignal::new(false);
    let closed = render(Lang::English, || {
        view! { <Button label="Filters" expanded=open /> }
    });
    open.set(true);
    let opened = render(Lang::English, || {
        view! { <Button label="Filters" expanded=open /> }
    });
    assert!(closed.contains(r#"aria-expanded="false""#), "{closed}");
    assert!(opened.contains(r#"aria-expanded="true""#), "{opened}");
    assert!(
        !closed.contains("aria-haspopup") && !opened.contains("aria-haspopup"),
        "{closed}"
    );
}

#[test]
fn neither_attribute_is_written_when_the_app_sets_none() {
    for html in [
        render(Lang::English, || view! { <Button label="Save" /> }),
        render(Lang::English, || {
            view! { <IconButton icon=Icon::Edit label="Edit" /> }
        }),
    ] {
        assert!(
            !html.contains("aria-expanded") && !html.contains("aria-haspopup"),
            "{html}"
        );
    }
}

#[test]
fn an_icon_button_that_opens_a_menu_keeps_its_name_and_tooltip() {
    check("widgets/icon-button-menu", || {
        view! {
            <IconButton
                icon=Icon::DotsVertical
                label="More actions"
                haspopup=Haspopup::Menu
                expanded=false
            />
        }
    });
    for (popup, word) in [(Haspopup::Listbox, "listbox"), (Haspopup::Dialog, "dialog")] {
        let html = render(Lang::English, || {
            view! { <IconButton icon=Icon::Plus label="Add" haspopup=popup /> }
        });
        assert!(
            html.contains(&format!(r#"aria-haspopup="{word}""#)) && !html.contains("aria-expanded"),
            "{html}"
        );
    }
}

// ---- 0.9.0: an icon-only link ----------------------------------------------------------------

#[test]
fn an_icon_link_is_a_link_with_a_name_and_the_same_tooltip() {
    check("widgets/icon-link-button", || {
        view! { <IconLinkButton href="/recipes" icon=Icon::Back label="All recipes" /> }
    });
    // A German page: the app's own words, nothing of the widget's.
    let de = render(Lang::German, || {
        view! { <IconLinkButton href="/rezepte/neu" icon=Icon::Plus label="Neues Rezept" /> }
    });
    assert!(
        de.contains(r#"aria-label="Neues Rezept" title="Neues Rezept""#) && !de.contains("<button"),
        "{de}"
    );
    // The app's class (layout) goes after the widget's own; an on_click leaves no mark.
    let extra = render(Lang::English, || {
        view! {
            <IconLinkButton
                href="/x"
                icon=Icon::Back
                label="Back"
                class="muted"
                on_click=Callback::new(|()| {})
            />
        }
    });
    assert!(extra.contains(r#"class="icon-btn muted""#), "{extra}");
    assert!(!extra.contains("click"), "{extra}");
}

// ---- 0.9.0: a button that picks files --------------------------------------------------------

#[test]
fn a_file_picker_is_a_label_button_around_a_hidden_input() {
    check("widgets/file-picker", || {
        view! { <FilePicker on_files=Callback::new(|_files: Vec<web_sys::File>| {}) /> }
    });
    check("widgets/file-picker-camera", || {
        view! {
            <FilePicker
                label="Take a photo"
                icon=Icon::Camera
                accept="image/*"
                capture=CameraSide::Environment
                multiple=true
                on_files=Callback::new(|_files: Vec<web_sys::File>| {})
            />
        }
    });
    check("widgets/file-picker-busy", || {
        view! {
            <FilePicker
                label="Choose an audio file"
                accept="audio/*"
                kind=ButtonKind::Primary
                disabled=true
                on_files=Callback::new(|_files: Vec<web_sys::File>| {})
            />
        }
    });
}

#[test]
fn a_file_picker_speaks_the_pages_language_when_it_has_no_text_of_its_own() {
    let de = render(Lang::German, || {
        view! { <FilePicker on_files=Callback::new(|_files: Vec<web_sys::File>| {}) /> }
    });
    assert!(de.contains("<span>Datei ausw"), "{de}");
    assert!(
        !de.contains("capture") && !de.contains("accept") && !de.contains("multiple"),
        "{de}"
    );
}

// ---- 0.9.0: the action menu -------------------------------------------------------------------

fn nothing() -> Callback<()> {
    Callback::new(|()| {})
}

fn tomato_soup_menu() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Edit", nothing()).icon(Icon::Edit),
        MenuItem::new("Delete", nothing())
            .icon(Icon::Trash)
            .danger(),
        MenuItem::new("Archive", nothing()).disabled(true),
    ]
}

#[test]
fn a_closed_menu_is_a_trigger_and_a_hidden_list_named_by_it() {
    check("widgets/action-menu-closed", || {
        view! { <ActionMenu trigger_label="More actions for Tomato soup" items=tomato_soup_menu() /> }
    });
}

#[test]
fn an_open_menu_shows_its_list_and_says_so_on_the_trigger() {
    check("widgets/action-menu-open", || {
        let open = RwSignal::new(true);
        let items = vec![MenuItem::new("Edit", nothing())];
        view! { <ActionMenu items open=open /> }
    });
}

#[test]
fn the_trigger_is_named_in_the_pages_language() {
    let en = render(
        Lang::English,
        || view! { <ActionMenu items=tomato_soup_menu() /> },
    );
    assert!(
        en.contains(r#"aria-label="More actions" title="More actions""#),
        "{en}"
    );
    let de = render(
        Lang::German,
        || view! { <ActionMenu items=tomato_soup_menu() /> },
    );
    assert!(
        de.contains(r#"aria-label="Weitere Aktionen" title="Weitere Aktionen""#),
        "{de}"
    );
}

#[test]
fn a_menu_with_a_trigger_of_the_apps_own_ties_the_ids_together() {
    let html = render(Lang::English, || {
        let menu = use_menu();
        view! {
            <MenuAnchor menu>
                <Button
                    label="Add"
                    icon=Icon::Plus
                    id=menu.trigger_id()
                    haspopup=Haspopup::Menu
                    expanded=menu.is_open()
                    on_click=Callback::new(move |()| menu.toggle())
                />
                <MenuList menu items=vec![MenuItem::new("New recipe", nothing())] />
            </MenuAnchor>
        }
    });
    let trigger = html
        .split(r#"id=""#)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_default()
        .to_string();
    assert!(trigger.starts_with("menu-trigger-"), "{html}");
    assert!(
        html.contains(&format!(r#"aria-labelledby="{trigger}""#)),
        "{html}"
    );
    assert!(
        html.contains(r#"aria-expanded="false""#) && html.contains("hidden"),
        "{html}"
    );
}

#[test]
fn a_menu_is_the_menu_button_pattern_and_nothing_inline() {
    let html = render(
        Lang::English,
        || view! { <ActionMenu items=tomato_soup_menu() /> },
    );
    // Every item is a menuitem button that the arrow keys, not Tab, reach.
    assert_eq!(html.matches(r#"role="menuitem""#).count(), 3, "{html}");
    assert_eq!(html.matches(r#"tabindex="-1""#).count(), 3, "{html}");
    assert!(html.contains(r#"role="menu""#), "{html}");
    // A disabled item is a disabled button (no focus, no click).
    assert_eq!(html.matches(" disabled").count(), 1, "{html}");
}

#[test]
fn a_rehearsal_in_the_largest_size() {
    check("widgets/button-practice", || {
        view! { <Button label="Practice" kind=ButtonKind::Practice size=ButtonSize::Huge /> }
    });
}

#[test]
fn a_link_button_takes_a_face_with_markup() {
    check("widgets/link-button-face", || {
        view! {
            <LinkButton
                href="/calc/3"
                label="Centre of mass l SP"
                kind=ButtonKind::Primary
                size=ButtonSize::Big
            >
                "Centre of mass l"
                <sub>"SP"</sub>
            </LinkButton>
        }
    });
}

#[test]
fn an_icon_button_carries_a_count_and_says_it() {
    check("widgets/icon-button-badge", || {
        view! { <IconButton icon=Icon::Image label="Make a picture" badge=3_u32 /> }
    });
    check("widgets/icon-button-badge-many", || {
        view! {
            <IconButton
                icon=Icon::Image
                label="Make a picture"
                badge=120_u32
                badge_label="{n} pictures to come"
                description="Hold for the settings."
            />
        }
    });
    let german = render(Lang::German, || {
        view! { <IconButton icon=Icon::Image label="Bild machen" badge=2_u32 /> }
    });
    assert!(
        german.contains(r#"aria-label="Bild machen, 2 wartend""#),
        "{german}"
    );
    let none = render(Lang::English, || {
        view! { <IconButton icon=Icon::Image label="Make a picture" badge=0_u32 /> }
    });
    assert!(!none.contains("icon-badge"), "{none}");
}

#[test]
fn an_icon_button_is_a_toggle_and_says_when_it_is_busy() {
    check("widgets/icon-button-pressed", || {
        view! { <IconButton icon=Icon::Heart label="Favourite" pressed=true /> }
    });
    check("widgets/icon-button-busy", || {
        view! { <IconButton icon=Icon::ArrowUp label="Upload" busy=true /> }
    });
    // Disabled says it natively, busy or not.
    let both = render(Lang::English, || {
        view! { <Button label="Save" busy=true disabled=true /> }
    });
    assert!(
        both.contains(" disabled") && !both.contains("aria-disabled"),
        "{both}"
    );
}

#[test]
fn a_busy_file_picker_is_not_disabled() {
    check("widgets/file-picker-waiting", || {
        view! { <FilePicker busy=true on_files=Callback::new(|_| {}) /> }
    });
}

#[test]
fn after_a_failed_load_the_end_of_the_list_offers_another_try() {
    check("widgets/scroll-more-failed", || {
        view! {
            <ScrollMore on_more=Callback::new(|()| {}) busy=false done=false failed=true />
        }
    });
}

#[test]
fn a_menu_holds_links_and_one_choice_of_several() {
    let none = Callback::new(|()| {});
    check("widgets/action-menu-choices", || {
        let open = RwSignal::new(true);
        view! {
            <ActionMenu
                open=Bind::from(open)
                items=vec![
                    MenuItem::link("All recipes", "/recipes"),
                    MenuItem::new("By name", none).checked(true),
                    MenuItem::new("By date", none).checked(false),
                    MenuItem::link("Archive", "/archive").disabled(true),
                ]
            />
        }
    });
}
