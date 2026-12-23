//! 0.11.0: a block inside a row's target, the line under a disclosure's title (and the focus when
//! the app closes it), a Stat that is a link or a button, a card without a cover, the colour key
//! and two fields side by side. The gallery page `/widgets/rows-tiles` and the maud page
//! `/maud/v0110-rows`, in headless Chrome under the production CSP.

use aba_browser_tests::{Session, View, js_string};

const SMALL: View = View::small_phone().lang("en");
const WIDE: View = View::desktop().lang("en");

const PAGE: &str = "/widgets/rows-tiles";
const MAUD: &str = "/maud/v0110-rows";

/// Opens `page`: the gallery page (ready when the app has mounted) or the maud one.
fn show(s: &mut Session, page: &str, view: View) {
    if page == PAGE {
        s.open(page, view);
    } else {
        s.open_page(page, view);
    }
}

/// The state `name` of the page and `rest` inside it.
fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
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

/// The middle of the first element at `selector`, scrolled to the middle of the window.
fn middle_in_view(s: &Session, selector: &str) -> (f64, f64) {
    let _: bool = s.eval(&format!(
        "(() => {{ document.querySelector({}).scrollIntoView({{ block: 'center' }}); return true; }})()",
        js_string(selector)
    ));
    let (l, t, w, h) = rect(s, selector);
    (l + w / 2.0, t + h / 2.0)
}

/// What is topmost in the middle of `selector`, as the closest `a` or `button` ("tag.class"), or
/// "" when none.
fn hit(s: &Session, selector: &str) -> String {
    let (x, y) = middle_in_view(s, selector);
    s.eval(&format!(
        "(() => {{ const e = document.elementFromPoint({x}, {y}); \
         const c = e && e.closest('a, button'); \
         return c ? c.tagName.toLowerCase() + '.' + c.className : ''; }})()"
    ))
}

/// A mouse click where the middle of `selector` is, whatever lies on top there.
fn click_there(s: &Session, selector: &str) {
    let at = middle_in_view(s, selector);
    s.move_mouse(at.0, at.1);
    s.mouse_button("left", at, true);
    s.mouse_button("left", at, false);
}

/// A computed style property of the first element at `selector`.
fn style_of(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property),
    ))
}

/// A script's click: the focus stays where it is.
fn script_click(s: &Session, selector: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ document.querySelector({}).click(); return true; }})()",
        js_string(selector)
    ));
}

/// Whether the focus is on the first element at `selector`.
fn has_focus(s: &Session, selector: &str) -> bool {
    s.eval(&format!(
        "document.activeElement === document.querySelector({})",
        js_string(selector)
    ))
}

#[test]
fn both_pages_are_clean_and_nothing_bursts_a_small_screen() {
    let mut s = Session::new();
    let mut views = View::all();
    views.push(SMALL);
    views.push(WIDE);
    for view in views {
        for page in [PAGE, MAUD] {
            show(&mut s, page, view);
            s.assert_clean();
            s.assert_no_overflow();
        }
        s.open(PAGE, view);
        s.screenshot(&format!("rows-{}", view.slug()));
    }
    s.open_page(MAUD, SMALL);
    s.screenshot("rows-maud-320");
}

