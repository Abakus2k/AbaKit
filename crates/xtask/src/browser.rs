//! `cargo xtask browser-tests --part <n>`: one part of the browser tests, as CI runs them.
//!
//! The test files of `crates/aba-browser-tests` are split over [`PARTS`], which CI runs side by
//! side. A part runs its files one after the other. A test that fails is run once more alone, in
//! its own process and so in a fresh browser. When it passes then, it is **unsteady**: the part
//! stays green and names it. More than [`UNSTEADY_ALLOWED`] unsteady tests make the part red, and
//! so does a test that fails twice. Nothing is skipped.
//!
//! A new test file belongs in one of the parts (`tests/browser.rs` fails until it is there). Put
//! it where the run takes the least time, so that the parts stay about as long as each other.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

/// The test files of each part, by name without `.rs`. About eleven minutes each in CI.
pub const PARTS: [&[&str]; 4] = [
    &[
        "pwa_worker_logic",
        "theme_own",
        "v0100_map",
        "v0100_tools",
        "v0110_charts",
        "v0110_forced_colors",
        "v0110_harness",
        "v0120_fixed",
        "v0120_over",
        "v0130_head",
        "v0130_uilog",
        "v052",
        "v05_fields",
        "v060_data",
        "v070_dock",
        "v090_theme",
        "v090_tiles",
    ],
    &[
        "number_input",
        "smoke",
        "v0100_live",
        "v0100_live_charts",
        "v0110_data",
        "v0120_fill",
        "v0120_words",
        "v0130_layout",
        "v0130_uilog_maud",
        "v05_blocks",
        "v060_charts",
        "v060_files",
        "v070_sheets",
        "v090_maud",
        "w4_maud",
        "w5_themes",
    ],
    &[
        "v0110_buttons",
        "v0110_live",
        "v0110_pictures",
        "v0110_track",
        "v0130_nav",
        "v0130_rows",
        "v0130_uilog_names",
        "v0130_uilog_section",
        "v053",
        "v05_choice",
        "v060_nav",
        "v070_buttons",
        "v070_frames",
        "v080_charts",
        "v080_tips",
        "v090_menu",
        "w1_existing",
        "w2_widgets",
    ],
    &[
        "pwa_worker",
        "v0100_strip",
        "v0110_hold",
        "v0110_rows",
        "v0110_sideview",
        "v0120_press",
        "v0130_hold",
        "v0130_live_parts",
        "v0130_one_screen",
        "v0130_uilog_page",
        "v051",
        "v05_flows",
        "v070_rows",
        "v070_shown",
        "v080_browse",
        "v090_buttons",
        "v090_fields",
        "w3_flows",
    ],
];

/// How many unsteady tests a part may have and stay green.
pub const UNSTEADY_ALLOWED: usize = 3;

/// How many failed tests of a part are run again. A part with more is red whatever the second
/// runs would say (more than [`UNSTEADY_ALLOWED`]), and running hundreds again would only reach
/// the job's time limit.
pub const RETRY_AT_MOST: usize = 10;

/// One test program of `aba-browser-tests`, or its doc tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Lib,
    Bins,
    Doc,
    File(&'static str),
}

impl Unit {
    /// What `cargo test` is told to run it.
    pub fn args(self) -> Vec<&'static str> {
        match self {
            Unit::Lib => vec!["--lib"],
            Unit::Bins => vec!["--bins"],
            Unit::Doc => vec!["--doc"],
            Unit::File(name) => vec!["--test", name],
        }
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unit::Lib => f.write_str("src/lib.rs"),
            Unit::Bins => f.write_str("src/bin"),
            Unit::Doc => f.write_str("doc tests"),
            Unit::File(name) => write!(f, "tests/{name}.rs"),
        }
    }
}

/// The units of part `number` (from 1). The first part has the crate's own tests too.
pub fn units(number: usize) -> Option<Vec<Unit>> {
    let files = PARTS.get(number.checked_sub(1)?)?;
    let own: &[Unit] = if number == 1 {
        &[Unit::Lib, Unit::Bins, Unit::Doc]
    } else {
        &[]
    };
    Some(
        own.iter()
            .copied()
            .chain(files.iter().map(|name| Unit::File(name)))
            .collect(),
    )
}

/// What one run of `cargo test` gave: its exit, and its standard output.
#[derive(Debug, Clone)]
pub struct Ran {
    pub ok: bool,
    pub output: String,
}

