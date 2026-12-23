//! The browser tests of
//! the 0.5.0 additions (rows, disclosure, data table, notice, avatar and image, Markdown): the gallery pages and the maud pages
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

/// The same, with the CSSOM styles the widget set in the browser left out (they are no
/// attribute in the markup the server or the host renders).
fn same_as_fixture_without_cssom(s: &Session, selector: &str, name: &str) {
    let html: String = s.eval(&format!(
        "(() => {{ const c = document.querySelector({}).cloneNode(true); \
         [c, ...c.querySelectorAll('[style]')].forEach(e => e.removeAttribute('style')); \
         return c.outerHTML; }})()",
        js_string(selector)
    ));
    aba_contract::assert_fixture(name, &html);
}

/// The state `name` of the page and `rest` inside it: `[data-state='name'] rest`.
fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// A computed style property of the first element at `selector` (or of its `pseudo` element).
fn style_of(s: &Session, selector: &str, pseudo: Option<&str>, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({}), {}).getPropertyValue({})",
        js_string(selector),
        pseudo.map_or("null".to_string(), js_string),
        js_string(property),
    ))
}

fn style(s: &Session, selector: &str, property: &str) -> String {
    style_of(s, selector, None, property)
}

/// The box of the first element at `selector`: (left, top, width, height) in px.
fn rect(s: &Session, selector: &str) -> (f64, f64, f64, f64) {
    let r: Vec<f64> = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.left, r.top, r.width, r.height]; }})()",
        js_string(selector)
    ));
    (r[0], r[1], r[2], r[3])
}

/// The control at `selector` is at least 44 by 44 px.
fn assert_tap_size(s: &Session, selector: &str) {
    let (_, _, w, h) = rect(s, selector);
    assert!(
        w >= 43.5 && h >= 43.5,
        "{selector} is {w} x {h} px, smaller than 44 x 44"
    );
}

/// A maud page in the six views of `View::all` and in English on a phone and a desktop: clean,
/// no overflow, a heading, a screenshot each (as w4_maud.rs checks its pages).
fn check_maud_page(s: &mut Session, slug: &str) {
    let path = format!("/maud/{slug}");
    let mut views = View::all();
    views.push(View::phone().lang("en"));
    views.push(View::desktop().dark().lang("en"));
    for view in views {
        s.open_page(&path, view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "{path} has no h1");
        s.screenshot(&format!("{slug}-{}", view.slug()));
    }
}

// ---- rows ------------------------------------------------------------------------------

#[test]
fn rows_with_actions_a_fold_and_their_states() {
    let mut s = Session::new();
    s.check_page("/widgets/rows-more");
    s.open("/widgets/rows-more", EN);
    for name in ["row-list-actions", "row-list-current", "row-list-quiet"] {
        same_as_fixture(&s, &at(name, "> ul"), &format!("widgets/{name}"));
    }

    // The current row: the attribute, an edge on its start side and a bolder title.
    let current = at("row-list-current", "li[aria-current='step']");
    assert_eq!(style(&s, &current, "border-left-width"), "3px");
    assert_eq!(
        style(&s, &format!("{current} .row-title"), "font-weight"),
        "700"
    );
    // A quiet row's title is muted and plain, like the second line.
    let quiet = at("row-list-quiet", "li.row.quiet");
    assert_eq!(
        style(&s, &format!("{quiet} .row-title"), "font-weight"),
        "400"
    );
    assert_eq!(
        style(&s, &format!("{quiet} .row-title"), "color"),
        style(&s, &format!("{quiet} .row-meta"), "color")
    );

    // The fold is as wide as the row; the actions are 44 px targets.
    let row = at("row-list-actions", "li.row:first-child");
    let (_, _, row_w, _) = rect(&s, &row);
    let (_, _, below_w, _) = rect(&s, &format!("{row} .row-below"));
    assert!((row_w - below_w).abs() < 1.0, "{below_w} of {row_w}");
    assert_tap_size(&s, &format!("{row} .row-actions .btn"));

    // The live row: Done makes it quiet and says so; the fold opens and its form works.
    let live = at("row-actions-live", "li.row:first-child");
    s.click("#row-done");
    s.wait_for(&at("row-actions-live", "li.row.quiet"), 2_000);
    assert_eq!(s.text("#row-done"), "Open again");
    s.click(&format!("{live} .row-below summary"));
    s.wait_for(&format!("{live} .row-below details[open]"), 2_000);
    let heading = s.ax_of(&format!("{live} .row-below summary h3"));
    assert_eq!(
        (heading.role.as_str(), heading.name.as_str()),
        ("heading", "Rename")
    );
    s.click("#row-rename-save");
    s.wait_until(
        "document.querySelector('#row-renamed').textContent === '1'",
        2_000,
    );

    // The plan: the next day becomes the current one, the one before it quiet.
    s.click("#plan-next");
    s.wait_until(
        &format!(
            "document.querySelector({})?.textContent === 'Wednesday'",
            js_string(&at("row-plan", "li[aria-current='step'] .row-title"))
        ),
        2_000,
    );
    assert_eq!(s.count(&at("row-plan", "li.row.quiet")), 2);
    assert_eq!(s.count(&at("row-plan", "li[aria-current]")), 1);

    // On a small phone the actions wrap under the text and stay inside the row.
    s.open("/widgets/rows-more", View::small_phone().lang("en"));
    let long = at("row-actions-live", "li.row:nth-child(2)");
    let (row_left, _, row_w, _) = rect(&s, &long);
    let (left, top, w, _) = rect(&s, &format!("{long} .row-actions"));
    let (_, main_top, _, main_h) = rect(&s, &format!("{long} .row-main"));
    assert!(
        left >= row_left - 0.5 && left + w <= row_left + row_w + 0.5,
        "the actions stick out"
    );
    assert!(
        top >= main_top + main_h - 0.5,
        "the actions wrap under the text"
    );
    for button in ["button:nth-child(1)", "button:nth-child(2)"] {
        assert_tap_size(&s, &format!("{long} .row-actions {button}"));
    }
    s.assert_no_overflow();
    s.assert_clean();
}

