//! The usage log's rules against `tests/contract/uilog/cases.json`, which the script of server
//! pages runs too, the limits of the minute and of a session, and that no type of the log can hold
//! a text.

use aba_core::Icon;
use aba_core::uilog::{
    By, Cause, ClipKind, EditKind, Event, FaultKind, GoHow, Input, Key, Kind, LayerKind, Level,
    Line, Load, Mode, Note, Place, Raw, Recorder, Route, Session, SizeKind, Start, UiName, Variant,
    Version, Wait, Word, Zone,
};
use serde_json::Value;

const CASES: &str = include_str!("../../../tests/contract/uilog/cases.json");
/// When a case begins: a time a line may have.
const T0: f64 = 1_766_400_000_000.0;

fn text<'a>(fields: &'a Value, name: &str) -> &'a str {
    fields[name]
        .as_str()
        .unwrap_or_else(|| panic!("no {name} in {fields}"))
}

fn number(fields: &Value, name: &str) -> f64 {
    fields[name]
        .as_f64()
        .unwrap_or_else(|| panic!("no {name} in {fields}"))
}

fn opt<T>(fields: &Value, name: &str, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
    fields.get(name).map(|value| {
        value
            .as_str()
            .and_then(&parse)
            .unwrap_or_else(|| panic!("{name} in {fields}"))
    })
}

fn get<T>(fields: &Value, name: &str, parse: impl Fn(&str) -> Option<T>) -> T {
    opt(fields, name, parse).unwrap_or_else(|| panic!("no {name} in {fields}"))
}

fn flag(fields: &Value, name: &str) -> bool {
    fields.get(name).and_then(Value::as_bool).unwrap_or(false)
}

fn pair(fields: &Value, name: &str) -> [u32; 2] {
    [0, 1].map(|i| {
        let side = fields[name][i].as_u64().expect("a side");
        u32::try_from(side).expect("a side")
    })
}

/// A name, as a page finds it: through the mark `ui_name!` writes.
fn word(name: &str) -> Option<Word> {
    let name: &'static str = name.to_string().leak();
    Word::from_mark(&UiName::literal(name).mark())
}

fn route(text: &str) -> Route {
    Route::parse(text).unwrap_or_else(|| panic!("no route: {text}"))
}

fn place(fields: &Value, name: &str) -> Place {
    get(fields, name, Place::parse)
}

fn whole(fields: &Value, name: &str) -> Option<u32> {
    fields
        .get(name)
        .map(|v| u32::try_from(v.as_u64().expect("a number")).expect("a number"))
}

fn raw(name: &str, fields: &Value) -> Raw {
    match name {
        "went" => Raw::Went {
            to: route(text(fields, "to")),
            how: get(fields, "how", GoHow::parse),
        },
        "press" => Raw::Press {
            at: place(fields, "at"),
            k: get(fields, "k", Kind::parse),
            v: opt(fields, "v", Variant::parse),
            i: opt(fields, "i", Icon::parse_name),
            u: opt(fields, "u", word),
            x: number(fields, "x"),
            y: number(fields, "y"),
            deep: number(fields, "deep"),
            by: get(fields, "by", By::parse),
            off: flag(fields, "off"),
            held: flag(fields, "held"),
            swipe: flag(fields, "swipe"),
        },
        "miss" => Raw::Miss {
            at: place(fields, "at"),
            x: number(fields, "x"),
            y: number(fields, "y"),
            by: get(fields, "by", By::parse),
        },
        "mutated" => Raw::Mutated,
        "busy" => Raw::Busy,
        "opened" => Raw::Opened {
            at: place(fields, "at"),
            k: get(fields, "k", LayerKind::parse),
            u: opt(fields, "u", word),
            from: opt(fields, "from", Place::parse),
        },
        "cause" => Raw::Cause(match text(fields, "cause") {
            "escape" => Cause::Escape,
            "outside" => Cause::Outside,
            "button" => Cause::Button,
            "back" => Cause::Back,
            other => panic!("no cause: {other}"),
        }),
        "closed" => Raw::Closed {
            at: place(fields, "at"),
            k: get(fields, "k", LayerKind::parse),
        },
        "set" => Raw::Set {
            at: place(fields, "at"),
            k: get(fields, "k", Kind::parse),
            u: opt(fields, "u", word),
            to: whole(fields, "to"),
            of: whole(fields, "of"),
        },
        "edited" => Raw::Edited {
            at: place(fields, "at"),
            k: get(fields, "k", EditKind::parse),
            u: opt(fields, "u", word),
            ms: fields.get("ms").and_then(Value::as_f64),
        },
        "scrolled" => Raw::Scrolled {
            at: place(fields, "at"),
            top: number(fields, "top"),
            view: number(fields, "view"),
            full: number(fields, "full"),
            by: opt(fields, "by", By::parse),
        },
        "waits" => Raw::Waits {
            id: fields["id"].as_u64().expect("an id"),
            at: place(fields, "at"),
            k: get(fields, "k", Wait::parse),
        },
        "waited" => Raw::Waited {
            id: fields["id"].as_u64().expect("an id"),
        },
        "noted" => Raw::Noted {
            at: place(fields, "at"),
            k: get(fields, "k", Note::parse),
        },
        "fault" => Raw::Fault(get(fields, "k", FaultKind::parse)),
        "key" => Raw::Key(match text(fields, "key") {
            "tab" => Key::Tab,
            "arrow" => Key::Arrow,
            "escape" => Key::Escape,
            "shortcut" => Key::Shortcut,
            other => panic!("no key: {other}"),
        }),
        "clip" => Raw::Clip {
            at: place(fields, "at"),
            k: get(fields, "k", ClipKind::parse),
        },
        "sized" => Raw::Sized {
            win: pair(fields, "win"),
            k: get(fields, "k", SizeKind::parse),
        },
        "hidden" => Raw::Hidden,
        "shown" => Raw::Shown,
        other => panic!("no fact: {other}"),
    }
}

