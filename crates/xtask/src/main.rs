//! `cargo xtask css [--check]`: writes assets/theme/00-tokens.css (once the token table
//! generates it) and assets/aba-theme.css from the partials in assets/theme/. With `--check` it
//! writes nothing and exits 1 when a file differs.

use std::process::ExitCode;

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
        _ => {
            eprintln!("usage: cargo xtask css [--check]");
            ExitCode::FAILURE
        }
    }
}