// ---- disclosure ------------------------------------------------------------------------

#[test]
fn a_disclosure_with_a_heading_an_anchor_and_an_open_state_the_app_holds() {
    let mut s = Session::new();
    s.check_page("/widgets/disclosure-more");
    s.open("/widgets/disclosure-more", EN);
    same_as_fixture(
        &s,
        &at("disclosure-heading", "> details"),
        "widgets/disclosure-heading",
    );

    // The title is a heading of its level, in a summary that still says expanded or collapsed.
    let heading = s.ax_of(&at("disclosure-heading", "summary h3"));
    assert_eq!(
        (heading.role.as_str(), heading.name.as_str()),
        ("heading", "Nutrition")
    );
    assert_eq!(heading.prop("level"), "3");
    assert_eq!(
        s.ax_of(&at("disclosure-heading", "summary"))
            .prop("expanded"),
        "true"
    );
    // It looks like the summary's text, not like a page heading.
    assert_eq!(
        style(&s, &at("disclosure-heading", "summary h3"), "font-size"),
        style(&s, &at("disclosure-heading", "summary"), "font-size")
    );
    assert_eq!(
        style(&s, &at("disclosure-heading", "summary h3"), "margin-top"),
        "0px"
    );

    // Held by the app: it opens and closes it, and the person's toggle comes back to it; only
    // the person's change is reported.
    let details = at("disclosure-held", "details");
    assert_eq!(s.attr(&details, "open"), None);
    s.click("#held-open");
    s.wait_for(&format!("{details}[open]"), 2_000);
    s.wait_until(
        "document.querySelector('#held-state').textContent === 'true'",
        2_000,
    );
    s.sleep_ms(300);
    assert_eq!(s.text("#held-toggles"), "0");
    s.click(&at("disclosure-held", "summary"));
    s.wait_until(
        "document.querySelector('#held-state').textContent === 'false'",
        2_000,
    );
    assert_eq!(s.attr(&details, "open"), None);
    assert_eq!(s.text("#held-toggles"), "1");
    s.click("#held-open");
    s.wait_for(&format!("{details}[open]"), 2_000);
    s.click("#held-close");
    s.wait_until(
        &format!("!document.querySelector({}).open", js_string(&details)),
        2_000,
    );
    s.sleep_ms(300);
    assert_eq!(s.text("#held-toggles"), "1");
    // The keyboard still opens it (the browser's own summary), and the app hears it.
    s.focus(&at("disclosure-held", "summary"));
    s.press("Enter");
    s.wait_until(
        "document.querySelector('#held-state').textContent === 'true'",
        2_000,
    );
    assert_eq!(s.text("#held-toggles"), "2");

    // An id is an anchor a link leads to.
    s.click(&at("disclosure-anchor", "a[href='#rename-anchor']"));
    s.wait_until("location.hash === '#rename-anchor'", 2_000);
    let (_, top, _, _) = rect(&s, "#rename-anchor");
    let height: f64 = s.eval("window.innerHeight");
    assert!(top >= -1.0 && top < height, "the anchor is in view: {top}");
    s.assert_clean();
}

