//! Owner: choice (the 0.5.0 wave; docs/conventions.md, sections 10 and 13). The browser tests of
//! this worker's 0.5.0 additions (buttons, chips, badge, star rating, radio group, progress and meter, the new icons): the gallery pages and the maud pages
//! in headless Chrome under the production CSP, with `Session::new()` and `check_page` (320, 390
//! and 1280 px, light and dark), then the behaviour (keyboard, focus, names in the accessibility
//! tree), as tests/w2_widgets.rs does. Each test fails without the change it covers.

use aba_browser_tests::{Session, View, js_string};

/// A phone in English: the texts of the fixtures.
const EN: View = View::phone().lang("en");

/// What the browser holds at `selector`, against the contract's fixture `name`.
fn same_as_fixture(s: &Session, selector: &str, name: &str) {
    aba_contract::assert_fixture(name, &s.outer_html(selector));
}

/// The state `name` of the page and `rest` inside it: `[data-state='name'] rest`.
fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// A computed style property of the first element at `selector`.
fn style(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property),
    ))
}

/// The box of every element at `selector`: [x, y, width, height] each.
fn boxes(s: &Session, selector: &str) -> Vec<Vec<f64>> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); \
         return [r.x, r.y, r.width, r.height]; }})",
        js_string(selector)
    ))
}

/// Scrolls the first element at `selector` to the middle of the window and clicks it (on a phone
/// the tab bar is fixed over the bottom of a maud page).
fn click_centered(s: &Session, selector: &str) {
    let _: bool = s.eval(&format!(
        "(document.querySelector({}).scrollIntoView({{ block: 'center' }}), true)",
        js_string(selector)
    ));
    s.click(selector);
}

/// The `name=value` rows of the "posted" state a maud page answers a form with, once it shows
/// exactly `rows`.
fn wait_posted(s: &Session, rows: &[&str]) {
    let want = serde_json::to_string(rows).expect("rows as JSON");
    s.wait_until(
        &format!(
            "document.querySelector(\"[data-state='posted']\") !== null && JSON.stringify(\
             [...document.querySelectorAll(\"[data-state='posted'] .row\")].map(r => \
             r.querySelector('.row-title').textContent + '=' + r.querySelector('.row-value').textContent)) === {want:?}"
        ),
        5_000,
    );
}

/// A maud page in the six views of `View::all` and in English on a phone: clean, no overflow,
/// a screenshot each.
fn check_maud_page(s: &mut Session, slug: &str) {
    let path = format!("/maud/{slug}");
    let mut views = View::all();
    views.push(EN);
    for view in views {
        s.open_page(&path, view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "{path} has no h1");
        s.screenshot(&format!("maud-{slug}-{}", view.slug()));
    }
}

/// Every element at `selector` sits on one line, as wide and as high as the others, at least
/// 44 px high: the row form of a radio group.
fn assert_one_even_row(s: &Session, selector: &str, count: usize) {
    let cards = boxes(s, selector);
    assert_eq!(cards.len(), count, "{selector}");
    let first = &cards[0];
    for card in &cards {
        assert!(
            (card[1] - first[1]).abs() < 0.5,
            "{selector}: not one row: {cards:?}"
        );
        assert!(
            (card[2] - first[2]).abs() < 1.0,
            "{selector}: uneven widths: {cards:?}"
        );
        assert!(card[3] >= 43.5, "{selector}: lower than 44 px: {cards:?}");
    }
}

/// The words of 16 characters or less inside the radio rows that are broken across two lines:
/// the probe of scripts/measure-layout.ps1, over every `.radio-group.inline` on the page.
fn broken_words_in_rows(s: &Session) -> Vec<String> {
    s.eval(
        "(() => { const found = []; \
         document.querySelectorAll('.radio-group.inline').forEach(scope => { \
           const walker = document.createTreeWalker(scope, NodeFilter.SHOW_TEXT); \
           for (let node; (node = walker.nextNode());) { \
             const re = /\\S+/g; let m; \
             while ((m = re.exec(node.nodeValue))) { \
               if (m[0].length > 16) continue; \
               const range = document.createRange(); \
               range.setStart(node, m.index); range.setEnd(node, m.index + m[0].length); \
               const tops = new Set([...range.getClientRects()].map(q => Math.round(q.top))); \
               if (tops.size > 1) found.push(m[0]); \
             } \
           } \
         }); \
         return found; })()",
    )
}

