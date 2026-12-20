//! 0.9.0: avatars, cards with a cover, the key and value list and a row's end icon, in headless
//! Chrome under the production CSP. The gallery pages (`/widgets/avatar-faces`, `cover-tiles`,
//! `key-value`, `row-end-icon`) and the maud page `/maud/v090-tiles` are clean in every view; the
//! small avatar sizes are 24 and 36 px with their letters inside; `loading=lazy` is written on
//! the pictures that ask for it and on no other; the stack overlaps its faces and counts the
//! rest in both languages; a card with a cover is square on top, two across at 320 px, one
//! link with a full name, with a calm frame for a broken picture and the app's tint behind the
//! cover; the key and value grid shows as many columns as fit; and the icon at the end of a row's
//! value is covered by the row's one link: a tap on it follows the row.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const DE: View = View::phone().lang("de");
const SMALL: View = View::small_phone().lang("en");
const WIDE: View = View::desktop().lang("en");

const FACES: &str = "/widgets/avatar-faces";
const COVERS: &str = "/widgets/cover-tiles";
const KEY_VALUE: &str = "/widgets/key-value";
const END_ICON: &str = "/widgets/row-end-icon";
const MAUD: &str = "/maud/v090-tiles";

/// The section of a state on the open page.
fn st(name: &str) -> String {
    format!("[data-state='{name}']")
}

/// `[x, y, width, height]` of the first element matching `selector`.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.x, r.y, r.width, r.height]; }})()",
        js_string(selector)
    ))
}

/// The `[x, y, width, height]` of every element matching `selector`.
fn rects(s: &Session, selector: &str) -> Vec<[f64; 4]> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); \
         return [r.x, r.y, r.width, r.height]; }})",
        js_string(selector)
    ))
}

/// A computed style property of the first element matching `selector`.
fn style(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property)
    ))
}

/// How many columns the elements form: the number of distinct left edges.
fn columns(boxes: &[[f64; 4]]) -> usize {
    let mut lefts: Vec<i64> = boxes.iter().map(|b| b[0].round() as i64).collect();
    lefts.sort_unstable();
    lefts.dedup();
    lefts.len()
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_pages_of_this_version_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [FACES, COVERS, KEY_VALUE, END_ICON] {
        s.check_page(page);
    }
    let mut views = View::all();
    views.push(SMALL);
    views.push(DE);
    for view in views {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "{MAUD} has no h1");
        s.screenshot(&format!("v090-tiles-maud-{}", view.slug()));
    }
}

// ---- avatars ----------------------------------------------------------------------------------

#[test]
fn the_small_avatars_are_24_and_36_px_and_their_letters_fit() {
    let mut s = Session::new();
    for (path, root) in [(FACES, true), (MAUD, false)] {
        if root {
            s.open(path, EN);
        } else {
            s.open_page(path, EN);
        }
        let sizes = st("avatar-small-sizes");
        let xs = rect(&s, &format!("{sizes} span.avatar.xsmall"));
        let compact = rect(&s, &format!("{sizes} span.avatar.compact"));
        assert_eq!((xs[2], xs[3]), (24.0, 24.0), "{path}");
        assert_eq!((compact[2], compact[3]), (36.0, 36.0), "{path}");
        let picture = rect(&s, &format!("{sizes} img.avatar.xsmall"));
        assert_eq!((picture[2], picture[3]), (24.0, 24.0), "{path}");
        let picture = rect(&s, &format!("{sizes} img.avatar.compact"));
        assert_eq!((picture[2], picture[3]), (36.0, 36.0), "{path}");
        // The two letters stay inside the circle: nothing is cut off.
        for class in ["xsmall", "compact"] {
            let fits: bool = s.eval(&format!(
                "(() => {{ const e = document.querySelector({}); \
                 return e.scrollWidth <= e.clientWidth && e.scrollHeight <= e.clientHeight; }})()",
                js_string(&format!("{sizes} span.avatar.{class}"))
            ));
            assert!(
                fits,
                "the initials of the {class} avatar are cut off on {path}"
            );
        }
        assert_eq!(s.text(&format!("{sizes} span.avatar.xsmall")), "KM");
        // The other sizes keep their pixels.
        let small = rect(&s, &format!("{sizes} span.avatar.small"));
        assert_eq!((small[2], small[3]), (28.0, 28.0));
        let medium = rect(
            &s,
            &format!("{sizes} span.avatar:not(.xsmall, .small, .compact)"),
        );
        assert_eq!((medium[2], medium[3]), (40.0, 40.0));
    }
}

