//! `cargo xtask css [--check]`: writes assets/theme/00-tokens.css (once the token table
//! generates it) and assets/aba-theme.css from the partials in assets/theme/. With `--check` it
//! writes nothing and exits 1 when a file differs.
//!
//! `cargo xtask browser-tests --part <n>`: one part of the browser tests ([`xtask::browser`]).

use std::fs::OpenOptions;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, ExitCode, Stdio};

use xtask::browser::{self, Ran, Report, Unit};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check = args.iter().any(|a| a == "--check");
    match args.first().map(String::as_str) {
        Some("css") => {
            let root = xtask::root();
            match xtask::css(&root, check) {
                Ok(changed) if changed.is_empty() => {
                    println!("css: up to date");
                    ExitCode::SUCCESS
                }
                Ok(changed) => {
                    for path in &changed {
                        let verb = if check { "differs" } else { "written" };
                        println!("css: {verb}: {}", path.display());
                    }
                    if check {
                        ExitCode::FAILURE
                    } else {
                        ExitCode::SUCCESS
                    }
                }
                Err(error) => {
                    eprintln!("css: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("browser-tests") => {
            let number = match (args.get(1).map(String::as_str), args.get(2)) {
                (Some("--part"), Some(number)) => number.parse().ok(),
                _ => None,
            };
            let Some(units) = number.and_then(browser::units) else {
                eprintln!(
                    "usage: cargo xtask browser-tests --part <1 to {}>",
                    browser::PARTS.len()
                );
                return ExitCode::FAILURE;
            };
            match browser_tests(number.unwrap_or_default(), &units) {
                Ok(true) => ExitCode::SUCCESS,
                Ok(false) => ExitCode::FAILURE,
                Err(error) => {
                    eprintln!("browser-tests: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: cargo xtask css [--check] | browser-tests --part <n>");
            ExitCode::FAILURE
        }
    }
}

/// Builds the part's test programs, runs them and says what came of it. `true`: green.
fn browser_tests(number: usize, units: &[Unit]) -> io::Result<bool> {
    let files = browser::test_files(&xtask::root())?;
    let problems = browser::part_problems(&files, &browser::PARTS);
    if !problems.is_empty() {
        return Err(io::Error::other(problems.join("; ")));
    }
    let built = cargo()
        .arg("--no-run")
        .args(
            units
                .iter()
                .filter(|unit| **unit != Unit::Doc)
                .flat_map(|unit| unit.args()),
        )
        .status()?;
    if !built.success() {
        return Err(io::Error::other("the test programs did not build"));
    }
    let report = browser::run_part(units, run)?;
    tell(number, &report)?;
    Ok(report.passed())
}

/// `cargo test` of the browser tests' package, from the repository's root.
fn cargo() -> Command {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .current_dir(xtask::root())
        .args(["test", "-p", "aba-browser-tests", "--locked"]);
    command
}

/// One unit, or one test of it: its output is shown as it comes and kept.
fn run(unit: Unit, only: Option<&str>) -> io::Result<Ran> {
    let mut command = cargo();
    command.args(unit.args()).args(["--", "--color", "never"]);
    if let Some(name) = only {
        println!("browser-tests: once more alone: {unit}: {name}");
        command.args(["--exact", name]);
    }
    let mut child = command.stdout(Stdio::piped()).spawn()?;
    let mut lines = BufReader::new(child.stdout.take().expect("a piped stdout"));
    let mut output = String::new();
    let mut line = Vec::new();
    while lines.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        print!("{text}");
        io::stdout().flush()?;
        output.push_str(&text.replace("\r\n", "\n"));
        line.clear();
    }
    let ok = child.wait()?.success();
    Ok(Ran { ok, output })
}

/// The result in the log and, under GitHub Actions, as annotations, in the job's summary and as
/// the step's output `unsteady` (how many).
fn tell(number: usize, report: &Report) -> io::Result<()> {
    let actions = std::env::var_os("GITHUB_ACTIONS").is_some();
    for (kind, level, names) in [
        ("failed", "error", &report.failed),
        ("unsteady", "warning", &report.unsteady),
    ] {
        for name in names {
            if actions {
                println!("::{level} title={kind} browser test::{name}");
            } else {
                println!("browser-tests: {kind}: {name}");
            }
        }
    }
    println!(
        "browser-tests: part {number}: {} failed, {} unsteady",
        report.failed.len(),
        report.unsteady.len()
    );
    let append = |variable: &str, text: String| -> io::Result<()> {
        match std::env::var_os(variable) {
            Some(path) => OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)?
                .write_all(text.as_bytes()),
            None => Ok(()),
        }
    };
    append("GITHUB_STEP_SUMMARY", report.summary(number))?;
    append(
        "GITHUB_OUTPUT",
        format!("unsteady={}\n", report.unsteady.len()),
    )
}