/// No word inside a radio row is broken across two lines.
fn assert_words_whole(s: &Session, at: &str) {
    let broken = broken_words_in_rows(s);
    assert!(
        broken.is_empty(),
        "words broken in a radio row at {at}: {broken:?}"
    );
}

// ---- buttons (T46) ---------------------------------------------------------------------------

#[test]
fn buttons_with_names_tooltips_and_a_link_that_acts_first() {
    let mut s = Session::new();
    s.check_page("/widgets/choice-buttons");
    s.open("/widgets/choice-buttons", EN);

    same_as_fixture(&s, &at("button-named", "> button"), "widgets/button-named");
    same_as_fixture(
        &s,
        &at("link-button-named", "> a"),
        "widgets/link-button-named",
    );

    // The longer name is what a screen reader says; the text is still the visible label.
    let named = s.ax_of(&at("button-named", "> button"));
    assert_eq!(
        (named.role.as_str(), named.name.as_str()),
        ("button", "Replace Tomato soup")
    );
    assert_eq!(s.text(&at("button-named", "> button")), "Replace");
    assert_eq!(
        s.attr(&at("button-named", "> button"), "title").as_deref(),
        Some("Put another dish here")
    );
    s.assert_ax("link", "Open Run a 10k");
    // The same name as the text is not written twice.
    assert_eq!(
        s.attr(&at("button-named-same", "> button"), "aria-label"),
        None
    );

    // The link's on_click runs, and the link still goes where it points.
    let link = "#to-plan";
    assert_eq!(s.text("#sheet-state"), "sheet open");
    s.click(link);
    s.wait_until("location.hash === '#link-target'", 10_000);
    assert_eq!(s.text("#link-clicks"), "1");
    assert_eq!(s.text("#sheet-state"), "sheet closed");
    // Enter on the focused link: the same, once (on the page opened anew, so the router sees a
    // new place to go).
    s.open("/widgets/choice-buttons", EN);
    assert_eq!(s.text("#link-clicks"), "0");
    s.focus(link);
    s.press("Enter");
    s.wait_until("location.hash === '#link-target'", 10_000);
    assert_eq!(s.text("#link-clicks"), "1");
    assert_eq!(s.text("#sheet-state"), "sheet closed");
    s.assert_clean();
}

#[test]
fn maud_buttons_with_names_and_a_one_button_form_with_an_icon_button() {
    let mut s = Session::new();
    check_maud_page(&mut s, "choice-buttons");
    s.open_page("/maud/choice-buttons", EN);

    same_as_fixture(&s, &at("button-named", "> button"), "widgets/button-named");
    same_as_fixture(
        &s,
        &at("link-button-named", "> a"),
        "widgets/link-button-named",
    );
    s.assert_ax("button", "Replace Tomato soup");
    s.assert_ax("link", "Open Run a 10k");

    // The icon button is the form's submit button: named, with its tooltip, 44 px.
    let up = at("button-form-icon", "form:nth-child(1) button.icon-btn");
    assert_eq!(s.attr(&up, "type").as_deref(), Some("submit"));
    let node = s.ax_of(&up);
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("button", "Move Mood up")
    );
    let size = &boxes(&s, &up)[0];
    assert!(size[2] >= 43.5 && size[3] >= 43.5, "{size:?}");
    s.assert_ax("button", "Later: move this question to the end of the list");

    // A click posts it, and so does the keyboard.
    click_centered(&s, &up);
    wait_posted(&s, &["to=up"]);
    let down = at("button-form-icon", "form:nth-child(2) button.icon-btn");
    s.focus(&down);
    s.press("Enter");
    wait_posted(&s, &["to=down"]);
    s.assert_clean();
}

// ---- chips and badge (T48) -------------------------------------------------------------------