#[test]
fn a_rows_block_is_part_of_the_whole_row_target() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        show(&mut s, page, SMALL);
        let row = at("row-body", "li.row:first-child");
        let main = format!("{row} > a.row-main");
        assert_eq!(s.count(&format!("{main} > .row-body")), 1, "{page}");
        // Between the title and the second line, in the picture's text column.
        let (title_l, title_t, _, title_h) = rect(&s, &format!("{main} > .row-title"));
        let (body_l, body_t, body_w, body_h) = rect(&s, &format!("{main} > .row-body"));
        let (_, meta_t, _, _) = rect(&s, &format!("{main} > .row-meta"));
        let (lead_l, _, lead_w, _) = rect(&s, &format!("{main} > .row-lead"));
        assert!(
            body_t >= title_t + title_h - 1.0,
            "{page}: {body_t} {title_t}+{title_h}"
        );
        assert!(
            meta_t >= body_t + body_h - 1.0,
            "{page}: {meta_t} {body_t}+{body_h}"
        );
        assert!((body_l - title_l).abs() < 1.0, "{page}: {body_l} {title_l}");
        assert!(body_l >= lead_l + lead_w, "{page}");
        assert!(body_w >= 100.0, "{page}: the bars are {body_w} px wide");
        // Two bars, spaced, and a tap on either follows the row.
        let bars = format!("{main} .progress-row");
        assert_eq!(s.count(&bars), 2, "{page}");
        let (_, first_t, _, first_h) = rect(&s, &format!("{bars}:first-child"));
        let (_, second_t, _, _) = rect(&s, &format!("{bars}:last-child"));
        assert!(second_t - (first_t + first_h) >= 4.0, "{page}: no gap");
        for bar in [
            format!("{bars}:first-child progress"),
            format!("{bars}:last-child progress"),
        ] {
            assert_eq!(hit(&s, &bar), "a.row-main", "{page}: {bar}");
        }
        click_there(&s, &format!("{bars}:last-child progress"));
        s.wait_until("location.hash === '#goal-1'", 2000);
        s.assert_clean();
    }
    // A row that is a button takes it too.
    s.open(PAGE, SMALL);
    let bar = at(
        "row-body",
        "li.row:nth-child(3) button.row-main .row-body progress",
    );
    assert_eq!(hit(&s, &bar), "button.row-main");
    click_there(&s, &bar);
    s.wait_until(
        "document.querySelector('#row-opened').textContent === '1'",
        2000,
    );
}

#[test]
fn a_whole_row_target_is_described_by_its_value() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        show(&mut s, page, SMALL);
        let goal = s.ax_of(&at("row-body", "li.row:first-child a.row-main"));
        assert_eq!(goal.description, "40 %", "{page}");
        assert!(goal.name.starts_with("Read more"), "{page}: {}", goal.name);
        let bench = s.ax_of(&at("row-described", "li.row:nth-child(1) a.row-main"));
        assert_eq!(bench.description, "60 kg", "{page}");
        let tomato = s.ax_of(&at("row-described", "li.row:nth-child(2) a.row-main"));
        assert_eq!(tomato.description, "Liked", "{page}");
        // A row that leads nowhere keeps its value as plain text beside it.
        assert_eq!(s.count(&at("row-described", "li.row:nth-child(3) [id]")), 0);
    }
    s.open(PAGE, SMALL);
    let button = s.ax_of(&at("row-body", "li.row:nth-child(3) button.row-main"));
    assert_eq!(button.description, "3");
}