#[test]
fn lazy_is_written_on_the_pictures_that_ask_for_it() {
    let mut s = Session::new();
    s.open(FACES, EN);
    let grid = st("avatar-lazy-grid");
    assert_eq!(
        s.count(&format!("{grid} .gallery-lazy-grid img.avatar")),
        24
    );
    assert_eq!(
        s.count(&format!(
            "{grid} .gallery-lazy-grid img.avatar[loading='lazy'][decoding='async']"
        )),
        24
    );
    // The last two avatars of the state: one lazy, one eager (no attribute written).
    let lazy = format!("{grid} > img.avatar.large[loading='lazy']");
    assert!(s.exists(&lazy), "the lazy avatar has no loading attribute");
    assert_eq!(s.attr(&lazy, "decoding").as_deref(), Some("async"));
    let eager = format!("{grid} > img.avatar.large:not([loading])");
    assert!(s.exists(&eager));
    assert_eq!(s.attr(&eager, "decoding"), None);
    // The browser accepts the value: a lazy image reports it, an eager one reports `auto`.
    let reported: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(i => i.loading)",
        js_string(&format!("{grid} > img.avatar.large"))
    ));
    assert_eq!(reported, ["lazy", "auto"]);
    // The twin writes the same.
    s.open_page(MAUD, EN);
    let sizes = st("avatar-small-sizes");
    assert_eq!(s.count(&format!("{sizes} img.avatar[loading='lazy']")), 1);
    assert_eq!(s.count(&format!("{sizes} img.avatar:not([loading])")), 1);
}

#[test]
fn the_stack_overlaps_its_faces_and_counts_the_rest_in_both_languages() {
    let mut s = Session::new();
    for (path, root) in [(FACES, true), (MAUD, false)] {
        if root {
            s.open(path, EN);
        } else {
            s.open_page(path, EN);
        }
        let stack = format!("{} .avatar-stack", st("avatar-stack"));
        let faces = rects(&s, &format!("{stack}:first-of-type > .avatar"));
        assert_eq!(faces.len(), 3, "two faces and the counter on {path}");
        // Each face lies over the one before it by about 8 px, never apart, never more than half.
        for pair in faces.windows(2) {
            let overlap = pair[0][0] + pair[0][2] - pair[1][0];
            assert!(
                (7.0..=9.0).contains(&overlap),
                "the faces overlap by {overlap} px on {path}"
            );
        }
        // All on one line, the same height.
        assert!(faces.iter().all(|f| f[1] == faces[0][1] && f[3] == 28.0));
        // The counter: text and name; the group has a name; the later face is on top.
        let counter = format!("{stack}:first-of-type > .avatar-more");
        assert_eq!(s.text(&counter), "+2");
        assert_eq!(s.attr(&counter, "aria-label").as_deref(), Some("2 more"));
        let on_top: String = s.eval(&format!(
            "(() => {{ const t = document.querySelector({}); t.scrollIntoView({{ block: 'center' }}); \
             const r = t.getBoundingClientRect(); \
             const e = document.elementFromPoint(r.left + 2, r.top + r.height / 2); \
             const a = e && e.closest('.avatar'); return a ? a.className : ''; }})()",
            js_string(&format!("{stack}:first-of-type > .avatar:nth-child(2)"))
        ));
        assert!(
            on_top.contains("small") && !on_top.contains("avatar-more"),
            "{on_top}"
        );
        s.assert_ax("group", "Anna, Ben and 2 more");
        // Without people left out there is no counter; the second stack has three faces.
        assert_eq!(
            s.count(&format!(
                "{} .avatar-stack:nth-of-type(2) > .avatar",
                st("avatar-stack")
            )),
            3
        );
        assert_eq!(
            s.count(&format!(
                "{} .avatar-stack:nth-of-type(2) .avatar-more",
                st("avatar-stack")
            )),
            0
        );
        // The ring between the faces is in the surface colour.
        let ring = style(
            &s,
            &format!("{stack}:first-of-type > .avatar:nth-child(2)"),
            "box-shadow",
        );
        assert!(ring.contains("0px 0px 0px 2px"), "{ring}");
    }
    s.open(FACES, DE);
    let counter = format!(
        "{} .avatar-stack:first-of-type > .avatar-more",
        st("avatar-stack")
    );
    assert_eq!(s.attr(&counter, "aria-label").as_deref(), Some("2 weitere"));
    s.open_page(MAUD, DE);
    assert_eq!(s.attr(&counter, "aria-label").as_deref(), Some("2 weitere"));
}