#[test]
fn chips_with_a_shown_legend_and_disabled_marked_described_options() {
    let mut s = Session::new();
    s.check_page("/widgets/choice-chips");
    s.open("/widgets/choice-chips", EN);

    same_as_fixture(
        &s,
        &at("chips-check-options", "> fieldset"),
        "widgets/chips-check-options",
    );
    same_as_fixture(
        &s,
        &at("chips-radio-options", "> fieldset"),
        "widgets/chips-radio-options",
    );
    same_as_fixture(&s, &at("badge-title", "> .badge"), "widgets/badge-title");

    // The legend shows (not the 1 px of .sr-only) and names the group.
    let legend = &boxes(&s, &at("chips-check-options", "legend"))[0];
    assert!(legend[2] > 20.0 && legend[3] > 10.0, "{legend:?}");
    s.assert_ax("group", "Powders");
    s.assert_ax("group", "Kind");

    // A title is the chip's description.
    let whey = s.ax_of(&at("chips-check-options", "input[value='whey']"));
    assert_eq!(
        (whey.name.as_str(), whey.description.as_str()),
        ("Whey", "Milk protein")
    );
    // The app's class is on the chip.
    assert!(s.exists(&at(
        "chips-check-options",
        "label.chip.struck input[value='oat']"
    )));

    // A disabled chip cannot be switched; the others can.
    let pea = at("chips-check-options", "input[value='pea']");
    assert_eq!(s.ax_of(&pea).prop("disabled"), "true");
    assert_eq!(s.text("#powders-chosen"), "whey,pea");
    s.click(&at("chips-check-options", "label.chip:nth-of-type(2)"));
    assert_eq!(s.text("#powders-chosen"), "whey,pea");
    s.click(&at("chips-check-options", "label.chip:nth-of-type(3)"));
    s.wait_until(
        "document.querySelector('#powders-chosen').textContent === 'whey,pea,oat'",
        10_000,
    );

    // The arrow keys pass a disabled radio chip.
    s.focus(&at("chips-radio-options", "input[value='note']"));
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('#kind-chosen').textContent === 'photo'",
        10_000,
    );
    assert_eq!(s.focused().tag, "input");
    assert!(s.exists(&at("chips-radio-options", "input[value='photo']:focus")));

    // The badge's tooltip.
    assert_eq!(
        s.attr(&at("badge-title", "> .badge"), "title").as_deref(),
        Some("Score from 0 to 100")
    );
    s.assert_clean();
}

#[test]
fn maud_chips_with_a_shown_legend_and_option_states_post_without_the_disabled_one() {
    let mut s = Session::new();
    check_maud_page(&mut s, "choice-chips");
    s.open_page("/maud/choice-chips", EN);

    same_as_fixture(
        &s,
        &at("chips-options-form", "fieldset:nth-of-type(1)"),
        "widgets/chips-check-options",
    );
    same_as_fixture(
        &s,
        &at("chips-options-form", "fieldset:nth-of-type(2)"),
        "widgets/chips-radio-options",
    );
    same_as_fixture(&s, &at("badge-title", "> .badge"), "widgets/badge-title");
    s.assert_ax("group", "Powders");
    let tip = s.ax_of(&at("chips-options-form", "input[value='tip']"));
    assert_eq!(tip.description, "Only for your own recipes");
    assert_eq!(tip.prop("disabled"), "true");

    // Oat on, then send: the locked chip is not sent, the chosen ones are.
    click_centered(&s, &at("chips-options-form", "label.chip.struck"));
    click_centered(&s, &at("chips-options-form", "button[type='submit']"));
    wait_posted(&s, &["powder=whey", "powder=oat", "kind=note"]);
    s.assert_clean();
}

// ---- star rating (T48) -----------------------------------------------------------------------

#[test]
fn a_clearable_rating_goes_back_to_none_from_the_chosen_star() {
    let mut s = Session::new();
    s.check_page("/widgets/choice-rating-radio");
    s.open("/widgets/choice-rating-radio", EN);

    same_as_fixture(
        &s,
        &at("star-rating-clearable", "> fieldset"),
        "widgets/star-rating-clearable",
    );
    let chosen = |s: &Session| s.text("#dish-chosen");
    let star = |n: usize| at("star-rating-clearable", &format!(".star:nth-of-type({n})"));

    // Every star says how the rating goes back.
    let second = s.ax_of(&at("star-rating-clearable", "input[value='2']"));
    assert_eq!(second.name, "2 stars");
    assert_eq!(
        second.description,
        "Choose the same star again to clear the rating."
    );

    // A tap on the chosen star clears it: no star is chosen or filled.
    assert_eq!(chosen(&s), "2");
    s.click(&star(2));
    s.wait_until(
        "document.querySelector('#dish-chosen').textContent === '0'",
        10_000,
    );
    assert_eq!(s.count(&at("star-rating-clearable", "input:checked")), 0);
    assert_eq!(s.count(&at("star-rating-clearable", ".star.on")), 0);
    // Another star is chosen as before.
    s.click(&star(3));
    s.wait_until(
        "document.querySelector('#dish-chosen').textContent === '3'",
        10_000,
    );
    assert_eq!(s.count(&at("star-rating-clearable", ".star.on")), 3);
    // Space on the chosen star clears it too; the arrow keys still move.
    s.focus(&at("star-rating-clearable", "input:checked"));
    s.press(" ");
    s.wait_until(
        "document.querySelector('#dish-chosen').textContent === '0'",
        10_000,
    );
    s.press(" ");
    s.wait_until(
        "document.querySelector('#dish-chosen').textContent === '3'",
        10_000,
    );
    s.press("ArrowLeft");
    s.wait_until(
        "document.querySelector('#dish-chosen').textContent === '2'",
        10_000,
    );
    s.assert_clean();
}