// ---- table -----------------------------------------------------------------------------

#[test]
fn a_table_with_a_footer_a_row_class_and_the_stacked_phone_layout() {
    let mut s = Session::new();
    s.check_page("/widgets/table-more");
    for (view, stacked) in [
        (View::small_phone().lang("en"), true),
        (EN, true),
        (View::desktop().lang("en"), false),
    ] {
        s.open("/widgets/table-more", view);
        for name in ["table-footer", "table-row-class", "table-stacked"] {
            same_as_fixture(&s, &at(name, ".table-wrap"), &format!("widgets/{name}"));
        }
        let cell = at("table-stacked", "tbody tr:first-child td:nth-child(2)");
        let row = at("table-stacked", "tbody tr:first-child");
        if stacked {
            // Each row a block of its cells, each cell with its column's title above it.
            assert_eq!(style(&s, &row, "display"), "grid", "{}", view.slug());
            assert_eq!(
                style_of(&s, &cell, Some("::before"), "content"),
                "\"Per serving\""
            );
            // The header row is read, not shown; a header of sort buttons stays as a bar.
            let (_, _, _, head_h) = rect(&s, &at("table-stacked", "thead"));
            assert!(head_h <= 1.5, "the header is not shown: {head_h}");
            let (_, _, _, bar_h) = rect(&s, &at("table-stacked-wide", "thead"));
            assert!(bar_h >= 43.5, "the sort bar shows: {bar_h}");
            assert_tap_size(&s, &at("table-stacked-wide", ".th-sort"));
            // The table stays a table to a screen reader.
            assert_eq!(s.ax_of(&at("table-stacked", "table")).role, "table");
            assert_eq!(s.ax_of(&cell).role, "cell");
            assert_eq!(
                s.ax_of(&at("table-stacked", "thead th")).role,
                "columnheader"
            );
            // An empty cell in the middle of a body row takes no room but stays a cell, so the
            // cell after it keeps its own column header.
            let gap = at("table-stacked-gap", "tbody tr:first-child td:nth-child(2)");
            assert_eq!(s.text(&gap), "", "the middle cell is empty");
            let (_, _, gap_w, gap_h) = rect(&s, &gap);
            assert!(gap_w <= 1.5 && gap_h <= 1.5, "{gap_w} x {gap_h}");
            let node = s.ax_of(&gap);
            assert!(!node.ignored, "the empty cell is still read");
            assert_eq!(node.role, "cell");
            let after = at("table-stacked-gap", "tbody tr:first-child td:nth-child(3)");
            assert_eq!(s.ax_of(&after).role, "cell");
            assert_eq!(
                style_of(&s, &after, Some("::before"), "content"),
                "\"Per day\""
            );
            // The wide one does not scroll sideways: its frame is as wide as the page allows.
            let (_, _, frame_w, _) = rect(&s, &at("table-stacked-wide", ".table-wrap"));
            let scroll: f64 = s.eval(&format!(
                "document.querySelector({}).scrollWidth",
                js_string(&at("table-stacked-wide", ".table-wrap"))
            ));
            assert!(scroll <= frame_w + 0.5, "{scroll} in {frame_w}");
        } else {
            assert_eq!(style(&s, &row, "display"), "table-row");
            assert_eq!(style_of(&s, &cell, Some("::before"), "content"), "none");
            let (_, _, _, head_h) = rect(&s, &at("table-stacked", "thead"));
            assert!(head_h > 20.0, "the header shows on a desktop: {head_h}");
        }
        // The footer row stands apart; the row class is the app's.
        assert_eq!(
            style(&s, &at("table-footer", "tfoot td"), "font-weight"),
            "700"
        );
        assert_eq!(s.count(&at("table-stacked-wide", "tbody tr.muted")), 1);
        s.assert_no_overflow();
        s.screenshot(&format!("table-more-{}", view.slug()));
    }
    // Sorting a stacked table sorts its body, never its footer.
    s.open("/widgets/table-more", EN);
    let first = at("table-stacked-wide", "tbody tr:first-child td:first-child");
    assert!(s.text(&first).starts_with("Oat"), "the most per day first");
    s.click(&at("table-stacked-wide", "thead th:nth-child(2) .th-sort"));
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.startsWith('Cocoa')",
            js_string(&first)
        ),
        2_000,
    );
    assert_eq!(
        s.text(&at("table-stacked-wide", "tfoot td:first-child")),
        "Total"
    );
    s.assert_clean();
}