#[test]
fn a_stack_in_a_rows_lead_sits_beside_the_title() {
    let mut s = Session::new();
    s.open(FACES, EN);
    let row = format!("{} li.row", st("avatar-stack-in-a-row"));
    let lead = rect(&s, &format!("{row} .row-lead"));
    let title = rect(&s, &format!("{row} .row-title"));
    assert!(
        lead[0] + lead[2] <= title[0] + 0.5,
        "the stack ends before the title"
    );
    assert!(lead[3] >= 36.0, "the stack is a face high");
    s.assert_clean();
}

// ---- cards with a cover -----------------------------------------------------------------------

#[test]
fn cards_with_a_cover_are_two_across_a_phone_and_square_on_top() {
    let mut s = Session::new();
    s.open(COVERS, SMALL);
    let tiles = rects(&s, &format!("{} .tiles.covers a.tile", st("cover-tiles")));
    assert_eq!(tiles.len(), 4);
    assert_eq!(columns(&tiles), 2, "two cards across at 320 px: {tiles:?}");
    assert_eq!(tiles[0][1], tiles[1][1], "the first two share a row");
    assert!(tiles[2][1] > tiles[0][1], "the third is on the next row");
    // The cover is a square the card's width, edge to edge.
    for cover in rects(&s, &format!("{} .tile-cover", st("cover-tiles"))) {
        assert!(
            (cover[2] - cover[3]).abs() <= 1.0,
            "the cover is square: {cover:?}"
        );
    }
    let (card, cover) = (
        tiles[0],
        rect(&s, &format!("{} .tile-cover", st("cover-tiles"))),
    );
    assert!(
        (card[2] - cover[2]).abs() <= 2.0,
        "the cover is as wide as its card"
    );
    // At 1280 px the grid shows more columns.
    s.open(COVERS, WIDE);
    let wide = rects(&s, &format!("{} .tiles.covers a.tile", st("cover-tiles")));
    assert_eq!(wide.len(), 4);
    assert!(
        columns(&wide) >= 4,
        "four cards across at 1280 px: {wide:?}"
    );
}

#[test]
fn a_card_is_one_link_named_by_its_title_and_reached_by_the_keyboard() {
    let mut s = Session::new();
    s.open(COVERS, EN);
    let state = st("cover-tiles");
    assert_eq!(s.count(&format!("{state} a.tile")), 4);
    // The cover's avatar is decorative, so the name has the words once.
    let first = format!("{state} li:first-child a.tile");
    let name: String = s.eval(&format!(
        "document.querySelector({}).textContent",
        js_string(&first)
    ));
    assert!(
        name.contains("Mira") && name.contains("Ranger of the north road"),
        "{name}"
    );
    assert!(
        !s.exists(&format!("{first} .tile-cover [role='img']")),
        "the cover has no name of its own"
    );
    s.focus(&first);
    assert_eq!(s.focused().tag, "a");
    let focus = style(&s, &first, "outline-style");
    assert_ne!(focus, "none", "a focused card shows its ring");
    // Enter follows it.
    s.press("Enter");
    let hash: String = s.eval("location.hash");
    assert_eq!(hash, "#mira");
}

#[test]
fn six_badges_wrap_inside_the_card_and_a_long_title_wraps_too() {
    let mut s = Session::new();
    s.open(COVERS, SMALL);
    let state = st("cover-tiles");
    let badges = format!("{state} li:first-child .tile-badges .badge");
    assert_eq!(s.count(&badges), 6);
    let card = rect(&s, &format!("{state} li:first-child a.tile"));
    for badge in rects(&s, &badges) {
        assert!(
            badge[0] >= card[0] - 0.5 && badge[0] + badge[2] <= card[0] + card[2] + 0.5,
            "a badge sticks out of its card: {badge:?} in {card:?}"
        );
    }
    let overflow: bool = s.eval(&format!(
        "[...document.querySelectorAll({})].some(t => t.scrollWidth > t.clientWidth + 1)",
        js_string(&format!("{state} a.tile"))
    ));
    assert!(!overflow, "a card holds its own text");
    assert!(s.broken_words(&format!("{state} .tile-name")).is_empty());
    // The tiles of a row are equally high.
    let tiles = rects(&s, &format!("{state} li a.tile"));
    assert_eq!(tiles[0][3], tiles[1][3], "a row of cards is one height");
}