// ---- radio group row (T48) -------------------------------------------------------------------

#[test]
fn the_row_form_of_a_radio_group_is_one_even_row_with_its_legend() {
    let mut s = Session::new();
    s.open("/widgets/choice-rating-radio", EN);
    same_as_fixture(
        &s,
        &at("radio-group-row", "> fieldset"),
        "widgets/radio-group-row",
    );

    for view in [
        View::small_phone().lang("en"),
        View::phone().lang("en"),
        View::desktop().lang("de"),
    ] {
        s.open("/widgets/choice-rating-radio", view);
        assert_one_even_row(&s, &at("radio-group-row", ".radio-card"), 5);
        assert_one_even_row(&s, &at("radio-group-row-six", ".radio-card"), 6);
        assert_one_even_row(&s, &at("radio-group-row-words", ".radio-card"), 3);
        // Six inside a card, the tightest place: still one row, and "niedrig" stays whole.
        assert_one_even_row(&s, &at("radio-group-row-card", ".radio-card"), 6);
        assert_words_whole(&s, &view.slug());
        // The legend shows above the row; a hint sits under its title.
        let legend = &boxes(&s, &at("radio-group-row", "legend"))[0];
        let card = &boxes(&s, &at("radio-group-row", ".radio-card"))[0];
        assert!(
            legend[3] > 10.0 && legend[1] + legend[3] <= card[1] + 0.5,
            "{legend:?} {card:?}"
        );
        let title = &boxes(
            &s,
            &at(
                "radio-group-row",
                ".radio-card:nth-of-type(1) .radio-card-title",
            ),
        )[0];
        let hint = &boxes(
            &s,
            &at(
                "radio-group-row",
                ".radio-card:nth-of-type(1) .radio-card-hint",
            ),
        )[0];
        assert!(
            hint[1] >= title[1] + title[3] - 0.5,
            "the hint is not under the title: {title:?} {hint:?}"
        );
        s.assert_no_overflow();
    }

    // The radio circle is not drawn; the card is the target; a tap and the arrow keys choose.
    s.open("/widgets/choice-rating-radio", EN);
    assert_eq!(style(&s, &at("radio-group-row", "input"), "opacity"), "0");
    s.click(&at("radio-group-row", ".radio-card:nth-of-type(5)"));
    s.wait_until(
        "document.querySelector('#mood-chosen').textContent === '5'",
        10_000,
    );
    s.focus(&at("radio-group-row", "input:checked"));
    s.press("ArrowLeft");
    s.wait_until(
        "document.querySelector('#mood-chosen').textContent === '4'",
        10_000,
    );
    s.assert_ax("group", "Mood");
    // The chosen card is filled with the primary colour and its text is on-primary, as a chosen
    // chip: told apart by more than a tint (the row form draws no radio circle).
    let (primary, on_primary): (String, String) = (
        s.eval(
            "(() => { const e = document.createElement('i'); e.style.color = 'var(--primary)'; \
             document.body.append(e); const c = getComputedStyle(e).color; e.remove(); return c; })()",
        ),
        s.eval(
            "(() => { const e = document.createElement('i'); e.style.color = 'var(--on-primary)'; \
             document.body.append(e); const c = getComputedStyle(e).color; e.remove(); return c; })()",
        ),
    );
    let chosen = at("radio-group-row", ".radio-card:nth-of-type(4)");
    assert_eq!(style(&s, &chosen, "background-color"), primary);
    assert_eq!(style(&s, &chosen, "color"), on_primary);
    assert_eq!(
        style(&s, &format!("{chosen} .radio-card-title"), "color"),
        on_primary
    );
    assert_ne!(
        style(
            &s,
            &at("radio-group-row", ".radio-card:nth-of-type(1)"),
            "background-color"
        ),
        primary
    );
    // The chosen card's hint ("niedrig", the card of "1") is on-primary too, not the muted grey.
    let hinted = at(
        "radio-group-row-card",
        ".radio-card:nth-of-type(2) .radio-card-hint",
    );
    assert!(s.exists(&at(
        "radio-group-row-card",
        ".radio-card:nth-of-type(2) input:checked"
    )));
    assert_eq!(style(&s, &hinted, "color"), on_primary);
    // Forced colours: the chosen card takes the selection colours.
    s.forced_colors(true);
    assert_eq!(
        style(
            &s,
            &at("radio-group-row", ".radio-card:nth-of-type(4)"),
            "forced-color-adjust"
        ),
        "none"
    );
    s.screenshot("radio-row-forced-colors");
    s.forced_colors(false);
    s.assert_clean();
}