// ---- notice -------------------------------------------------------

#[test]
fn a_flash_folds_away_in_its_place_and_info_draws_the_info_icon() {
    let mut s = Session::new();
    s.check_page("/widgets/notice-more");
    s.open("/widgets/notice-more", EN);
    same_as_fixture(&s, &at("notice-flash", "> .notice"), "widgets/notice-flash");
    same_as_fixture(&s, &at("notice-info", "> .notice"), "widgets/notice-info");
    assert_eq!(
        s.attr(&at("notice-info", ".notice svg path"), "d")
            .as_deref(),
        Some(aba_kit::ui::Icon::Info.paths()[0])
    );

    // The flash fades and folds after its time, and stays in the accessibility tree.
    let flash = at("notice-flash", ".notice");
    assert_eq!(style(&s, &flash, "animation-name"), "aba-notice-fold");
    assert!(rect(&s, &flash).3 > 20.0);
    s.wait_until(
        &format!(
            "document.querySelector({}).getBoundingClientRect().height < 0.5",
            js_string(&flash)
        ),
        8_000,
    );
    let node = s.ax_of(&flash);
    assert!(!node.ignored, "the folded flash is still read");
    assert_eq!(node.role, "status");

    // A flash that comes after an action: what follows moves up into its place.
    s.click("#flash-save");
    s.wait_for("#flash-slot .notice.flash", 2_000);
    let before = rect(&s, "#after-flash").1;
    s.wait_until(
        "document.querySelector('#flash-slot .notice').getBoundingClientRect().height < 0.5",
        8_000,
    );
    let after = rect(&s, "#after-flash").1;
    assert!(
        after < before - 20.0,
        "the line moved up: {before} to {after}"
    );

    // A flash that stays mounted shows again when its words change, and folds again after.
    let kept = at("notice-flash-kept", ".notice");
    s.wait_until(
        &format!(
            "document.querySelector({}).getBoundingClientRect().height < 0.5",
            js_string(&kept)
        ),
        8_000,
    );
    s.click("#flash-again");
    s.wait_until(
        &format!(
            "(() => {{ const e = document.querySelector({}); return e.textContent.includes('Saved (2).') \
             && e.getBoundingClientRect().height > 20 && getComputedStyle(e).opacity === '1'; }})()",
            js_string(&kept)
        ),
        2_000,
    );
    s.wait_until(
        &format!(
            "document.querySelector({}).getBoundingClientRect().height < 0.5",
            js_string(&kept)
        ),
        8_000,
    );
    s.assert_clean();

    // Under reduced motion nothing fades or moves: the flash stays.
    s.reduced_motion(true);
    s.open("/widgets/notice-more", EN);
    assert_eq!(style(&s, &flash, "animation-name"), "none");
    s.sleep_ms(4_200);
    assert!(rect(&s, &flash).3 > 20.0, "the flash stays");
    assert_eq!(style(&s, &flash, "opacity"), "1");
    s.reduced_motion(false);
}

// ---- avatar and image ------------------------------------------------------------------

