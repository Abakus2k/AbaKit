//! `cargo xtask browser-tests`: every test file is in exactly one part, CI runs every part, and
//! a part is green, green with unsteady tests named, or red.

use std::io;

use xtask::browser::{
    PARTS, RETRY_AT_MOST, Ran, Report, Unit, failed_names, part_problems, passed_count, run_part,
    test_files, units,
};

/// What libtest writes for a program in which `failed` fail and `passed` pass.
fn output(passed: u64, failed: &[&str]) -> Ran {
    let mut out = format!("\nrunning {} tests\n", passed + failed.len() as u64);
    for name in failed {
        out.push_str(&format!("test {name} ... FAILED\n"));
    }
    if !failed.is_empty() {
        out.push_str("\nfailures:\n\n");
        for name in failed {
            out.push_str(&format!(
                "---- {name} stdout ----\n\nthread '{name}' panicked at tests/x.rs:1:1:\n    not this line\nnote: run with `RUST_BACKTRACE=1`\n\n"
            ));
        }
        out.push_str("\nfailures:\n");
        for name in failed {
            out.push_str(&format!("    {name}\n"));
        }
    }
    let word = if failed.is_empty() { "ok" } else { "FAILED" };
    out.push_str(&format!(
        "\ntest result: {word}. {passed} passed; {} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n\n",
        failed.len()
    ));
    Ran {
        ok: failed.is_empty(),
        output: out,
    }
}

/// A part of two files in which `fails` fail the first time and `twice` the second time too.
fn part(fails: &[&str], twice: &[&str]) -> (Report, Vec<String>) {
    let mut runs = Vec::new();
    let report = run_part(&[Unit::File("a"), Unit::File("b")], |unit, only| {
        runs.push(format!("{unit} {}", only.unwrap_or("all")));
        Ok(match only {
            Some(name) if twice.contains(&name) => output(0, &[name]),
            Some(_) => output(1, &[]),
            None if unit == Unit::File("a") => output(5, fails),
            None => output(3, &[]),
        })
    })
    .unwrap();
    (report, runs)
}

#[test]
fn a_part_whose_tests_pass_is_green_and_nothing_runs_twice() {
    let (report, runs) = part(&[], &[]);
    assert_eq!(report, Report::default());
    assert!(report.passed());
    assert_eq!(runs, ["tests/a.rs all", "tests/b.rs all"]);
    assert_eq!(report.summary(2), "### Browser tests, part 2: green\n");
}

#[test]
fn a_test_that_passes_alone_is_unsteady_and_the_part_stays_green() {
    let (report, runs) = part(&["one", "two", "deep::three"], &[]);
    assert!(report.passed());
    assert!(report.failed.is_empty());
    assert_eq!(
        report.unsteady,
        [
            "tests/a.rs: one",
            "tests/a.rs: two",
            "tests/a.rs: deep::three"
        ]
    );
    assert_eq!(
        runs,
        [
            "tests/a.rs all",
            "tests/a.rs one",
            "tests/a.rs two",
            "tests/a.rs deep::three",
            "tests/b.rs all"
        ]
    );
    assert!(report.summary(1).contains("- `tests/a.rs: two`"));
}

#[test]
fn a_test_that_fails_twice_and_a_fourth_unsteady_one_make_the_part_red() {
    let (report, _) = part(&["one", "two"], &["two"]);
    assert!(!report.passed());
    assert_eq!(report.failed, ["tests/a.rs: two"]);
    assert_eq!(report.unsteady, ["tests/a.rs: one"]);
    assert!(
        report
            .summary(3)
            .starts_with("### Browser tests, part 3: red")
    );

    let (report, _) = part(&["one", "two", "three", "four"], &[]);
    assert!(report.failed.is_empty());
    assert_eq!(report.unsteady.len(), 4);
    assert!(!report.passed());
}

#[test]
fn a_program_that_names_no_test_and_a_second_run_of_nothing_are_red() {
    // A crash: an error and no list.
    let report = run_part(&[Unit::File("a")], |_, _| {
        Ok(Ran {
            ok: false,
            output: "running 3 tests\n".into(),
        })
    })
    .unwrap();
    assert!(!report.passed());
    assert_eq!(report.failed.len(), 1);
    // The name matched no test: exit 0, but nothing passed.
    let report = run_part(&[Unit::File("a")], |_, only| {
        Ok(match only {
            None => output(1, &["gone"]),
            Some(_) => output(0, &[]),
        })
    })
    .unwrap();
    assert_eq!(report.failed, ["tests/a.rs: gone"]);
    assert!(report.unsteady.is_empty());
}

#[test]
fn a_part_with_very_many_failures_runs_only_some_again() {
    let names: Vec<String> = (0..RETRY_AT_MOST + 2).map(|n| format!("t{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let (report, runs) = part(&names, &[]);
    assert!(!report.passed());
    assert_eq!(report.unsteady.len(), RETRY_AT_MOST);
    assert_eq!(report.failed.len(), 2);
    assert_eq!(runs.len(), RETRY_AT_MOST + 2);
}

#[test]
fn an_error_of_the_runner_is_passed_on() {
    let error = run_part(&[Unit::File("a")], |_, _| Err(io::Error::other("no cargo")));
    assert!(error.is_err());
}

#[test]
fn libtests_lists_and_counts_are_read() {
    let ran = output(7, &["a_thing - should panic", "other"]);
    assert_eq!(
        failed_names(&ran.output),
        ["a_thing - should panic", "other"]
    );
    assert_eq!(passed_count(&ran.output), 7);
}

#[test]
fn every_test_file_is_in_exactly_one_part() {
    let files = test_files(&xtask::root()).unwrap();
    assert!(files.len() > 60, "{files:?}");
    assert_eq!(part_problems(&files, &PARTS), Vec::<String>::new());
}

#[test]
fn a_new_file_a_double_one_and_a_gone_one_are_named() {
    let files = ["a", "b", "new"].map(String::from);
    let problems = part_problems(&files, &[&["a", "b"], &["b", "old"]]);
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems[0].contains("b.rs is in 2 parts"));
    assert!(problems[1].contains("new.rs is in no part"));
    assert!(problems[2].contains("old.rs"));
}

#[test]
fn ci_runs_every_part_and_the_crates_own_tests_once() {
    let ci = std::fs::read_to_string(xtask::root().join(".github/workflows/ci.yml")).unwrap();
    let numbers: Vec<String> = (1..=PARTS.len()).map(|n| n.to_string()).collect();
    assert!(ci.contains(&format!("part: [{}]", numbers.join(", "))));
    assert!(units(0).is_none() && units(PARTS.len() + 1).is_none());
    let own = |unit: Unit| {
        (1..=PARTS.len())
            .flat_map(|n| units(n).unwrap())
            .filter(|u| *u == unit)
            .count()
    };
    assert_eq!([own(Unit::Lib), own(Unit::Bins), own(Unit::Doc)], [1, 1, 1]);
}