/// The tests of a part that did not pass the first time.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Failed, then passed alone.
    pub unsteady: Vec<String>,
    /// Failed twice, or could not be run again.
    pub failed: Vec<String>,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.failed.is_empty() && self.unsteady.len() <= UNSTEADY_ALLOWED
    }

    /// The job's summary (Markdown).
    pub fn summary(&self, number: usize) -> String {
        let mut out = format!(
            "### Browser tests, part {number}: {}\n",
            if self.passed() { "green" } else { "red" }
        );
        let mut list = |title: &str, names: &[String]| {
            if !names.is_empty() {
                out.push_str(&format!("\n{title}:\n\n"));
                for name in names {
                    out.push_str(&format!("- `{name}`\n"));
                }
            }
        };
        list("Failed", &self.failed);
        list("Unsteady (failed, then passed alone)", &self.unsteady);
        if self.unsteady.len() > UNSTEADY_ALLOWED {
            out.push_str(&format!(
                "\nMore than {UNSTEADY_ALLOWED} unsteady tests make a part red.\n"
            ));
        }
        out
    }
}

/// The names in libtest's `failures:` lists.
pub fn failed_names(output: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut listing = false;
    for line in output.lines() {
        if line == "failures:" {
            listing = true;
        } else if listing {
            match line.strip_prefix("    ") {
                Some(name) if !name.trim().is_empty() => names.push(name.trim().to_owned()),
                _ => listing = false,
            }
        }
    }
    names
}

/// The sum of the passed tests of libtest's `test result:` lines.
pub fn passed_count(output: &str) -> u64 {
    output
        .lines()
        .filter_map(|line| line.strip_prefix("test result: "))
        .filter_map(|line| {
            let before = line.split(" passed;").next()?;
            before.rsplit(' ').next()?.parse::<u64>().ok()
        })
        .sum()
}

/// Runs the units one after the other with `run`, which takes a test's exact name for the second
/// run of one test.
pub fn run_part(
    units: &[Unit],
    mut run: impl FnMut(Unit, Option<&str>) -> io::Result<Ran>,
) -> io::Result<Report> {
    let mut report = Report::default();
    let mut again = 0;
    for &unit in units {
        let ran = run(unit, None)?;
        if ran.ok {
            continue;
        }
        let names = failed_names(&ran.output);
        if names.is_empty() {
            report.failed.push(format!(
                "{unit}: ended with an error and named no failed test"
            ));
        }
        for name in names {
            let test = format!("{unit}: {name}");
            if unit == Unit::Doc {
                report.failed.push(test);
            } else if again == RETRY_AT_MOST {
                report.failed.push(format!("{test} (not run again)"));
            } else {
                again += 1;
                let second = run(unit, Some(&name))?;
                // A name that matches nothing passes with no test run: that is no pass.
                if second.ok && passed_count(&second.output) == 1 {
                    report.unsteady.push(test);
                } else {
                    report.failed.push(test);
                }
            }
        }
    }
    Ok(report)
}

/// The test files of `aba-browser-tests` under `root`: `tests/<name>.rs` and
/// `tests/<name>/main.rs`, as cargo finds them.
pub fn test_files(root: &Path) -> io::Result<Vec<String>> {
    let folder = root.join("crates").join("aba-browser-tests").join("tests");
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let test = if path.is_dir() {
            path.join("main.rs").is_file()
        } else {
            path.extension().is_some_and(|e| e == "rs")
        };
        if let Some(name) = path.file_stem().and_then(|n| n.to_str())
            && test
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// What is wrong with `parts` for the files `files`: a file in no part or in more than one, and a
/// part that names a file that is not there.
pub fn part_problems(files: &[String], parts: &[&[&str]]) -> Vec<String> {
    let listed = || parts.iter().flat_map(|part| part.iter().copied());
    let mut problems: Vec<String> = files
        .iter()
        .filter_map(|file| match listed().filter(|name| name == file).count() {
            1 => None,
            0 => Some(format!(
                "{file}.rs is in no part (crates/xtask/src/browser.rs)"
            )),
            n => Some(format!("{file}.rs is in {n} parts")),
        })
        .collect();
    problems.extend(
        listed()
            .filter(|name| !files.iter().any(|file| file == name))
            .map(|name| format!("a part names {name}.rs, which is not there")),
    );
    problems
}