#[test]
fn maud_radio_row_is_one_even_row_and_posts_its_choice() {
    let mut s = Session::new();
    check_maud_page(&mut s, "choice-radio-row");
    s.open_page("/maud/choice-radio-row", View::small_phone().lang("en"));
    same_as_fixture(
        &s,
        &at("radio-row-form", "fieldset:nth-of-type(1)"),
        "widgets/radio-group-row",
    );
    assert_one_even_row(
        &s,
        &at("radio-row-form", "fieldset:nth-of-type(1) .radio-card"),
        5,
    );
    assert_one_even_row(
        &s,
        &at("radio-row-form", "fieldset:nth-of-type(2) .radio-card"),
        6,
    );
    // Six inside a card at 320 px, the tightest place: one row, and no word broken ("niedrig"
    // broke as "niedri" / "g" before the row form's cards lost their side padding).
    assert_one_even_row(&s, &at("radio-row-card", ".radio-card"), 6);
    assert_words_whole(&s, "320 px");
    assert_eq!(
        style(
            &s,
            &at("radio-row-card", ".radio-card:nth-of-type(2)"),
            "background-color"
        ),
        style(
            &s,
            &at("radio-row-form", "button[type='submit']"),
            "background-color"
        ),
        "the chosen card is filled as a primary button is"
    );
    for view in [View::small_phone().lang("de").dark(), EN] {
        s.open_page("/maud/choice-radio-row", view);
        assert_words_whole(&s, &view.slug());
    }
    s.open_page("/maud/choice-radio-row", View::small_phone().lang("en"));
    s.assert_no_overflow();

    click_centered(
        &s,
        &at(
            "radio-row-form",
            "fieldset:nth-of-type(1) .radio-card:nth-of-type(2)",
        ),
    );
    click_centered(
        &s,
        &at(
            "radio-row-form",
            "fieldset:nth-of-type(2) .radio-card:nth-of-type(6)",
        ),
    );
    click_centered(&s, &at("radio-row-form", "button[type='submit']"));
    wait_posted(&s, &["mood=2", "sleep=5"]);
    // The answer shows the posted choice as chosen.
    assert!(s.exists(&at(
        "radio-row-form",
        "input[name='mood'][value='2']:checked"
    )));
    s.assert_clean();
}

// ---- progress and meter (T49) ----------------------------------------------------------------

