//! `widest_of` on badges and buttons and the QR code of a fixed size, in headless Chrome under the
//! production CSP (`/widgets/kept-size` and the maud twins on `/maud/v0120-words`): the word changes,
//! the button turns busy, the code is made anew, and nothing on the page moves.

use aba_browser_tests::{Session, View, js_string};

const PAGE: &str = "/widgets/kept-size";
const MAUD: &str = "/maud/v0120-words";

fn at(state: &str, rest: &str) -> String {
    format!("[data-state='{state}'] {rest}")
}

/// Clicks from a script: nothing scrolls and the focus stays where it is.
fn press(s: &Session, id: &str) {
    let _: bool = s.eval(&format!("(document.querySelector('#{id}').click(), true)"));
}

/// The boxes (page coordinates, a tenth of a px) of everything `selector` finds.
fn boxes(selector: &str) -> String {
    format!(
        "JSON.stringify([...document.querySelectorAll({})].map(e => {{ \
         const r = e.getBoundingClientRect(); \
         return [r.left + scrollX, r.top + scrollY, r.width, r.height].map(n => Math.round(n * 10)); }}))",
        js_string(selector)
    )
}

/// Reads the boxes of each selector at every frame until [`layouts`] is asked.
fn watch(s: &Session, selectors: &[String]) {
    let reads: Vec<String> = selectors.iter().map(|sel| boxes(sel)).collect();
    let _: bool = s.eval(&format!(
        "(() => {{ const w = window.__watch = {{ on: true, seen: [], reads: 0 }}; \
         const list = [{}]; list.forEach(() => w.seen.push(new Set())); \
         const read = () => {{ if (!w.on) return; w.reads++; \
           list.forEach((f, i) => w.seen[i].add(f())); requestAnimationFrame(read); }}; \
         read(); return true; }})()",
        reads
            .iter()
            .map(|r| format!("() => {r}"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
}

/// How many different layouts each selector of [`watch`] had; the watching ends.
fn layouts(s: &Session) -> Vec<usize> {
    s.eval("(() => { const w = window.__watch; w.on = false; return w.seen.map(x => x.size); })()")
}

/// Turns through every word twice, busy and back, while the watch runs.
fn play(s: &Session) {
    for _ in 0..2 {
        for _ in 0..3 {
            press(s, "next");
            s.sleep_ms(80);
        }
        press(s, "busy");
        s.sleep_ms(80);
        for _ in 0..3 {
            press(s, "next");
            s.sleep_ms(80);
        }
        press(s, "busy");
        s.sleep_ms(80);
    }
}

/// The rows with the prop, and what stands after them.
fn kept_parts() -> Vec<String> {
    vec![
        at("words", "[data-row=badge] > *"),
        at("words", "[data-row=icon] > *"),
        at("words", "[data-row=no-icon] > *"),
        at("words", "[data-row=huge] > *"),
        "#after-words".to_string(),
    ]
}

#[test]
fn the_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-words-{}", view.slug()));
    }
}

#[test]
fn the_kept_words_follow_another_language() {
    let mut s = Session::new();
    s.open(PAGE, View::new(1280).lang("en"));
    let listed = || -> Vec<String> {
        s.eval(
            "[...document.querySelectorAll(\"[data-row=language] .kept-size\")].map(e => e.textContent)",
        )
    };
    assert_eq!(listed(), ["Copy", "Copied", "Copy", "Copied"]);
    press(&s, "language");
    s.wait_until(
        "document.querySelector('[data-row=language] .kept-size').textContent === 'In die Ablage kopieren'",
        2000,
    );
    assert_eq!(listed().len(), 4);
    // And the new room is kept from the start.
    watch(&s, &[at("language", "[data-row=language] > *")]);
    for _ in 0..4 {
        press(&s, "next");
        s.sleep_ms(80);
    }
    assert_eq!(layouts(&s), [1]);
    s.assert_clean();
}

#[test]
fn a_new_word_and_a_busy_button_move_nothing() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::new(1280).lang("en")] {
        for legible in [false, true] {
            s.open(PAGE, view);
            if legible {
                let _: bool = s.eval("(document.documentElement.classList.add('legible'), true)");
            }
            watch(&s, &kept_parts());
            play(&s);
            assert_eq!(
                layouts(&s),
                [1, 1, 1, 1, 1],
                "at {} px, legible: {legible}",
                view.width
            );
            // The words did change.
            press(&s, "next");
            s.sleep_ms(50);
            assert_eq!(s.text("#copy .kept-now"), "Copied");
            press(&s, "next");
            s.sleep_ms(50);
            assert_eq!(s.text("#copy .kept-now"), "Copy");
            s.assert_no_overflow();
            s.assert_clean();
        }
        s.screenshot(&format!("kept-size-{}", view.width));
    }
    // The long label wraps on a phone, and the button keeps both lines for the short one too.
    s.open(PAGE, View::small_phone().lang("en"));
    let [place, word]: [f64; 2] = s.eval(
        "['.kept', '.kept-now'].map(c => \
         document.querySelector('#huge ' + c).getBoundingClientRect().height)",
    );
    // The hidden long label takes two lines, the shown "Start" one.
    assert!(place > 1.5 * word, "{place} {word}");
}