#[test]
fn an_avatar_with_a_colour_more_sizes_the_whole_picture_and_a_crop_and_an_image_that_fills() {
    let mut s = Session::new();
    s.check_page("/widgets/avatar-more");
    s.open("/widgets/avatar-more", EN);
    same_as_fixture(
        &s,
        &at("avatar-fill", "img.avatar.fill"),
        "widgets/avatar-fill",
    );
    same_as_fixture(
        &s,
        &at("avatar-whole", "img.avatar"),
        "widgets/avatar-whole",
    );
    same_as_fixture_without_cssom(
        &s,
        &at("avatar-crop", "span.avatar.crop"),
        "widgets/avatar-crop",
    );
    same_as_fixture(&s, &at("image-fill", "img"), "widgets/image-fill");
    same_as_fixture(
        &s,
        &at("image-fallback-fill", ".img-fallback"),
        "widgets/image-fallback-fill",
    );

    // The app's colour, through CSSOM, with the initials in black or white by contrast.
    let colours = at("avatar-colour", ".avatar");
    let nth = |n: usize| format!("{colours}:nth-child({n})");
    assert_eq!(style(&s, &nth(1), "background-color"), "rgb(122, 62, 157)");
    assert_eq!(style(&s, &nth(1), "color"), "rgb(255, 255, 255)");
    assert_eq!(style(&s, &nth(2), "background-color"), "rgb(245, 215, 110)");
    assert_eq!(style(&s, &nth(2), "color"), "rgb(0, 0, 0)");
    assert_eq!(style(&s, &nth(4), "background-color"), "rgb(122, 62, 157)");
    // A picture that fails shows the initials on the colour.
    s.wait_until(
        &format!(
            "document.querySelector({})?.tagName === 'SPAN'",
            js_string(&nth(5))
        ),
        5_000,
    );
    assert_eq!(style(&s, &nth(5), "background-color"), "rgb(42, 122, 74)");
    s.assert_ax("image", "Lou Beispiel");

    // 96 px; fill: as wide as its tile, square.
    let xl = at("avatar-sizes-more", ".avatar.xlarge");
    assert_eq!((rect(&s, &xl).2, rect(&s, &xl).3), (96.0, 96.0));
    let fill = at("avatar-fill", "li:first-child .avatar.fill");
    let (_, _, fill_w, fill_h) = rect(&s, &fill);
    let tile_w: f64 = s.eval(&format!(
        "(() => {{ const t = document.querySelector({}); const c = getComputedStyle(t); \
         return t.clientWidth - parseFloat(c.paddingLeft) - parseFloat(c.paddingRight); }})()",
        js_string(&at("avatar-fill", "li:first-child .tile"))
    ));
    assert!((fill_w - tile_w).abs() < 1.0, "{fill_w} in {tile_w}");
    assert!((fill_w - fill_h).abs() < 1.0, "square: {fill_w} x {fill_h}");

    // The whole picture keeps its shape: a 2:3 portrait 96 px wide with a 1 px edge is 94 x 141
    // inside the edge, 143 px high.
    s.wait_until(
        &format!(
            "document.querySelector({}).complete",
            js_string(&at("avatar-whole", "img"))
        ),
        5_000,
    );
    let (_, _, whole_w, whole_h) = rect(&s, &at("avatar-whole", "img"));
    assert_eq!(whole_w, 96.0);
    assert!(
        (whole_h - ((whole_w - 2.0) * 1.5 + 2.0)).abs() < 1.0,
        "{whole_h}"
    );
    assert_ne!(
        style(&s, &at("avatar-whole", "img"), "border-radius"),
        "50%"
    );

    // The crop: the app hears the picture's size and zooms onto its upper part; the frame cuts it.
    s.wait_until(
        "document.querySelector('#crop-loaded').textContent === '200x300'",
        5_000,
    );
    let picture = at("avatar-crop", ".avatar.crop .avatar-picture");
    s.wait_until(
        &format!(
            "getComputedStyle(document.querySelector({})).transform === 'matrix(1.7, 0, 0, 1.7, 0, 0)'",
            js_string(&picture)
        ),
        2_000,
    );
    assert_eq!(style(&s, &picture, "object-position"), "50% 25%");
    let frame = at("avatar-crop", ".avatar.crop");
    assert_eq!((rect(&s, &frame).2, rect(&s, &frame).3), (64.0, 64.0));
    assert_eq!(style(&s, &frame, "overflow"), "hidden");
    let crop_node = s.ax_of(&frame);
    assert_eq!(
        (crop_node.role.as_str(), crop_node.name.as_str()),
        ("image", "Kai Muster")
    );

    // An image that fills its frame; its fallback takes the frame's place, no taller.
    let (_, _, img_w, img_h) = rect(&s, &at("image-fill", "img"));
    assert_eq!((img_w, img_h), (158.0, 118.0));
    let (_, _, _, fallback_h) = rect(&s, &at("image-fallback-fill", ".img-fallback"));
    assert!(
        fallback_h <= 62.5,
        "the fallback fits its frame: {fallback_h}"
    );
    s.assert_clean();
}

// ---- Markdown --------------------------------------------------------------------------

