//! The markup contract of the new widgets (docs/markup-contract.md): each widget
//! rendered to HTML on the host (Leptos' `ssr`, in `aba_ui::in_lang`) and compared with its
//! fixture in tests/contract/widgets/ by `aba_contract::assert_fixture`, which the maud twin
//! matches too. Each test also checks that nothing inline is in the markup (the CSP) and that
//! every class has a rule in the theme.
//!
//! The states a widget gets in the browser (a click, a key, a failed picture) are tested by
//! crates/aba-browser-tests/tests/w2_widgets.rs, against the same fixtures.

use std::cmp::Ordering;

use aba_ui::*;
use leptos::prelude::*;

/// Renders `build` in `lang`: the HTML, which nothing inline may be in and every class of which
/// has a rule in the theme.
fn render<V: IntoView + 'static>(lang: Lang, build: impl FnOnce() -> V) -> String {
    render_with(lang, &[], build)
}

/// [`render`] for markup that carries classes of an app's own (`app_classes`), which the theme
/// has no rule for.
fn render_with<V: IntoView + 'static>(
    lang: Lang,
    app_classes: &[&str],
    build: impl FnOnce() -> V,
) -> String {
    let html = in_lang(lang, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, app_classes);
    html
}

/// `build` in English against the fixture `name`.
fn check<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) -> String {
    check_with(name, &[], build)
}

/// [`check`] for markup with classes of an app's own.
fn check_with<V: IntoView + 'static>(
    name: &str,
    app_classes: &[&str],
    build: impl FnOnce() -> V,
) -> String {
    let html = render_with(Lang::English, app_classes, build);
    aba_contract::assert_fixture(name, &html);
    html
}

fn text(s: &str) -> String {
    s.to_string()
}

// 0.7.0 and 0.9.0: the buttons with a face of their own, what opens something, the file picker
// and the action menu.
#[path = "contract_widgets/buttons.rs"]
mod buttons;
// The tests of 0.5.0 are in their own modules (tests/contract_widgets/<key>.rs), which use `check`,
// `render` and `text` above through `use super::*;` and list what they compare in their `TESTED`.
#[path = "contract_widgets/blocks.rs"]
mod blocks;
#[path = "contract_widgets/choice.rs"]
mod choice;
// 0.7.0: values that show (a signal's maximum, highlighted chips, a count's words).
#[path = "contract_widgets/shown.rs"]
mod shown;
// 0.6.0: the data widgets and the value widgets (fixtures in tests/contract/data/).
#[path = "contract_widgets/data.rs"]
mod data;
#[path = "contract_widgets/value.rs"]
mod value;
// 0.9.0: avatars, cards with a cover, the key and value list, a row's end icon.
#[path = "contract_widgets/v090_tiles.rs"]
mod v090_tiles;
// 0.9.0: the Leptos ScrollMore gets its fixtures, beside the maud twins' own.
#[path = "contract_widgets/v090_maud.rs"]
mod v090_maud;
// 0.11.0: rows, disclosures, tiles, the Stat that is a target, the colour key, two fields.
#[path = "contract_widgets/v0110_rows.rs"]
mod v0110_rows;
// 0.11.0: meters without a value text, keyed rows, a table without rows.
#[path = "contract_widgets/v0110_data.rs"]
mod v0110_data;
#[path = "contract_widgets/v0130_rows.rs"]
mod v0130_rows;
// 0.12.0: the notice over everything.
#[path = "contract_widgets/v0120_over.rs"]
mod v0120_over;
// The badge and the button that keep the room of their widest word.
#[path = "contract_widgets/v0120_words.rs"]
mod v0120_words;
// 0.13.0: the head of a screen.
#[path = "contract_widgets/v0130_head.rs"]
mod v0130_head;
// 0.13.0: a button's name for the usage log.
#[path = "contract_widgets/v0130_uilog_names.rs"]
mod v0130_uilog_names;

#[test]
fn every_data_fixture_is_compared() {
    let tested: Vec<&str> = data::TESTED
        .iter()
        .chain(value::TESTED)
        .chain(v0110_rows::DATA_TESTED)
        .copied()
        .collect();
    aba_contract::assert_every_fixture_tested("data", &tested);
}