#[test]
fn what_is_not_kept_moves_and_what_is_outside_the_list_is_shown_whole() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::new(1280).lang("en")] {
        s.open(PAGE, view);
        let parts = [
            at("plain", "[data-row=moves] > *"),
            at("plain", "[data-row=outside] > *"),
            at("plain", "[data-row=spinner] > *"),
        ];
        watch(&s, &parts);
        play(&s);
        let seen = layouts(&s);
        // Without the prop the button moves its neighbour: the watch sees movement.
        assert!(seen[0] > 1, "{seen:?} at {} px", view.width);
        // A word that is not in the list takes its room.
        assert!(seen[1] > 1, "{seen:?}");
        // The spinner takes the icon's place: no prop needed.
        assert_eq!(seen[2], 1, "the busy spinner at {} px", view.width);
        press(&s, "next");
        s.sleep_ms(80);
        let [overflow, grown]: [f64; 2] = s.eval(
            "(() => { const b = document.querySelector('#odd'), \
             t = b.querySelector('.kept-now'); \
             return [t.scrollWidth - t.clientWidth, \
               b.getBoundingClientRect().width - document.querySelector('#copy').getBoundingClientRect().width]; })()",
        );
        assert!(overflow <= 0.0, "cut: {overflow}");
        assert!(grown > 0.0, "{grown}");
        s.assert_no_overflow();
        s.assert_clean();
    }
}

#[test]
fn only_the_present_word_is_read_and_the_busy_word_stays_the_name() {
    let mut s = Session::new();
    s.open(PAGE, View::phone().lang("en"));
    let names = |s: &Session| -> Vec<String> { s.ax_tree().into_iter().map(|n| n.name).collect() };
    let read = names(&s);
    assert!(read.iter().any(|n| n == "ok"), "{read:?}");
    for hidden in [
        "caution",
        "warning",
        "Stop the countdown and close the valve",
    ] {
        assert!(!read.iter().any(|n| n == hidden), "{hidden}: {read:?}");
    }
    for id in ["#copy", "#bare"] {
        assert_eq!(s.ax_of(id).name, "Copy");
    }
    assert_eq!(s.ax_of("#huge").name, "Start");
    press(&s, "next");
    s.sleep_ms(80);
    assert_eq!(s.ax_of("#copy").name, "Copied");
    assert_eq!(
        s.ax_of("#huge").name,
        "Stop the countdown and close the valve"
    );
    let read = names(&s);
    assert!(read.iter().any(|n| n == "caution"), "{read:?}");
    assert!(!read.iter().any(|n| n == "warning"), "{read:?}");
    // Busy without an icon: the spinner stands in the middle of the word, the word is see-through
    // and still names the button.
    press(&s, "busy");
    s.wait_for("#bare[aria-busy='true'] .spinner", 3000);
    let node = s.ax_of("#bare");
    assert_eq!(
        (node.name.as_str(), node.prop("disabled")),
        ("Copied", "true".to_string())
    );
    let [opacity, dx, dy, inside]: [f64; 4] = s.eval(
        "(() => { const b = document.querySelector('#bare'), \
         k = b.querySelector('.kept').getBoundingClientRect(), \
         p = b.querySelector('.spinner').getBoundingClientRect(); \
         return [+getComputedStyle(b.querySelector('.kept-now')).opacity, \
           Math.abs(k.left + k.width / 2 - p.left - p.width / 2), \
           Math.abs(k.top + k.height / 2 - p.top - p.height / 2), \
           +(p.width > 0)]; })()",
    );
    assert_eq!(opacity, 0.0);
    assert!(dx < 1.5 && dy < 1.5 && inside == 1.0, "{dx} {dy}");
    // With an icon the spinner takes its place and the word stays to be read.
    assert!(!s.exists("#copy .kept-busy"));
    assert_eq!(
        s.eval::<String>("getComputedStyle(document.querySelector('#copy .kept-now')).opacity"),
        "1"
    );
    s.screenshot("kept-size-busy");
    s.assert_clean();
}