#[test]
fn markdown_with_heading_ids_outside_links_task_lists_and_a_text_hook() {
    let mut s = Session::new();
    s.check_page("/flows/markdown-options");
    s.open("/flows/markdown-options", EN);
    for name in [
        "markdown-heading-ids",
        "markdown-heading-links",
        "markdown-footnotes",
        "markdown-html-comments",
        "markdown-address-hook",
        "markdown-external-links",
        "markdown-task-lists",
        "markdown-text-hook",
    ] {
        same_as_fixture(&s, &at(name, ".md"), &format!("flows/{name}"));
    }
    let all = at("markdown-everything", ".md");

    // A link to a heading's id leads to it; the second heading of the same name is numbered.
    // The headings' ids carry the `md-` prefix (they never meet an id of the page); the link in
    // the text, written `#method`, points at it.
    assert!(s.exists("#md-method") && s.exists("#md-method-1"));
    assert!(!s.exists("#method"));
    s.click(&format!("{all} a[href='#md-method']"));
    s.wait_until("location.hash === '#md-method'", 2_000);
    let target: String = s.eval("document.getElementById(location.hash.slice(1)).textContent");
    assert_eq!(target, "Method");

    // An outside link opens a new tab and says so; the app's own and a mail link do not.
    let outside = format!("{all} a[href='https://example.org/shop']");
    assert_eq!(s.attr(&outside, "target").as_deref(), Some("_blank"));
    assert_eq!(
        s.attr(&outside, "rel").as_deref(),
        Some("noopener noreferrer")
    );
    s.assert_ax("link", "the shop (opens in a new tab)");
    assert_eq!(s.count(&format!("{all} a[target]")), 2);
    assert_eq!(s.attr(&format!("{all} a[href^='mailto']"), "target"), None);

    // Task lists: disabled checkboxes, drawn only (no unlabelled control in the accessibility
    // tree); the state is a word a screen reader hears, no bullet.
    assert_eq!(s.count(&format!("{all} .md-task")), 3);
    assert_eq!(s.count(&format!("{all} .md-task:checked")), 1);
    assert_eq!(s.count(&format!("{all} .md-task:not(:disabled)")), 0);
    for tick in [".md-task:checked", ".md-task:not(:checked)"] {
        let node = s.ax_of(&format!("{all} {tick}"));
        assert!(node.ignored, "{tick} is hidden from a screen reader");
    }
    assert_eq!(
        s.count(&format!("{all} li > .md-task + span.sr-only")),
        3,
        "each task says its state"
    );
    assert_eq!(
        s.text(&format!("{all} li:has(> .md-task:checked) > span.sr-only")),
        "Done:"
    );
    assert_eq!(
        s.text(&format!(
            "{all} li:has(> .md-task:not(:checked)) > span.sr-only"
        )),
        "Open:"
    );
    assert_eq!(
        style(&s, &format!("{all} li:has(> .md-task)"), "list-style-type"),
        "none"
    );
    assert_eq!(
        style(
            &s,
            &format!("{all} li:not(:has(.md-task))"),
            "list-style-type"
        ),
        "disc"
    );

    // The text hook set the symbols in the text, not in code.
    assert!(s.count(&format!("{all} sub")) >= 2);
    assert_eq!(s.count(&format!("{all} code sub")), 0);
    assert!(s.text(&format!("{all} pre code")).contains("m_m"));

    // German: the hint after an outside link and a task's state follow the app's language.
    s.open("/flows/markdown-options", View::phone().lang("de"));
    s.assert_ax("link", "the shop (öffnet in einem neuen Tab)");
    assert_eq!(
        s.text(&at(
            "markdown-task-lists",
            "li:has(> .md-task:checked) > span.sr-only"
        )),
        "Erledigt:"
    );
    s.assert_clean();
}

#[test]
fn markdown_footnotes_comments_and_addresses_work_in_a_browser() {
    let mut s = Session::new();
    s.open("/flows/markdown-options", EN);

    // A footnote's reference leads to its note, whose id sits in the `md-fn-` namespace.
    let notes = at("markdown-footnotes", ".md");
    assert_eq!(s.text(&format!("{notes} .footnote-reference")), "1");
    s.click(&format!("{notes} .footnote-reference a[href='#md-fn-2']"));
    s.wait_until("location.hash === '#md-fn-2'", 2_000);
    let note: String = s.eval("document.getElementById('md-fn-2').textContent");
    assert!(note.contains("Cover it."), "{note}");
    assert!(!s.exists("#a") && !s.exists("#b"));

    // A heading link inside the block leads to the namespaced heading.
    let links = at("markdown-heading-links", ".md");
    s.click(&format!("{links} a[href='#md-tips']"));
    s.wait_until("location.hash === '#md-tips'", 2_000);

    // A dropped comment is not in the page at all, not even as text.
    let comments = at("markdown-html-comments", ".md");
    let shown = s.text(&comments);
    assert!(shown.contains("Before after."), "{shown}");
    assert!(
        !shown.contains("<!--") && !shown.contains("many"),
        "{shown}"
    );

    // The address hook's addresses are the ones in the page; a refused one is plain text.
    let hooked = at("markdown-address-hook", ".md");
    assert_eq!(
        s.attr(&format!("{hooked} a"), "href").as_deref(),
        Some("/view?path=notes/b.md")
    );
    assert_eq!(
        s.attr(&format!("{hooked} img"), "src").as_deref(),
        Some("/picture?path=cover.png")
    );
    assert_eq!(s.count(&format!("{hooked} a")), 1);
    s.assert_clean_except_loads(&["/picture?path=cover.png"]);
}