#[test]
fn a_broken_picture_leaves_a_calm_frame_and_the_tint_shows_behind_the_cover() {
    let mut s = Session::new();
    s.open(COVERS, EN);
    let state = st("cover-tiles");
    let broken = format!("{state} li:nth-child(3) .tile-cover");
    s.wait_for(&format!("{broken} .img-fallback"), 5_000);
    let frame = rect(&s, &format!("{broken} .img-fallback"));
    let cover = rect(&s, &broken);
    assert!(
        (frame[2] - cover[2]).abs() <= 1.0 && (frame[3] - cover[3]).abs() <= 1.0,
        "the fallback fills the cover: {frame:?} in {cover:?}"
    );
    assert_eq!(s.count(&format!("{broken} img")), 0);
    // The tint is the app's colour, set by script (CSSOM), behind the second card's cover.
    let tinted = style(
        &s,
        &format!("{state} li:nth-child(2) .tile-cover"),
        "background-color",
    );
    assert_eq!(tinted, "rgb(122, 62, 157)");
    let plain = style(
        &s,
        &format!("{state} li:first-child .tile-cover"),
        "background-color",
    );
    assert_ne!(plain, "rgb(122, 62, 157)");
    s.assert_clean();
}

#[test]
fn the_maud_cards_look_like_the_leptos_cards() {
    let mut s = Session::new();
    s.open(COVERS, SMALL);
    let leptos = rects(&s, &format!("{} .tiles.covers a.tile", st("cover-tiles")));
    let leptos_cover = rect(
        &s,
        &format!("{} li:first-child .tile-cover", st("cover-tiles")),
    );
    s.open_page(MAUD, SMALL);
    let maud = rects(&s, &format!("{} .tiles.covers a.tile", st("cover-tiles")));
    let maud_cover = rect(
        &s,
        &format!("{} li:first-child .tile-cover", st("cover-tiles")),
    );
    // The gallery's frames differ in width from the maud shell's, so the cards' widths differ;
    // the layout is the same: as many columns, a square cover as wide as the card.
    assert_eq!(columns(&maud), columns(&leptos));
    assert_eq!(columns(&maud), 2);
    for (card, cover) in [(maud[0], maud_cover), (leptos[0], leptos_cover)] {
        assert!(
            (cover[2] - cover[3]).abs() <= 1.0,
            "a square cover: {cover:?}"
        );
        assert!(
            (cover[2] - card[2]).abs() <= 2.0,
            "as wide as its card: {cover:?} {card:?}"
        );
    }
}

// ---- key and value ----------------------------------------------------------------------------

#[test]
fn the_pairs_form_as_many_columns_as_fit() {
    let mut s = Session::new();
    for (path, root) in [(KEY_VALUE, true), (MAUD, false)] {
        let open = |s: &mut Session, view: View| {
            if root {
                s.open(path, view);
            } else {
                s.open_page(path, view);
            }
        };
        // One column at a phone, whatever the grid asks for.
        open(&mut s, SMALL);
        for state in ["key-value-one", "key-value-columns-3"] {
            let pairs = rects(&s, &format!("{} dl.kv > div", st(state)));
            assert_eq!(columns(&pairs), 1, "{state} at 320 px on {path}");
        }
        // At 1280 px three columns of 12 rem or more, the first row of three side by side.
        open(&mut s, WIDE);
        let one = rects(&s, &format!("{} dl.kv > div", st("key-value-one")));
        assert_eq!(columns(&one), 1);
        let three = rects(
            &s,
            &format!("{} dl.kv.cols-3 > div", st("key-value-columns-3")),
        );
        assert_eq!(columns(&three), 3, "{path}: {three:?}");
        assert_eq!(three[0][1], three[1][1]);
        assert_eq!(three[1][1], three[2][1]);
        assert!(
            three.iter().all(|p| p[2] >= 12.0 * 16.0 - 1.0),
            "a pair keeps 12 rem: {three:?}"
        );
        // The 12 rem minimum: a pair never shrinks below it, the grid never overflows.
        s.assert_no_overflow();
        // The pairs keep the kit's own look: the label muted, the value bold and on the right.
        let first = format!("{} dl.kv > div:first-child", st("key-value-one"));
        assert_eq!(style(&s, &format!("{first} dd"), "font-weight"), "600");
        assert_eq!(style(&s, &format!("{first} dd"), "text-align"), "right");
        assert_ne!(
            style(&s, &format!("{first} dt"), "color"),
            style(&s, &format!("{first} dd"), "color"),
            "the label is the quieter colour"
        );
    }
}