#[test]
fn a_disclosures_line_shows_closed_and_open_and_wraps() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        show(&mut s, page, SMALL);
        let first = at("disclosure-line", "details:nth-of-type(1)");
        let summary = format!("{first} > summary");
        let line = format!("{summary} > .disclosure-line");
        let (_, title_t, _, title_h) = rect(&s, &format!("{summary} > h3"));
        let (line_l, line_t, line_w, line_h) = rect(&s, &line);
        let (sum_l, _, sum_w, sum_h) = rect(&s, &summary);
        assert!(line_h > 0.0, "{page}: the line shows while closed");
        assert!(
            line_t >= title_t + title_h - 1.0,
            "{page}: the line is under the title"
        );
        assert!(sum_h >= 44.0, "{page}");
        // The chevron keeps its room at the end.
        assert!(sum_l + sum_w - (line_l + line_w) >= 30.0, "{page}");
        let ax = s.ax_of(&summary);
        let title = ax
            .name
            .find("Nutrients")
            .unwrap_or_else(|| panic!("{}", ax.name));
        let said = ax
            .name
            .find("2 too little")
            .unwrap_or_else(|| panic!("{}", ax.name));
        assert!(title < said, "{page}: {}", ax.name);
        // The heading holds the title alone.
        assert_eq!(
            s.ax_of(&format!("{summary} > h3")).name,
            "Nutrients",
            "{page}"
        );
        // The keyboard toggles as before, and the line stays.
        s.focus(&summary);
        s.press("Enter");
        s.wait_until(
            &format!("document.querySelector({}).open", js_string(&first)),
            2000,
        );
        assert!(rect(&s, &line).3 > 0.0, "{page}: the line shows while open");
        // A long one wraps onto more lines inside the box.
        let long = at("disclosure-line", "details:nth-of-type(2) .disclosure-line");
        let (_, _, _, long_h) = rect(&s, &long);
        assert!(
            long_h >= 2.0 * line_h - 1.0,
            "{page}: {long_h} against {line_h}"
        );
        s.assert_no_overflow();
        s.screenshot(&format!(
            "disclosure-line-{}",
            if page == PAGE { "leptos" } else { "maud" }
        ));
    }
    // It follows its signal; an empty one is gone.
    s.open(PAGE, SMALL);
    let line = at("disclosure-line", "details:nth-of-type(1) .disclosure-line");
    s.click("#new-line");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === 'All fine'",
            js_string(&line)
        ),
        2000,
    );
    s.click("#no-line");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&line)),
        2000,
    );
}

#[test]
fn closing_a_disclosure_from_the_app_keeps_the_focus() {
    let mut s = Session::new();
    s.open(PAGE, SMALL);
    let details = at("disclosure-bind", "details");
    let summary = format!("{details} > summary");
    // The browser tells of a changed `details` a moment later (`toggle`); only then does the app
    // know that a press opened it, and what the app does before that is overtaken. So each wait is
    // for the event (heard after the widget's own listener), not for the attribute.
    let _: bool = s.eval(&format!(
        "(() => {{ const d = document.querySelector({}); window.__said = d.open; \
         d.addEventListener('toggle', () => {{ window.__said = d.open; }}); return true; }})()",
        js_string(&details)
    ));
    let is = format!("document.querySelector({}).open", js_string(&details));
    let open = format!("window.__said && {is}");
    let shut = format!("!window.__said && !{is}");

    // "Save" inside closes it: the focus goes to the summary, not to the page.
    s.click(&summary);
    s.wait_until(&open, 2000);
    s.focus("#save");
    s.press("Enter");
    s.wait_until(&shut, 2000);
    s.sleep_ms(200);
    assert!(has_focus(&s, &summary), "the focus is on {:?}", s.focused());

    // The app closes it while the person types in it.
    s.press("Enter");
    s.wait_until(&open, 2000);
    let input = format!("{details} input");
    s.focus(&input);
    script_click(&s, "#toggle-outside");
    s.wait_until(&shut, 2000);
    s.sleep_ms(200);
    assert!(has_focus(&s, &summary), "the focus is on {:?}", s.focused());

    // Focus elsewhere stays where it is.
    s.focus("#toggle-outside");
    s.press("Enter");
    s.wait_until(&open, 2000);
    s.press("Enter");
    s.wait_until(&shut, 2000);
    s.sleep_ms(200);
    assert!(has_focus(&s, "#toggle-outside"), "{:?}", s.focused());
    s.assert_clean();
}