// ---- the maud twins --------------------------------------------------------------------------

/// A state of a maud page compared with a fixture: (state, what inside it, fixture).
type FixtureState = (&'static str, &'static str, &'static str);

/// The maud pages.
const MAUD_PAGES: [&str; 6] = [
    "blocks-rows",
    "blocks-disclosure",
    "blocks-table",
    "blocks-notice",
    "blocks-markdown",
    "blocks-measure",
];

#[test]
fn the_maud_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for slug in MAUD_PAGES {
        check_maud_page(&mut s, slug);
    }
}

#[test]
fn the_maud_pages_carry_the_production_csp_no_script_no_style_and_are_listed() {
    let mut s = Session::new();
    s.open_page("/maud", EN);
    for slug in MAUD_PAGES {
        assert!(
            s.exists(&format!("a[href^='/maud/{slug}']")),
            "the index lists {slug}"
        );
    }
    for slug in MAUD_PAGES {
        s.open_page(&format!("/maud/{slug}"), EN);
        let csp: String = s.eval(
            "(async () => (await fetch(location.pathname)).headers.get('content-security-policy'))()",
        );
        assert_eq!(csp, aba_kit::http::CONTENT_SECURITY_POLICY, "{slug}");
        // The one script a page may carry is the chart script (same origin, no inline code).
        assert_eq!(
            s.count("script:not([src='/aba/aba-chart.js'])"),
            0,
            "{slug} has a script element"
        );
        assert_eq!(s.count("[style]"), 0, "{slug} has an inline style");
        s.assert_clean();
    }
}

#[test]
fn the_maud_twins_match_their_fixtures_in_the_browser() {
    let mut s = Session::new();
    let pages: [(&str, &[FixtureState]); 5] = [
        (
            "blocks-rows",
            &[
                ("row-list-actions", "> ul", "widgets/row-list-actions"),
                ("row-list-current", "> ul", "widgets/row-list-current"),
                ("row-list-quiet", "> ul", "widgets/row-list-quiet"),
            ],
        ),
        (
            "blocks-disclosure",
            &[(
                "disclosure-heading",
                "> details",
                "widgets/disclosure-heading",
            )],
        ),
        (
            "blocks-table",
            &[
                ("table-footer", "> .table-wrap", "widgets/table-footer"),
                (
                    "table-row-class",
                    "> .table-wrap",
                    "widgets/table-row-class",
                ),
                ("table-stacked", "> .table-wrap", "widgets/table-stacked"),
            ],
        ),
        (
            "blocks-notice",
            &[
                ("notice-flash", "> .notice", "widgets/notice-flash"),
                ("notice-info", "> .notice", "widgets/notice-info"),
            ],
        ),
        (
            "blocks-markdown",
            &[
                (
                    "markdown-heading-ids",
                    "> .md",
                    "flows/markdown-heading-ids",
                ),
                (
                    "markdown-external-links",
                    "> .md",
                    "flows/markdown-external-links",
                ),
                (
                    "markdown-heading-links",
                    "> .md",
                    "flows/markdown-heading-links",
                ),
                ("markdown-footnotes", "> .md", "flows/markdown-footnotes"),
                (
                    "markdown-html-comments",
                    "> .md",
                    "flows/markdown-html-comments",
                ),
                (
                    "markdown-address-hook",
                    "> .md",
                    "flows/markdown-address-hook",
                ),
                ("markdown-task-lists", "> .md", "flows/markdown-task-lists"),
                ("markdown-text-hook", "> .md", "flows/markdown-text-hook"),
            ],
        ),
    ];
    for (slug, states) in pages {
        s.open_page(&format!("/maud/{slug}"), EN);
        for (state, rest, fixture) in states {
            same_as_fixture(&s, &at(state, rest), fixture);
        }
    }
}