/// The width and height of what `selector` finds.
fn size_of(s: &Session, selector: &str) -> (f64, f64) {
    let [w, h]: [f64; 2] = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.width, r.height]; }})()",
        js_string(selector)
    ));
    (w, h)
}

#[test]
fn a_code_of_a_fixed_size_keeps_its_square_for_every_text() {
    let mut s = Session::new();
    let square = at("qr", "[data-row=sized] :is(.qr-code, .qr-blank)");
    let wide = at("qr", "[data-row=wide] :is(.qr-code, .qr-blank)");
    let parts = [
        at("qr", "[data-row=sized] > *"),
        at("qr", "[data-row=wide] > *"),
        at("qr", "[data-row=copy] > *"),
        "#below".to_string(),
    ];
    for view in [View::small_phone().lang("en"), View::new(1280).lang("en")] {
        s.open(PAGE, view);
        watch(&s, &parts);
        for turn in 0..5 {
            assert_eq!(size_of(&s, &square), (224.0, 224.0), "turn {turn}");
            let (w, h) = size_of(&s, &wide);
            assert_eq!(w, h, "square in a narrow place");
            if view.width == 320 {
                assert!(w < 320.0, "{w}");
            } else {
                assert_eq!(w, 480.0);
            }
            match turn % 4 {
                2 | 3 => {
                    let none = at("qr", "[data-row=sized] .qr-none");
                    assert_eq!(size_of(&s, &none), (224.0, 224.0), "over the frame");
                    assert_eq!(s.text(&none).is_empty(), turn % 4 == 2);
                }
                _ => assert!(!s.exists(&at("qr", "[data-row=sized] .qr-none"))),
            }
            press(&s, "qr-next");
            s.sleep_ms(120);
        }
        assert_eq!(layouts(&s), [1, 1, 1, 1], "at {} px", view.width);
        // The screenshots come after the watch: a full-page one resizes the view.
        for _ in 0..4 {
            let turn = s.attr(&at("qr", "[data-row=sized]"), "data-turn");
            s.screenshot(&format!("qr-{}-{}", view.width, turn.unwrap_or_default()));
            press(&s, "qr-next");
            s.sleep_ms(120);
        }
        s.assert_no_overflow();
        s.assert_clean();
    }
    // Forced colours: the empty square keeps its dashed edge.
    s.open(PAGE, View::phone().lang("en"));
    press(&s, "qr-next");
    press(&s, "qr-next");
    s.sleep_ms(80);
    s.forced_colors(true);
    assert_eq!(
        s.eval::<String>(&format!(
            "getComputedStyle(document.querySelector({})).borderTopStyle",
            js_string(&at("qr", "[data-row=sized] .qr-blank"))
        )),
        "dashed"
    );
    s.screenshot("qr-blank-forced");
    s.forced_colors(false);
}

#[test]
fn the_copy_button_of_a_code_stays_its_size_when_it_says_copied() {
    let mut s = Session::new();
    s.add_init_script("navigator.clipboard.writeText = () => Promise.resolve();");
    for view in [View::small_phone().lang("en"), View::new(1280).lang("de")] {
        s.open(PAGE, view);
        let button = at("qr", "[data-row=copy] .btn");
        let parts = [
            button.clone(),
            "#after-copy".to_string(),
            "#below".to_string(),
        ];
        watch(&s, &parts);
        let _: bool = s.eval(&format!(
            "(document.querySelector({}).click(), true)",
            js_string(&button)
        ));
        let said = if view.lang == "de" {
            "Kopiert"
        } else {
            "Copied"
        };
        s.wait_until(
            &format!(
                "document.querySelector({}).textContent === {}",
                js_string(&format!("{button} .kept-now")),
                js_string(said)
            ),
            3000,
        );
        s.sleep_ms(200);
        assert_eq!(layouts(&s), [1, 1, 1], "at {} px", view.width);
        s.assert_clean();
    }
}

#[test]
fn the_twins_keep_the_same_room() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::new(1280).lang("en")] {
        s.open_page(MAUD, view);
        for (state, selector) in [("maud-badges", ".badge"), ("maud-buttons", ".btn")] {
            let sizes: Vec<Vec<f64>> = s.eval(&format!(
                "[...document.querySelectorAll({})].map(e => e.getBoundingClientRect())\
                 .map(r => [r.width, r.height])",
                js_string(&at(state, selector))
            ));
            assert_eq!(sizes.len(), 2, "{state}");
            assert_eq!(sizes[0], sizes[1], "{state} at {} px", view.width);
        }
        for code in [".qr-code", ".qr-blank"] {
            assert_eq!(size_of(&s, &at("maud-codes", code)), (224.0, 224.0));
        }
        s.screenshot(&format!("maud-words-check-{}", view.width));
        s.assert_clean();
    }
}