#[test]
fn a_stat_with_a_target_is_one_link_or_button_with_a_ring() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        show(&mut s, page, SMALL);
        let link = at("stat-targets", "a.stat");
        assert!(rect(&s, &link).3 >= 44.0, "{page}");
        let ax = s.ax_of(&link);
        assert_eq!(ax.role, "link", "{page}");
        for part in ["Waiting for you", "3", "since Monday"] {
            assert!(ax.name.contains(part), "{page}: {}", ax.name);
        }
        // The whole tile is the target.
        assert_eq!(hit(&s, &format!("{link} .stat-label")), "a.stat", "{page}");
        // A keyboard focus has a ring.
        s.focus("body");
        for _ in 0..80 {
            s.press("Tab");
            if has_focus(&s, &link) {
                break;
            }
        }
        assert!(has_focus(&s, &link), "{page}: Tab never reached the tile");
        assert_eq!(style_of(&s, &link, "outline-style"), "solid", "{page}");
        assert_eq!(style_of(&s, &link, "outline-width"), "3px", "{page}");
    }
    s.open(PAGE, SMALL);
    let button = at("stat-targets", "button.stat");
    assert!(rect(&s, &button).3 >= 44.0);
    assert_eq!(s.ax_of(&button).role, "button");
    s.click(&button);
    s.wait_until(
        "document.querySelector('#stat-clicked').textContent === '1'",
        2000,
    );
    s.press(" ");
    s.wait_until(
        "document.querySelector('#stat-clicked').textContent === '2'",
        2000,
    );
    // A new address keeps the tile and the focus on it.
    let open = at("stat-targets", "a.stat[href='#open-1']");
    s.focus(&open);
    script_click(&s, "#next-filter");
    s.wait_until(
        "document.activeElement.getAttribute('href') === '#open-2'",
        2000,
    );
    // A tile without a target is as before.
    assert_eq!(s.count(&at("stat-targets", "div.stat > p.stat-value")), 1);
    s.assert_clean();
}

#[test]
fn a_card_is_one_link_named_by_its_name() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        show(&mut s, page, SMALL);
        let card = at("tile-cards", "li:first-child > a.tile.detailed");
        assert_eq!(s.count(&at("tile-cards", "a")), 2, "{page}");
        assert_eq!(s.count(&format!("{card} a, {card} button")), 0, "{page}");
        let ax = s.ax_of(&card);
        assert_eq!(
            (ax.role.as_str(), ax.name.as_str()),
            ("link", "Water, H2O"),
            "{page}"
        );
        for part in ["12 cards", "Learned", "Boils at 100 degrees."] {
            assert!(ax.description.contains(part), "{page}: {}", ax.description);
        }
        for part in [".tile-name", ".badge", ".tile-more p:last-child"] {
            assert_eq!(
                hit(&s, &format!("{card} {part}")),
                "a.tile detailed",
                "{page}: {part}"
            );
        }
        let heading = s.ax_of(&format!("{card} h3"));
        assert_eq!(
            (heading.role.as_str(), heading.name.as_str()),
            ("heading", "Water, H2O")
        );
        assert_eq!(heading.prop("level"), "3", "{page}");
        // The name is drawn with its markup.
        assert_eq!(s.count(&format!("{card} h3 sub")), 1, "{page}");
        // One column on a small phone, a long name stays inside.
        let (l1, t1, w1, h1) = rect(&s, &card);
        let (l2, t2, ..) = rect(&s, &at("tile-cards", "li:nth-child(2) > a.tile"));
        assert!(
            (l1 - l2).abs() < 1.0 && t2 >= t1 + h1,
            "{page}: not one column"
        );
        assert!(w1 <= 320.0, "{page}");
        s.assert_no_overflow();

        show(&mut s, page, WIDE);
        let (_, t1, w1, _) = rect(&s, &card);
        let (_, t2, ..) = rect(&s, &at("tile-cards", "li:nth-child(2) > a.tile"));
        assert!(w1 >= 240.0, "{page}: {w1}");
        assert!((t1 - t2).abs() < 1.0, "{page}: side by side");
    }
}