fn start(fields: &Value) -> Start {
    let mut start = Start::new(
        route(text(fields, "p")),
        pair(fields, "win"),
        get(fields, "in", Input::parse),
        get(fields, "as", Mode::parse),
        get(fields, "how", Load::parse),
    );
    start.build = fields
        .get("b")
        .map(|b| u32::from_str_radix(b.as_str().expect("a build"), 16).expect("a build"));
    start.ms = whole(fields, "ms");
    start.kit = get(fields, "kit", Version::parse);
    start
}

/// The output of a case, checked for what every output holds, without `t`, `s` and `n`.
fn without_head(name: &str, level: Level, lines: &[Line]) -> Vec<String> {
    let mut last = 0;
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let written = line.write();
            assert_eq!(Line::read(&written).as_ref(), Ok(line), "{name}: {written}");
            assert_eq!(
                line.clone().for_level(level).as_ref(),
                Some(line),
                "{name}: the level would take from {written}"
            );
            assert_eq!(line.n(), i as u32 + 1, "{name}: {written}");
            assert_eq!(line.session(), Session::from_random(1), "{name}");
            assert!(
                line.t() >= last && line.t() >= T0 as u64,
                "{name}: {written}"
            );
            last = line.t();
            let head = format!(
                "{{\"t\":{},\"s\":\"{}\",\"n\":{},",
                line.t(),
                line.session().as_str(),
                line.n()
            );
            format!(
                "{{{}",
                written.strip_prefix(&head).expect("t, s and n come first")
            )
        })
        .collect()
}

/// Runs a case; `tick` also calls the clock the way a page does, at every time the recorder asks.
fn run(case: &Value, tick: bool) -> Vec<String> {
    let name = text(case, "name");
    let level = get(case, "level", Level::parse);
    let mut out = Vec::new();
    let mut rec = Recorder::new(start(&case["start"]), Session::from_random(1), level, T0);
    let mut last = T0;
    let ticks = |rec: &mut Recorder, until: f64, out: &mut Vec<Line>| {
        while let Some(due) = rec.next_tick().filter(|due| tick && *due <= until) {
            rec.tick(due, out);
        }
    };
    for fact in case["raw"].as_array().expect("facts") {
        let now = T0 + fact[0].as_f64().expect("a time");
        let what = fact[1].as_str().expect("a fact");
        ticks(&mut rec, now, &mut out);
        if what == "add_lost" {
            rec.tick(now, &mut out);
            rec.add_lost(whole(&fact[2], "n").expect("a count"));
        } else {
            rec.feed(now, raw(what, &fact[2]), &mut out);
        }
        last = now;
    }
    if let Some(leave) = case.get("leave").and_then(Value::as_f64) {
        ticks(&mut rec, T0 + leave, &mut out);
        rec.leave(T0 + leave, &mut out);
        assert_eq!(rec.next_tick(), None, "{name}: a session that left");
        let lines = out.len();
        rec.feed(T0 + leave + 1.0, Raw::Mutated, &mut out);
        rec.leave(T0 + leave + 2.0, &mut out);
        assert_eq!(out.len(), lines, "{name}: nothing after the end");
    } else {
        let end = last + 60_000.0;
        ticks(&mut rec, end, &mut out);
        rec.tick(end, &mut out);
        assert_eq!(rec.next_tick(), None, "{name}: something still waits");
    }
    without_head(name, level, &out)
}