#[test]
fn a_grid_of_pairs_keeps_a_line_under_every_pair_and_two_columns_fit_a_card() {
    let mut s = Session::new();
    s.open(KEY_VALUE, WIDE);
    let last = format!(
        "{} dl.kv.cols-3 > div:last-child",
        st("key-value-columns-3")
    );
    assert_eq!(style(&s, &last, "border-bottom-width"), "1px");
    let plain_last = format!(
        "{} dl.kv:not([class*='cols']) > div:last-child",
        st("key-value-one")
    );
    assert_eq!(style(&s, &plain_last, "border-bottom-width"), "0px");
    let card = rect(&s, &format!("{} section.card", st("key-value-in-a-card")));
    let pairs = rects(
        &s,
        &format!("{} dl.kv.cols-2 > div", st("key-value-in-a-card")),
    );
    assert_eq!(columns(&pairs), 2);
    assert!(pairs.iter().all(|p| p[0] + p[2] <= card[0] + card[2] + 0.5));
    // The word list reads as pairs: dt and dd in a dl.
    let ax = s.ax_of(&format!("{} dl.kv.cols-2", st("key-value-in-a-card")));
    assert_eq!(ax.role, "DescriptionList");
}

// ---- a row's end icon -------------------------------------------------------------------------

/// The topmost element at the middle of `selector`, as `tag.class` of its closest `a.row-main`
/// or `button.row-main`, or its own tag when there is none.
fn topmost_at(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "(() => {{ const t = document.querySelector({}); t.scrollIntoView({{ block: 'center' }}); \
         const r = t.getBoundingClientRect(); \
         const e = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); \
         const c = e && e.closest('a.row-main, button.row-main'); \
         return c ? c.tagName.toLowerCase() + '.' + c.className : (e ? e.tagName.toLowerCase() : ''); }})()",
        js_string(selector)
    ))
}

#[test]
fn the_icon_at_the_end_of_a_value_is_covered_by_the_rows_link_and_a_tap_follows_it() {
    let mut s = Session::new();
    for (path, root) in [(END_ICON, true), (MAUD, false)] {
        if root {
            s.open(path, EN);
        } else {
            s.open_page(path, EN);
        }
        let state = st("row-end-icon");
        let icon = format!("{state} li.row:first-child .row-value > svg.icon");
        assert!(s.exists(&icon), "{path}");
        assert_eq!(
            topmost_at(&s, &icon),
            "a.row-main",
            "the icon takes no tap on {path}"
        );
        // The row is one target at least 44 px high, and the icon stands inside the row's edge.
        let row = rect(&s, &format!("{state} li.row:first-child"));
        let at = rect(&s, &icon);
        assert!(row[3] >= 44.0);
        assert!(at[0] + at[2] <= row[0] + row[2] + 0.5 && at[0] >= row[0]);
        // The value's text comes before the icon, centred on it.
        let value = format!("{state} li.row:nth-child(2) .row-value");
        let text_box = rect(&s, &value);
        let icon_box = rect(&s, &format!("{value} > svg.icon"));
        assert!(icon_box[0] + icon_box[2] <= text_box[0] + text_box[2] + 0.5);
        assert!((icon_box[1] + icon_box[3] / 2.0 - (text_box[1] + text_box[3] / 2.0)).abs() <= 1.5);
        assert!(s.text(&value).starts_with("3 g"), "{}", s.text(&value));
        // A screen reader hears the words after the value; the icon itself is decoration.
        assert!(
            s.text(&format!("{state} li.row:first-child .row-value .sr-only"))
                .contains("Liked")
        );
        assert_eq!(s.attr(&icon, "aria-hidden").as_deref(), Some("true"));
        // A click in the middle of the row follows its link (the hit-test above proved that the
        // icon is covered by that link).
        s.click(&format!("{state} li.row:first-child a.row-main"));
        let hash: String = s.eval("location.hash");
        assert_eq!(hash, "#tomato", "{path}");
        // The long row wraps and stays inside the window.
        s.assert_no_overflow();
    }
}

#[test]
fn a_row_with_an_end_icon_fits_a_small_phone() {
    let mut s = Session::new();
    s.open(END_ICON, SMALL);
    let state = st("row-end-icon");
    let rows = rects(&s, &format!("{state} li.row"));
    assert_eq!(rows.len(), 4);
    let long = rects(&s, &format!("{state} li.row:last-child .row-title"));
    assert!(long[0][3] > 30.0, "the long title wraps onto more lines");
    s.assert_no_overflow();
    s.assert_clean();
    // The tone's bar and the icon both show: the row is tinted, the icon is still its own mark.
    assert_eq!(
        s.count(&format!("{state} li.row.tone-ok .row-value svg.icon")),
        1
    );
}