#[test]
fn a_maud_row_posts_its_own_form_and_its_fold_opens_without_a_script() {
    let mut s = Session::new();
    s.open_page("/maud/blocks-rows", EN);
    let first = at("row-forms", "li.row:first-child");
    assert!(!s.exists(&format!("{first}.quiet")));
    s.click(&format!("{first} .row-actions button"));
    // The answer to the post is a new page: a click on one that is not loaded to its end can get lost.
    s.wait_loaded(
        &format!(
            "document.querySelector({}) !== null",
            js_string(&at("row-forms", "li.row.quiet"))
        ),
        5_000,
    );
    assert_eq!(
        s.text(&format!("{first} .row-actions button")),
        "Open again"
    );
    // The fold: a native details with a heading; its form posts.
    s.click(&format!("{first} .row-below summary"));
    s.wait_for(&format!("{first} .row-below details[open]"), 2_000);
    let heading = s.ax_of(&format!("{first} .row-below summary h3"));
    assert_eq!(heading.name, "Rename");
    assert_tap_size(&s, &format!("{first} .row-actions button"));
    // The current row of the plan.
    assert_eq!(
        s.text(&at("row-plan", "li[aria-current='step'] .row-title")),
        "Wednesday"
    );
    s.assert_clean();
}

#[test]
fn a_maud_flash_after_a_post_folds_away_and_the_stacked_table_labels_its_cells() {
    let mut s = Session::new();
    s.open_page("/maud/blocks-notice", EN);
    assert!(!s.exists("[data-state='notice-flash-posted']"));
    s.click(&at("notice-save", "button"));
    s.wait_for(&at("notice-flash-posted", ".notice.flash"), 5_000);
    let flash = at("notice-flash-posted", ".notice");
    assert_eq!(s.attr(&flash, "role").as_deref(), Some("status"));
    s.wait_until(
        &format!(
            "document.querySelector({}).getBoundingClientRect().height < 0.5",
            js_string(&flash)
        ),
        8_000,
    );
    assert!(!s.ax_of(&flash).ignored);

    s.open_page("/maud/blocks-table", View::small_phone().lang("en"));
    let cell = at("table-stacked-wide", "tbody tr:first-child td:nth-child(4)");
    assert_eq!(
        style_of(&s, &cell, Some("::before"), "content"),
        "\"Per day in €\""
    );
    assert_eq!(s.ax_of(&at("table-stacked-wide", "table")).role, "table");
    s.assert_no_overflow();
    s.open_page("/maud/blocks-table", View::desktop().lang("en"));
    assert_eq!(style_of(&s, &cell, Some("::before"), "content"), "none");
    s.assert_clean();
}

// ---- scripts/measure-layout.ps1 -OpenDetails ---------------------------------

/// Runs the layout check of the repo against `url` (no fixture: the page as it is), with
/// `-OpenDetails` or without; its exit code and its table.
fn measure_layout(url: &str, open_details: bool) -> (i32, String) {
    let script = aba_browser_tests::repo_root()
        .join("scripts")
        .join("measure-layout.ps1");
    let mut command = std::process::Command::new("pwsh");
    command
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-File")
        .arg(&script)
        .arg("-Url")
        .arg(url)
        .arg("-NoFixture")
        .arg("-Chrome")
        .arg(aba_browser_tests::chrome_path());
    if open_details {
        command.arg("-OpenDetails");
    }
    let out = command
        .stdin(std::process::Stdio::null())
        .output()
        .expect("pwsh runs the layout check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn measure_layout_opens_every_details_element_before_it_measures() {
    let s = Session::new();
    let url = s.url("/maud/blocks-measure?lang=en");
    // Closed, the disclosure hides what sticks out: the page passes.
    let (code, text) = measure_layout(&url, false);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("FAIL"), "{text}");
    // Opened, the 1600 px picture inside it sticks out at every width (five since 0.5.1: 360 too).
    // This runs on Linux as well since 0.5.1 (the script no longer needs taskkill.exe).
    let (code, text) = measure_layout(&url, true);
    assert_eq!(code, 1, "{text}");
    assert_eq!(text.matches("FAIL").count(), 5, "{text}");
    assert!(text.contains("img"), "the picture is named: {text}");
}