#[test]
fn a_colour_keys_shapes_differ_without_colour() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        show(&mut s, page, SMALL);
        let mark = |n: u32| at("color-key", &format!("li:nth-child({n}) .key-mark"));
        for forced in [false, true] {
            s.forced_colors(forced);
            let shape = |n: u32| {
                (
                    style_of(&s, &mark(n), "border-top-style"),
                    style_of(&s, &mark(n), "border-top-width"),
                    style_of(&s, &mark(n), "border-left-width"),
                )
            };
            assert_eq!(
                shape(1),
                ("solid".into(), "7px".into(), "11px".into()),
                "{page}"
            );
            assert_eq!(
                shape(2),
                ("dashed".into(), "4px".into(), "0px".into()),
                "{page}"
            );
            assert_eq!(
                shape(3),
                ("solid".into(), "2px".into(), "2px".into()),
                "{page}"
            );
            for n in 1..=6 {
                let (_, _, w, h) = rect(&s, &mark(n));
                assert!(w >= 20.0 && h >= 4.0, "{page}: swatch {n} is {w} x {h}");
                assert_ne!(
                    style_of(&s, &mark(n), "border-top-color"),
                    "rgba(0, 0, 0, 0)",
                    "{page}"
                );
            }
            s.screenshot(&format!(
                "color-key-{}{}",
                if page == PAGE { "leptos" } else { "maud" },
                if forced { "-forced" } else { "" }
            ));
        }
        s.forced_colors(false);
        // The swatches take their series' and tones' colours.
        let colour = |n: u32| style_of(&s, &mark(n), "border-top-color");
        assert_ne!(colour(1), colour(2), "{page}");
        assert_ne!(colour(3), colour(4), "{page}");
        assert_eq!(
            s.attr(&mark(1), "aria-hidden").as_deref(),
            Some("true"),
            "{page}"
        );
    }
}

#[test]
fn two_fields_stack_on_a_phone_and_stand_side_by_side_when_wide() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        let field = |n: u32| at("field-pair", &format!(".field-pair > :nth-child({n})"));
        show(&mut s, page, SMALL);
        let (l1, t1, _, h1) = rect(&s, &field(1));
        let (l2, t2, ..) = rect(&s, &field(2));
        assert!(
            (l1 - l2).abs() < 1.0 && t2 >= t1 + h1 + 8.0,
            "{page}: not stacked"
        );
        s.assert_no_overflow();
        // The pair is spaced as a field in the stack.
        let (_, above_t, _, above_h) = rect(&s, &at("field-pair", ".fields > :first-child"));
        let (_, pair_t, _, pair_h) = rect(&s, &at("field-pair", ".field-pair"));
        let (_, below_t, ..) = rect(&s, &at("field-pair", ".fields > :last-child"));
        let gap = pair_t - (above_t + above_h);
        assert!((gap - 12.0).abs() < 1.0, "{page}: {gap} above the pair");
        let gap = below_t - (pair_t + pair_h);
        assert!((gap - 12.0).abs() < 1.0, "{page}: {gap} below the pair");
        // A help line ends the pair as it ends a field: no more room under it.
        let (_, hint_t, _, hint_h) = rect(&s, &at("field-pair", ".field-pair .hint"));
        let gap = below_t - (hint_t + hint_h);
        assert!(
            (gap - 12.0).abs() < 1.5,
            "{page}: {gap} under the help line"
        );

        show(&mut s, page, WIDE);
        let (l1, t1, w1, _) = rect(&s, &field(1));
        let (l2, t2, ..) = rect(&s, &field(2));
        assert!((t1 - t2).abs() < 1.0, "{page}: not side by side");
        assert!(l2 >= l1 + w1 + 8.0, "{page}");
    }
}

#[test]
fn solid_series_swatches_differ_in_forced_colours() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        show(&mut s, page, SMALL);
        s.forced_colors(true);
        let mark = at("color-key", "li:nth-child(1) .key-mark");
        let images: Vec<String> = s.eval(&format!(
            "(() => {{ const m = document.querySelector({}); \
             return [1, 2, 3, 4, 5, 6, 7, 8].map(n => {{ \
               m.className = 'key-mark s-' + n + ' solid'; \
               const c = getComputedStyle(m); \
               return c.backgroundImage + ' ' + c.borderTopWidth; }}); }})()",
            js_string(&mark)
        ));
        for (i, one) in images.iter().enumerate() {
            assert!(
                !images[i + 1..].contains(one),
                "{page}: two series look alike: {images:?}"
            );
        }
        s.forced_colors(false);
    }
}