/// The progress states both galleries share, checked on the page open in `s`.
fn progress_states(s: &mut Session) {
    same_as_fixture(
        s,
        &at("progress-warn", "> .progress-row"),
        "widgets/progress-warn",
    );
    same_as_fixture(
        s,
        &at("progress-thin", "> .progress-row"),
        "widgets/progress-thin",
    );
    same_as_fixture(
        s,
        &at("progress-decorative", ".progress-row"),
        "widgets/progress-decorative",
    );
    same_as_fixture(
        s,
        &at("meter-hidden-label", "> .progress-row"),
        "widgets/meter-hidden-label",
    );

    // The tones are their own colours; thin is a 4 px line.
    let colour = |s: &Session, state: &str, n: usize| {
        style(
            s,
            &at(state, &format!(".progress-row:nth-of-type({n}) progress")),
            "color",
        )
    };
    let (plain, neutral, warn) = (
        colour(s, "progress-tones", 1),
        colour(s, "progress-tones", 2),
        colour(s, "progress-tones", 3),
    );
    assert!(
        plain != neutral && plain != warn && neutral != warn,
        "{plain} {neutral} {warn}"
    );
    assert_eq!(style(s, &at("progress-thin", "progress"), "height"), "4px");
    assert_eq!(style(s, &at("progress-warn", "progress"), "height"), "10px");

    // A decorative bar adds nothing to the link's name.
    let link = s.ax_of("#goal-link");
    assert_eq!(
        (link.role.as_str(), link.name.as_str()),
        ("link", "Run a 10k: 2 of 5 milestones")
    );
    // A hidden label still names the meter, and takes no room.
    let meter = s.ax_of(&at("meter-hidden-label", "meter"));
    assert_eq!(
        (meter.role.as_str(), meter.name.as_str()),
        ("meter", "Protein")
    );
    let label = &boxes(s, &at("meter-hidden-label", ".progress-label"))[0];
    assert!(label[2] <= 1.0 && label[3] <= 1.0, "{label:?}");
    // An announced label is a polite live region.
    let live = s.ax_of(&at("progress-announced", ".progress-label"));
    assert_eq!(live.prop("live"), "polite");

    // Forced colours: the thin bar keeps a fill inside its border.
    s.forced_colors(true);
    assert_eq!(style(s, &at("progress-thin", "progress"), "height"), "6px");
    s.screenshot("progress-forced-colors");
    s.forced_colors(false);
}

#[test]
fn progress_tones_thin_hidden_decorative_and_announced() {
    let mut s = Session::new();
    s.check_page("/widgets/choice-progress");
    s.open("/widgets/choice-progress", EN);
    same_as_fixture(
        &s,
        &at("progress-announced", "> .progress-row"),
        "widgets/progress-announced",
    );
    progress_states(&mut s);

    // The announced label changes in place, so it is read out.
    s.click("#check-one");
    s.wait_until(
        "document.querySelector(\"[data-state='progress-announced'] .progress-label\").textContent === '4 of 11 done'",
        10_000,
    );
    assert_eq!(
        s.attr(&at("progress-announced", ".progress-label"), "aria-live")
            .as_deref(),
        Some("polite")
    );
    // A meter with a hidden label in a table cell keeps its width.
    let cell = &boxes(&s, &at("meter-hidden-label-table", "td meter"))[0];
    assert!(cell[2] >= 60.0, "{cell:?}");
    s.assert_clean();
}

#[test]
fn maud_progress_tones_thin_hidden_decorative_and_announced() {
    let mut s = Session::new();
    check_maud_page(&mut s, "choice-progress");
    s.open_page("/maud/choice-progress", EN);
    same_as_fixture(
        &s,
        &at("progress-announced", "> .progress-row"),
        "widgets/progress-announced",
    );
    progress_states(&mut s);
    s.assert_clean();
}

// ---- icons (issue 86) ------------------------------------------------------------------------

#[test]
fn the_icon_page_draws_the_new_icons() {
    let mut s = Session::new();
    s.open("/existing/icons", EN);
    assert_eq!(s.count("[data-state='all'] dl.kv > div"), 60);
    for name in [
        "Camera",
        "Spark",
        "Microphone",
        "SoundFile",
        "ArrowRightToBar",
        "Branch",
        "Speaker",
        "Pen",
        "ChevronsRight",
        "DotsHorizontal",
        "DotsVertical",
        "Bulb",
        "ArrowDownToLines",
        "Broom",
        "RefreshCheck",
    ] {
        // Drawn inside the 24 px box, and not empty.
        let bbox: Vec<f64> = s.eval(&format!(
            "(() => {{ const dt = [...document.querySelectorAll(\"[data-state='all'] dt\")].find(d => d.textContent === {}); \
             if (!dt) return [-1, -1, -1, -1]; const b = dt.nextElementSibling.querySelector('svg').getBBox(); \
             return [b.x, b.y, b.width, b.height]; }})()",
            js_string(name)
        ));
        assert!(bbox[0] >= 0.0, "{name} is not on the icon page");
        assert!(
            bbox[2] >= 1.9 && bbox[3] >= 1.9,
            "{name} draws nothing: {bbox:?}"
        );
        assert!(
            bbox[0] + bbox[2] <= 24.01 && bbox[1] + bbox[3] <= 24.01,
            "{name} leaves its box: {bbox:?}"
        );
    }
    s.screenshot("icons");
    s.assert_clean();
}