// ---- buttons ---------------------------------------------------------------------------------

#[test]
fn a_plain_button() {
    check("widgets/button", || view! { <Button label="Cancel" /> });
}

#[test]
fn a_primary_button_with_an_icon() {
    check("widgets/button-primary-icon", || {
        view! { <Button label="Save" kind=ButtonKind::Primary icon=Icon::Check /> }
    });
}

#[test]
fn a_busy_button_is_disabled_says_so_and_shows_a_spinner_for_its_icon() {
    check("widgets/button-busy", || {
        view! { <Button label="Save" kind=ButtonKind::Primary icon=Icon::Check busy=true /> }
    });
}

#[test]
fn a_submit_button_with_the_danger_kind() {
    check("widgets/button-submit-danger", || {
        view! { <Button label="Delete" kind=ButtonKind::Danger icon=Icon::Trash submit=true /> }
    });
}

#[test]
fn a_toggle_button_says_whether_it_is_pressed() {
    check("widgets/button-pressed", || {
        view! { <Button label="Bold" pressed=true /> }
    });
    let off = render(Lang::English, || {
        view! { <Button label="Bold" pressed=false /> }
    });
    assert!(off.contains(r#"aria-pressed="false""#), "{off}");
    let plain = render(Lang::English, || view! { <Button label="Bold" /> });
    assert!(!plain.contains("aria-pressed"), "{plain}");
}

#[test]
fn a_disabled_big_button_and_the_apps_own_class_and_id() {
    let html = render(Lang::English, || {
        view! { <Button label="Go" size=ButtonSize::Big disabled=true id="go" class="muted" /> }
    });
    assert!(html.contains(r#"class="btn big muted""#), "{html}");
    assert!(
        html.contains(r#"id="go""#) && html.contains("disabled"),
        "{html}"
    );
}

#[test]
fn an_icon_button_is_named_by_its_label_and_tooltip() {
    check("widgets/icon-button", || {
        view! { <IconButton icon=Icon::Edit label="Edit" /> }
    });
}

#[test]
fn a_link_button_is_a_link_that_looks_like_a_button() {
    check("widgets/link-button", || {
        view! {
            <LinkButton
                href="/recipes"
                label="All recipes"
                kind=ButtonKind::Ghost
                icon=Icon::ChevronRight
            />
        }
    });
    let external = render(Lang::English, || {
        view! { <LinkButton href="https://example.org" label="Docs" external=true /> }
    });
    assert!(external.contains(r#"target="_blank""#), "{external}");
    assert!(external.contains("noopener noreferrer"), "{external}");
}

// ---- progress and meter ----------------------------------------------------------------------

#[test]
fn a_progress_bar_shows_its_value_as_text() {
    check("widgets/progress", || {
        view! { <ProgressBar label="Upload" value=30.0 /> }
    });
}

#[test]
fn a_progress_bar_without_a_value_is_indeterminate() {
    check("widgets/progress-indeterminate", || {
        view! { <ProgressBar label="Upload" /> }
    });
}

#[test]
fn a_progress_bar_says_its_value_in_german_and_in_the_apps_words() {
    let de = render(Lang::German, || {
        view! { <ProgressBar label="Upload" value=3.0 max=8.0 /> }
    });
    assert!(de.contains("38\u{a0}%"), "{de}");
    let own = render(Lang::English, || {
        view! { <ProgressBar label="Words" value=120.0 max=500.0 value_text="120 of 500" /> }
    });
    assert!(
        own.contains("120 of 500") && own.contains(r#"max="500""#),
        "{own}"
    );
    let bare = render(Lang::English, || {
        view! { <ProgressBar label="Words" value=1.0 hide_value=true /> }
    });
    assert!(!bare.contains("progress-value"), "{bare}");
}

#[test]
fn a_meter_has_its_range_and_its_value_text() {
    check("widgets/meter", || {
        view! {
            <Meter
                label="Protein"
                value=62.0
                max=120.0
                low=40.0
                high=100.0
                optimum=80.0
                value_text="62 g"
            />
        }
    });
}

// ---- chips -----------------------------------------------------------------------------------

fn diets() -> Vec<(String, String)> {
    vec![
        (text("veg"), text("Vegetarian")),
        (text("quick"), text("Quick")),
    ]
}

#[test]
fn check_chips_are_checkboxes_in_a_fieldset() {
    check("widgets/chips-check", || {
        let chosen = RwSignal::new(vec![text("veg")]);
        view! { <CheckChips label="Diet" name="diet" options=diets() bind=chosen /> }
    });
}

#[test]
fn radio_chips_are_radio_buttons_in_a_fieldset() {
    check("widgets/chips-radio", || {
        let sort = RwSignal::new(text("new"));
        view! {
            <RadioChips
                label="Sort"
                name="sort"
                options=vec![(text("new"), text("Newest")), (text("az"), text("A to Z"))]
                bind=sort
            />
        }
    });
}

#[test]
fn radio_chips_without_a_name_get_one_so_the_arrow_keys_move_them() {
    let html = render(Lang::English, || {
        let sort = RwSignal::new(text("new"));
        view! { <RadioChips label="Sort" options=diets() bind=sort /> }
    });
    assert_eq!(html.matches(r#"name="chips-"#).count(), 2, "{html}");
}

#[test]
fn link_chips_mark_the_current_page() {
    check("widgets/chips-link", || {
        view! {
            <LinkChips
                label="Categories"
                current="/c/soup"
                items=vec![
                    (text("/c/soup"), text("Soup")),
                    (text("/c/bread"), text("Bread")),
                ]
            />
        }
    });
}

#[test]
fn removable_chips_name_their_x_after_the_chip() {
    check("widgets/chips-removable", || {
        view! {
            <RemovableChips
                items=vec![(1, text("Basil")), (2, text("Thyme"))]
                on_remove=Callback::new(|_: i32| {})
            />
        }
    });
}

#[test]
fn removable_chips_speak_german_and_the_app_may_say_it_otherwise() {
    let de = render(Lang::German, || {
        view! { <RemovableChips items=vec![(1, text("Basilikum"))] on_remove=Callback::new(|_: i32| {}) /> }
    });
    assert!(de.contains(r#"aria-label="Basilikum entfernen""#), "{de}");
    let own = render(Lang::English, || {
        view! {
            <RemovableChips
                items=vec![(1, text("Basil"))]
                remove_label="Drop {item}"
                on_remove=Callback::new(|_: i32| {})
            />
        }
    });
    assert!(own.contains(r#"aria-label="Drop Basil""#), "{own}");
}

#[test]
fn static_chips_only_show() {
    check("widgets/chips-static", || {
        view! { <Chips items=vec![text("Basil"), text("Thyme")] /> }
    });
}

// ---- disclosure, empty state, notice ---------------------------------------------------------

#[test]
fn a_disclosure_is_a_native_details_closed() {
    check("widgets/disclosure", || {
        view! {
            <Disclosure title="Nutrition">
                <p>"Per serving."</p>
            </Disclosure>
        }
    });
}

#[test]
fn a_disclosure_can_start_open_and_show_a_count() {
    check("widgets/disclosure-open", || {
        view! {
            <Disclosure title="Nutrition" open=true>
                <p>"Per serving."</p>
            </Disclosure>
        }
    });
    let counted = render(Lang::English, || {
        view! {
            <Disclosure title="Sets" count=3_u32>
                <p>"x"</p>
            </Disclosure>
        }
    });
    assert!(
        counted.contains(r#"<span class="badge">3</span>"#),
        "{counted}"
    );
}

#[test]
fn an_empty_state_has_an_icon_a_title_a_line_and_an_action() {
    check("widgets/empty-state", || {
        view! {
            <EmptyState
                icon=Icon::Book
                title="No recipes yet"
                text="Add the first one with the plus."
            >
                <LinkButton
                    href="/new"
                    label="Add a recipe"
                    kind=ButtonKind::Primary
                    icon=Icon::Plus
                />
            </EmptyState>
        }
    });
}

#[test]
fn an_empty_state_may_be_only_a_title() {
    let html = render(
        Lang::English,
        || view! { <EmptyState title="Nothing here" /> },
    );
    assert!(
        !html.contains("empty-text") && !html.contains("<svg"),
        "{html}"
    );
}

#[test]
fn a_notice_is_static_by_default_with_a_title_and_an_action() {
    check("widgets/notice-warn", || {
        view! {
            <Notice
                kind=NoticeKind::Warn
                title="Offline copy"
                text="Changes are kept on this device."
                actions=|| view! { <Button label="Reload" /> }
            />
        }
    });
}

#[test]
fn an_announced_error_notice_is_an_alert() {
    check("widgets/notice-error-announced", || {
        view! { <Notice kind=NoticeKind::Error text="Not saved." announce=true /> }
    });
    let status = render(Lang::English, || {
        view! { <Notice kind=NoticeKind::Ok text="Saved." announce=true /> }
    });
    assert!(status.contains(r#"role="status""#), "{status}");
}

#[test]
fn a_big_notice_has_its_class_and_keeps_its_role() {
    check("widgets/notice-big", || {
        view! {
            <Notice
                kind=NoticeKind::Warn
                size=NoticeSize::Big
                title="Close the window"
                text="The room is getting cold."
                announce=true
            />
        }
    });
    let error = render(Lang::English, || {
        view! { <Notice kind=NoticeKind::Error size=NoticeSize::Big text="Stop." announce=true /> }
    });
    assert!(
        error.contains(r#"class="notice error big""#) && error.contains(r#"role="alert""#),
        "{error}"
    );
}

// ---- card head, rows, tiles ------------------------------------------------------------------

#[test]
fn a_card_head_has_a_heading_and_an_aside() {
    check("widgets/card-head", || {
        view! {
            <CardHead title="Today">
                <a href="/tasks">"All"</a>
            </CardHead>
        }
    });
    let third = render(
        Lang::English,
        || view! { <CardHead title="Sets" level=3 /> },
    );
    assert!(third.contains("<h3") && !third.contains("<h2"), "{third}");
}

#[test]
fn a_row_list_puts_the_name_left_and_the_number_right() {
    check("widgets/row-list", || {
        view! {
            <RowList>
                <Row title="Push-ups" meta="3 sets" value="45" />
                <Row title="Plank" value="2:00" />
            </RowList>
        }
    });
    let linked = render(Lang::English, || {
        view! { <Row title="Plank" href="/plank" /> }
    });
    assert!(linked.contains(r#"<a href="/plank">Plank</a>"#), "{linked}");
}

#[test]
fn tiles_are_links_and_a_planned_tile_is_not() {
    check("widgets/tiles", || {
        view! {
            <Tiles>
                <Tile name="Day" about="Tasks and goals" href="/day" />
                <Tile name="Books" about="Planned" planned=true />
            </Tiles>
        }
    });
}

// ---- avatar and image ------------------------------------------------------------------------

#[test]
fn an_avatar_with_initials_is_an_image_named_for_a_screen_reader() {
    check("widgets/avatar-initials", || {
        view! { <Avatar name="Kai Muster" /> }
    });
}

#[test]
fn an_avatar_with_a_picture_has_its_size_and_alt() {
    check("widgets/avatar-image", || {
        view! { <Avatar name="Kai Muster" src="/img/kai.png" /> }
    });
}

#[test]
fn a_decorative_avatar_is_hidden_and_a_large_one_has_its_class() {
    let html = render(Lang::English, || {
        view! { <Avatar name="Kai Muster" decorative=true size=AvatarSize::Large /> }
    });
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(
        !html.contains("role=") && !html.contains("aria-label"),
        "{html}"
    );
    assert!(html.contains(r#"class="avatar large""#), "{html}");
}

#[test]
fn an_image_loads_lazily_with_its_alt() {
    check("widgets/image", || {
        view! { <ImageWithFallback src="/img/soup.jpg" alt="Tomato soup" /> }
    });
}

#[test]
fn a_failed_image_shows_a_frame_named_like_the_picture() {
    check("widgets/image-fallback", || {
        let failed = RwSignal::new(true);
        view! { <ImageWithFallback src="/img/soup.jpg" alt="Tomato soup" failed=failed /> }
    });
}

#[test]
fn a_failed_decorative_image_leaves_a_hidden_frame() {
    check("widgets/image-fallback-decorative", || {
        let failed = RwSignal::new(true);
        view! { <ImageWithFallback src="/img/soup.jpg" alt="" failed=failed /> }
    });
}

#[test]
fn an_image_may_have_a_size_a_srcset_and_load_at_once() {
    let html = render(Lang::English, || {
        view! {
            <ImageWithFallback
                src="/img/soup.jpg"
                alt="Tomato soup"
                srcset="/img/soup-2x.jpg 2x"
                width=320_u32
                height=240_u32
                eager=true
            />
        }
    });
    for part in [
        r#"width="320""#,
        r#"height="240""#,
        r#"loading="eager""#,
        r#"srcset="/img/soup-2x.jpg 2x""#,
    ] {
        assert!(html.contains(part), "{part} in {html}");
    }
}

// ---- slider and radio group ------------------------------------------------------------------

#[test]
fn a_slider_shows_its_value_and_unit_and_tells_them_as_aria_valuetext() {
    check("widgets/slider", || {
        let weight = RwSignal::new(40.0);
        view! { <Slider label="Weight" name="weight" bind=weight step=2.5 unit="kg" /> }
    });
}

#[test]
fn a_slider_names_its_help_line() {
    let html = render(Lang::English, || {
        let weight = RwSignal::new(40.0);
        view! { <Slider label="Weight" bind=weight help="Without the bar." /> }
    });
    assert!(
        html.contains("aria-describedby") && html.contains("Without the bar."),
        "{html}"
    );
}

#[test]
fn a_radio_group_has_cards_with_a_title_and_a_hint() {
    check("widgets/radio-group", || {
        let plan = RwSignal::new(text("light"));
        view! {
            <RadioGroup
                label="Plan"
                name="plan"
                bind=plan
                options=vec![
                    RadioOption::new(text("light"), "Light").hint("Three days a week"),
                    RadioOption::new(text("full"), "Full"),
                ]
            />
        }
    });
}

// ---- rating, heart, badge --------------------------------------------------------------------

#[test]
fn an_editable_star_rating_fills_the_stars_up_to_its_value() {
    check("widgets/star-rating", || {
        let rating = RwSignal::new(3_u8);
        view! { <StarRating bind=rating name="rating" /> }
    });
}

#[test]
fn star_rating_texts_are_german_in_german() {
    let de = render(Lang::German, || {
        let rating = RwSignal::new(0_u8);
        view! { <StarRating bind=rating /> }
    });
    for part in ["Bewertung", "1 Stern<", "2 Sterne<", "5 Sterne<"] {
        assert!(de.contains(part), "{part} in {de}");
    }
    assert!(!de.contains("checked"), "no star is checked at 0: {de}");
}

#[test]
fn a_shown_rating_is_one_image_named_with_its_value() {
    check(
        "widgets/star-rating-readonly",
        || view! { <Stars value=4_u8 /> },
    );
    let de = render(Lang::German, || view! { <Stars value=2_u8 max=3_u8 /> });
    assert!(de.contains(r#"aria-label="2 von 3 Sternen""#), "{de}");
}

#[test]
fn a_heart_is_a_favourite_toggle() {
    check("widgets/heart", || {
        let favourite = RwSignal::new(true);
        view! { <Heart bind=favourite /> }
    });
    let off = render(Lang::German, || {
        let favourite = RwSignal::new(false);
        view! { <Heart bind=favourite /> }
    });
    assert!(
        off.contains(r#"aria-pressed="false""#) && off.contains("Favorit"),
        "{off}"
    );
}

#[test]
fn a_badge_is_a_short_word() {
    check("widgets/badge", || view! { <Badge>"New"</Badge> });
}

#[test]
fn a_badge_has_a_kind_and_an_icon() {
    check("widgets/badge-ok-icon", || {
        view! { <Badge kind=BadgeKind::Ok icon=Icon::Check>"Done"</Badge> }
    });
    let many = render(Lang::English, || {
        view! {
            <Badges>
                <Badge kind=BadgeKind::Warn>"Late"</Badge>
                <Badge kind=BadgeKind::Danger>"Over"</Badge>
                <Badge kind=BadgeKind::Info>"Note"</Badge>
            </Badges>
        }
    });
    for part in ["badges", "badge warn", "badge danger", "badge info"] {
        assert!(many.contains(part), "{part} in {many}");
    }
}

// ---- table -----------------------------------------------------------------------------------

#[derive(Clone)]
struct Nutrient {
    name: &'static str,
    grams: f64,
}

fn nutrients() -> Vec<Nutrient> {
    vec![
        Nutrient {
            name: "Protein",
            grams: 12.0,
        },
        Nutrient {
            name: "Fat",
            grams: 8.0,
        },
    ]
}

fn no_rows() -> Vec<Nutrient> {
    Vec::new()
}

fn plain_columns() -> Vec<Column<Nutrient>> {
    vec![
        Column::text("Name", |n: &Nutrient| n.name.to_string()),
        Column::text("Per serving", |n: &Nutrient| format!("{} g", n.grams)).numeric(),
    ]
}

fn sortable_columns() -> Vec<Column<Nutrient>> {
    vec![
        Column::text("Name", |n: &Nutrient| n.name.to_string()).sortable_by(|n| n.name),
        Column::text("Per serving", |n: &Nutrient| format!("{} g", n.grams))
            .numeric()
            .sortable(|a, b| a.grams.partial_cmp(&b.grams).unwrap_or(Ordering::Equal)),
    ]
}

#[test]
fn a_table_is_a_focusable_frame_named_by_its_caption() {
    check("widgets/table", || {
        view! { <DataTable caption="Nutrition" columns=plain_columns() rows=nutrients() /> }
    });
}

#[test]
fn a_sorted_table_says_which_column_and_which_way() {
    check("widgets/table-sorted", || {
        view! {
            <DataTable
                caption="Nutrition"
                columns=sortable_columns()
                rows=nutrients()
                sort=(0, SortDir::Ascending)
            />
        }
    });
    let by_amount = render(Lang::English, || {
        view! {
            <DataTable
                caption="Nutrition"
                columns=sortable_columns()
                rows=nutrients()
                sort=(1, SortDir::Descending)
            />
        }
    });
    assert!(
        by_amount.contains(r#"aria-sort="descending""#),
        "{by_amount}"
    );
    let rows = by_amount
        .find("Protein")
        .zip(by_amount.find("Fat"))
        .expect("both rows");
    assert!(
        rows.0 < rows.1,
        "12 g before 8 g, largest first: {by_amount}"
    );
}

#[test]
fn a_table_without_rows_says_so_in_its_language_and_spans_every_column() {
    let de = render(Lang::German, || {
        view! { <DataTable caption="Werte" columns=plain_columns() rows=no_rows() /> }
    });
    assert!(
        de.contains("Nichts zu zeigen") && de.contains(r#"colspan="2""#),
        "{de}"
    );
    let own = render(Lang::English, || {
        view! {
            <DataTable
                caption="Values"
                columns=plain_columns()
                rows=no_rows()
                empty="No values yet."
                hide_caption=true
            />
        }
    });
    assert!(
        own.contains("No values yet.") && own.contains("sr-only"),
        "{own}"
    );
}

// ---- the stylesheet --------------------------------------------------------------------------

/// `css` without its comments.
fn without_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start..].find("*/") {
            Some(end) => rest = &rest[start + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// `css` with the `@media (forced-colors: active) { ... }` blocks cut out, and those blocks.
fn split_forced_colors(css: &str) -> (String, String) {
    let (mut outside, mut inside) = (String::new(), String::new());
    let mut rest = css;
    while let Some(start) = rest.find("@media (forced-colors: active)") {
        outside.push_str(&rest[..start]);
        let block = &rest[start..];
        let open = block.find('{').expect("a block opens");
        let mut depth = 0;
        let mut end = block.len();
        for (at, c) in block.char_indices().skip(open) {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = at + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        inside.push_str(&block[..end]);
        rest = &block[end..];
    }
    outside.push_str(rest);
    (outside, inside)
}

/// A hex colour (`#fff`, `#1a5fb4`, with or without alpha) anywhere in `css`.
fn hex_colour(css: &str) -> Option<String> {
    css.match_indices('#').find_map(|(at, _)| {
        let word: String = css[at + 1..]
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        (matches!(word.len(), 3 | 4 | 6 | 8) && word.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| format!("#{word}"))
    })
}

#[test]
fn the_partials_of_the_widgets_use_tokens_only() {
    let dir = aba_contract::repo_root().join("assets").join("theme");
    for name in [
        "30-blocks.css",
        "50-widgets.css",
        "55-blocks.css",
        "57-data.css",
        "58-charts.css",
    ] {
        let text = std::fs::read_to_string(dir.join(name)).expect("a partial");
        assert!(text.starts_with("/* Owner: "), "{name} says whose it is");
        let css = without_comments(&text);
        let (outside, inside) = split_forced_colors(&css);
        // No literal colour, no resource from another place, no !important; a colour is a token.
        for banned in [
            "rgb(",
            "rgba(",
            "hsl(",
            "hsla(",
            "hwb(",
            "lab(",
            "lch(",
            "oklab(",
            "oklch(",
            "color(",
            "!important",
            "url(",
            "@import",
            "@font-face",
            "//",
        ] {
            assert!(!css.contains(banned), "{name} holds {banned}");
        }
        assert_eq!(hex_colour(&css), None, "{name} holds a literal colour");
        // (`white-space` is a property, not a colour.)
        for word in css
            .replace("white-space", "")
            .split(|c: char| !c.is_ascii_alphanumeric())
        {
            assert!(
                !matches!(
                    word.to_ascii_lowercase().as_str(),
                    "white"
                        | "black"
                        | "red"
                        | "green"
                        | "blue"
                        | "gray"
                        | "grey"
                        | "orange"
                        | "yellow"
                        | "purple"
                        | "pink"
                        | "brown"
                ),
                "{name} holds the colour name {word}"
            );
        }
        // The system colours are for forced colours alone.
        for system in [
            "Highlight",
            "HighlightText",
            "CanvasText",
            "Canvas",
            "ButtonText",
            "ButtonFace",
            "GrayText",
            "LinkText",
        ] {
            assert!(
                !outside
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|w| w == system),
                "{name} uses the system colour {system} outside @media (forced-colors: active)"
            );
        }
        assert!(
            name != "50-widgets.css" || inside.contains("Highlight"),
            "{name} has its forced-colors rules"
        );
    }
}

#[test]
fn the_helpers_that_read_the_stylesheet_work() {
    assert_eq!(without_comments("a /* x */ b /* y */ c"), "a  b  c");
    assert_eq!(
        hex_colour("a { color: #1a5fb4; }").as_deref(),
        Some("#1a5fb4")
    );
    assert_eq!(hex_colour("a { color: #fff; }").as_deref(), Some("#fff"));
    assert_eq!(hex_colour("#main { x: y }"), None);
    let (outside, inside) = split_forced_colors(
        "a { b: c }\n@media (forced-colors: active) { x { y: Highlight } }\nd { e: f }",
    );
    assert!(outside.contains("a { b: c }") && outside.contains("d { e: f }"));
    assert!(!outside.contains("Highlight") && inside.contains("Highlight"));
}

// ---- files and day groups (0.6.0) ---------------------------------------------------------

/// The fixtures of the file widgets (and, in other folders, the day groups) compared below.
const TESTED_FILES: &[&str] = &[
    "widgets/file-button",
    "widgets/file-button-icon",
    "widgets/file-drop",
    "widgets/file-drop-busy",
    "widgets/file-drop-multiple",
];

#[test]
fn a_file_drop_is_a_label_around_a_hidden_file_input() {
    let html = check("widgets/file-drop", || {
        view! { <FileDrop on_files=Callback::new(|_files: Vec<PickedFile>| ()) /> }
    });
    assert!(html.contains("type=\"file\""), "{html}");
    check("widgets/file-drop-multiple", || {
        view! {
            <FileDrop
                accept=".csv,text/csv"
                multiple=true
                max_bytes=5 * 1024 * 1024
                on_files=Callback::new(|_files: Vec<PickedFile>| ())
            />
        }
    });
}

#[test]
fn a_busy_file_drop_is_disabled_and_says_so() {
    check("widgets/file-drop-busy", || {
        view! { <FileDrop busy=true on_files=Callback::new(|_files: Vec<PickedFile>| ()) /> }
    });
}

#[test]
fn a_file_drop_speaks_german_and_takes_the_apps_text() {
    let html = render(Lang::German, || {
        view! { <FileDrop on_files=Callback::new(|_files: Vec<PickedFile>| ()) /> }
    });
    assert!(
        html.contains("Datei hierher ziehen oder auswählen"),
        "{html}"
    );
    let html = render(Lang::English, || {
        view! {
            <FileDrop
                label="Drop the bank file"
                max_bytes=2048
                on_files=Callback::new(|_files: Vec<PickedFile>| ())
            />
        }
    });
    assert!(html.contains(">Drop the bank file<"), "{html}");
    assert!(html.contains(">Up to 2 KB<"), "{html}");
}

#[test]
fn a_file_button_is_a_labelled_file_input() {
    check("widgets/file-button", || {
        view! { <FileButton on_file=Callback::new(|_file: ImportedFile| ()) /> }
    });
    check("widgets/file-button-icon", || {
        view! {
            <FileButton
                label="Import pack"
                accept=".json,application/json"
                icon=Icon::ArrowUp
                on_file=Callback::new(|_file: ImportedFile| ())
            />
        }
    });
}

#[test]
fn day_groups_match_the_twins_fixture_and_leave_empty_days_out() {
    let day = |d| aba_core::chart::Day::from_ymd(2026, 12, d).expect("a day");
    let groups = vec![
        (day(16), vec!["Rent", "Coffee"]),
        (day(15), vec!["Train ticket"]),
        (day(14), vec![]),
    ];
    check("maud/day-groups", || {
        view! {
            <DayGroupList
                groups=Signal::stored(groups.clone())
                row=Callback::new(|row: &'static str| row.into_any())
                sticky_headings=true
            />
        }
    });
    let html = render(Lang::German, || {
        view! {
            <DayGroupList
                groups=Signal::stored(groups.clone())
                row=Callback::new(|row: &'static str| row.into_any())
            />
        }
    });
    assert!(html.starts_with("<div class=\"day-groups\">"), "{html}");
    assert!(html.contains(">16. Dez. 2026</time>"), "{html}");
    assert!(
        !html.contains("2026-12-14"),
        "an empty day has no group: {html}"
    );
}

// ---- every fixture ---------------------------------------------------------------------------

#[test]
fn every_fixture_is_compared() {
    let tested: Vec<&str> = TESTED_0_4
        .iter()
        .chain(choice::TESTED)
        .chain(blocks::TESTED)
        .chain(shown::TESTED)
        .chain(v090_tiles::TESTED)
        .chain(v090_maud::TESTED)
        .chain(v0110_rows::TESTED)
        .chain(v0110_data::TESTED)
        .chain(v0120_over::TESTED)
        .chain(TESTED_FILES)
        .chain(buttons::TESTED)
        .chain(v0120_words::TESTED)
        .chain(v0130_head::TESTED)
        .chain(v0130_rows::TESTED)
        .chain(v0130_uilog_names::TESTED)
        .copied()
        .collect();
    aba_contract::assert_every_fixture_tested("widgets", &tested);
}

/// The fixtures the tests of 0.4 above compare; the 0.5.0 modules list theirs.
const TESTED_0_4: &[&str] = &[
    "widgets/avatar-image",
    "widgets/avatar-initials",
    "widgets/badge",
    "widgets/badge-ok-icon",
    "widgets/button",
    "widgets/button-busy",
    "widgets/button-pressed",
    "widgets/button-primary-icon",
    "widgets/button-submit-danger",
    "widgets/card-head",
    "widgets/chips-check",
    "widgets/chips-link",
    "widgets/chips-radio",
    "widgets/chips-removable",
    "widgets/chips-static",
    "widgets/disclosure",
    "widgets/disclosure-open",
    "widgets/empty-state",
    "widgets/heart",
    "widgets/icon-button",
    "widgets/image",
    "widgets/image-fallback",
    "widgets/image-fallback-decorative",
    "widgets/link-button",
    "widgets/meter",
    "widgets/notice-error-announced",
    "widgets/notice-warn",
    "widgets/notice-big",
    "widgets/progress",
    "widgets/progress-indeterminate",
    "widgets/radio-group",
    "widgets/row-list",
    "widgets/slider",
    "widgets/star-rating",
    "widgets/star-rating-readonly",
    "widgets/table",
    "widgets/table-sorted",
    "widgets/tiles",
];