fn cases() -> Vec<Value> {
    let parsed: Value = serde_json::from_str(CASES).expect("JSON");
    parsed["cases"].as_array().expect("cases").clone()
}

#[test]
fn the_cases() {
    let cases = cases();
    assert!(cases.len() > 50, "{}", cases.len());
    let mut failed = Vec::new();
    for case in &cases {
        let wanted: Vec<&str> = case["lines"]
            .as_array()
            .expect("lines")
            .iter()
            .map(|l| l.as_str().expect("a line"))
            .collect();
        // Once with the facts alone, once with the clock called in between: the same lines.
        for tick in [false, true] {
            let got = run(case, tick);
            if got != wanted {
                failed.push(format!(
                    "{} (tick {tick})\n  got:\n    {}\n  wanted:\n    {}",
                    case["name"],
                    got.join("\n    "),
                    wanted.join("\n    ")
                ));
                break;
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn the_cases_cover_every_line_every_level_and_every_way_of_closing() {
    let cases = cases();
    let lines: Vec<String> = cases
        .iter()
        .flat_map(|c| c["lines"].as_array().expect("lines"))
        .map(|l| l.as_str().expect("a line").to_string())
        .collect();
    for event in [
        "start", "go", "press", "miss", "open", "close", "change", "edit", "scroll", "wait",
        "note", "fault", "keys", "clip", "size", "away", "end",
    ] {
        let wanted = format!("\"e\":\"{event}\"");
        assert!(lines.iter().any(|l| l.contains(&wanted)), "{event}");
    }
    for how in ["action", "button", "outside", "escape", "back", "code"] {
        let wanted = format!("\"how\":\"{how}\",\"ms\"");
        assert!(lines.iter().any(|l| l.contains(&wanted)), "{how}");
    }
    for r in [
        "go", "open", "close", "change", "busy", "off", "none", "live",
    ] {
        let wanted = format!("\"r\":\"{r}\"");
        assert!(lines.iter().any(|l| l.contains(&wanted)), "{r}");
    }
    for level in Level::ALL {
        assert!(
            cases.iter().any(|c| c["level"] == level.word()),
            "{level:?}"
        );
    }
    // An icon is only in a case of its own, which the script leaves out.
    for case in &cases {
        let icons = case["lines"]
            .as_array()
            .expect("lines")
            .iter()
            .any(|l| l.as_str().is_some_and(|l| l.contains("\"i\":")));
        assert_eq!(icons, case["rust"] == true, "{}", case["name"]);
    }
}

fn press_on(number: u32) -> Raw {
    let blocks = [
        aba_core::uilog::Block::Card,
        aba_core::uilog::Block::Form,
        aba_core::uilog::Block::List,
        aba_core::uilog::Block::Table,
        aba_core::uilog::Block::Tabs,
        aba_core::uilog::Block::Fold,
    ];
    let at = Place::zone(Zone::Main, 0)
        .block(blocks[(number / 99) as usize], 1)
        .control(Kind::Button, number % 99 + 1);
    Raw::Press {
        at,
        k: Kind::Button,
        v: None,
        i: None,
        u: None,
        x: 1.0,
        y: 1.0,
        deep: 0.0,
        by: By::Touch,
        off: false,
        held: false,
        swipe: false,
    }
}

fn recorder() -> Recorder {
    let start = Start::new(
        Route::root(),
        [412, 780],
        Input::Touch,
        Mode::Tab,
        Load::Cold,
    );
    Recorder::new(start, Session::from_random(7), Level::Full, T0)
}

fn presses(lines: &[Line]) -> usize {
    lines
        .iter()
        .filter(|l| matches!(l.event(), Event::Press { .. }))
        .count()
}

fn lost(lines: &[Line]) -> u32 {
    lines.iter().map(Line::lost).sum()
}

#[test]
fn a_flood_of_500_places_gives_80_lines_at_most_and_counts_the_rest() {
    let mut rec = recorder();
    let mut out = Vec::new();
    for number in 0..500 {
        rec.feed(T0 + f64::from(number) * 20.0, press_on(number), &mut out);
    }
    rec.leave(T0 + 10_000.0, &mut out);
    assert!(out.len() <= 60 + 20, "{}", out.len());
    assert!(presses(&out) >= 60, "{}", presses(&out));
    assert_eq!(presses(&out) as u32 + lost(&out), 500);
    assert!(matches!(
        out.last().map(Line::event),
        Some(Event::End { .. })
    ));
}

#[test]
fn a_line_of_repeats_holds_999_presses_at_most() {
    let mut rec = recorder();
    let mut out = Vec::new();
    for number in 0..1_000 {
        rec.feed(T0 + f64::from(number) * 10.0, press_on(0), &mut out);
    }
    rec.tick(T0 + 60_000.0, &mut out);
    let reps: Vec<Option<u16>> = out
        .iter()
        .filter_map(|l| match l.event() {
            Event::Press { rep, .. } => Some(*rep),
            _ => None,
        })
        .collect();
    assert_eq!(reps, [Some(999), None]);
}

#[test]
fn a_session_takes_3000_lines_and_then_only_its_end() {
    let mut rec = recorder();
    let mut out = Vec::new();
    // One press a second stays within the minute's budget.
    for number in 0..3_100 {
        rec.feed(
            T0 + f64::from(number) * 2_000.0,
            press_on(number % 500),
            &mut out,
        );
    }
    rec.leave(T0 + 6_300_000.0, &mut out);
    assert_eq!(out.len(), 3_001);
    let last = out.last().expect("lines");
    assert_eq!(last.n(), 3_001);
    assert!(matches!(last.event(), Event::End { press: 999, .. }));
    // The start and 2999 presses passed; the other 101 are counted on the end.
    assert_eq!(presses(&out), 2_999);
    assert_eq!(last.lost(), 101);
    assert_eq!(Line::read(&last.write()), Ok(last.clone()));
}

#[test]
fn the_clock_is_asked_for_only_while_something_waits() {
    let mut rec = recorder();
    let mut out = Vec::new();
    // The start line waits for the first call.
    assert_eq!(rec.next_tick(), Some(T0));
    rec.tick(T0, &mut out);
    assert_eq!((out.len(), rec.next_tick()), (1, None));
    rec.feed(T0 + 10.0, press_on(0), &mut out);
    let due = rec.next_tick().expect("a press waits");
    rec.tick(due - 1.0, &mut out);
    assert_eq!(out.len(), 1);
    rec.tick(due, &mut out);
    assert_eq!((out.len(), rec.next_tick()), (2, None));
    for (raw, after) in [
        (
            Raw::Scrolled {
                at: Place::zone(Zone::Main, 0),
                top: 900.0,
                view: 500.0,
                full: 2000.0,
                by: Some(By::Mouse),
            },
            1_000.0,
        ),
        (Raw::Key(Key::Tab), 2_000.0),
        (
            Raw::Sized {
                win: [1, 1],
                k: SizeKind::Zoom,
            },
            500.0,
        ),
    ] {
        rec.feed(T0 + 100_000.0, raw, &mut out);
        assert_eq!(rec.next_tick(), Some(T0 + 100_000.0 + after), "{raw:?}");
        rec.tick(T0 + 200_000.0, &mut out);
        assert_eq!(rec.next_tick(), None);
    }
}

/// The words of a source outside its comments.
fn identifiers(source: &str) -> Vec<&str> {
    source
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default())
        .flat_map(|line| {
            line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '{' || c == '}'))
        })
        .filter(|word| !word.is_empty())
        .collect()
}

/// The `struct` and `enum` items of a source, each from its name to its closing line.
fn types(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        let item = line.trim_start().trim_start_matches("pub(crate) ");
        let item = item.trim_start_matches("pub ");
        if !(item.starts_with("struct ") || item.starts_with("enum ")) {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let mut text = line.to_string();
        if !line.trim_end().ends_with(';') {
            for next in lines.by_ref() {
                text.push('\n');
                text.push_str(next);
                if next.len() > indent && next[indent..].starts_with('}') {
                    break;
                }
            }
        }
        found.push(text);
    }
    found
}

#[test]
fn no_type_of_the_log_holds_a_text() {
    for (name, source, at_least) in [
        ("line.rs", include_str!("../src/uilog/line.rs"), 8),
        ("place.rs", include_str!("../src/uilog/place.rs"), 2),
        ("flow.rs", include_str!("../src/uilog/flow.rs"), 10),
    ] {
        // The tests of a module are no types of the log.
        let source = source.split("#[cfg(test)]").next().unwrap_or_default();
        let types = types(source);
        assert!(types.len() >= at_least, "{name}: {}", types.len());
        for item in types {
            for word in identifiers(&item) {
                assert!(
                    word != "String" && word != "str",
                    "{name} holds a text:\n{item}"
                );
            }
        }
    }
    // The test sees one where there is one.
    let bad = "pub struct Bad {\n    name: &'static str,\n}\nenum Worse {\n    Text(String),\n}\n";
    let held: Vec<bool> = types(bad)
        .iter()
        .map(|t| identifiers(t).iter().any(|w| *w == "str" || *w == "String"))
        .collect();
    assert_eq!(held, [true, true]);
}
