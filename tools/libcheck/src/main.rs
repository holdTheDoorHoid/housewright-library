//! libcheck: validator for the Housewright appliance library.
//!
//! ```text
//! libcheck                 validate every file (exit 1 on errors)
//! libcheck --strict        also fail on warnings
//! libcheck --coverage      print COVERAGE.md to stdout
//! libcheck --links [N]     re-check all URLs politely (exit 1 on dead links); N limits the count
//! libcheck --root DIR      library root (default: current directory)
//! ```
//!
//! Licensed AGPL-3.0-only (the data it checks is CC BY 4.0).

mod check;
mod coverage;
mod links;
mod model;

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut root = PathBuf::from(".");
    let (mut strict, mut cov, mut links, mut limit, mut quiet) = (false, false, false, None, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--strict" => strict = true,
            "--coverage" => cov = true,
            "--quiet" | "-q" => quiet = true,
            "--links" => links = true,
            "--limit" => limit = args.next().and_then(|n| n.parse().ok()),
            "--root" => root = args.next().map(PathBuf::from).unwrap_or(root),
            "-h" | "--help" => {
                println!("usage: libcheck [--strict] [--quiet] [--coverage] [--links [--limit N]] [--root DIR]");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("unknown argument '{other}' (try --help)");
                return ExitCode::from(2);
            }
        }
    }
    if !root.join("reference/templates.toml").exists() {
        eprintln!("{} does not look like the library root (no reference/templates.toml)", root.display());
        return ExitCode::from(2);
    }

    let (lib, rep) = check::load(&root);
    if !quiet {
        for w in &rep.warnings {
            eprintln!("warning: {w}");
        }
    }
    for e in &rep.errors {
        eprintln!("error: {e}");
    }
    if let Some(lib) = &lib {
        eprintln!(
            "libcheck: {} categories, {} brands, {} families; {} errors, {} warnings",
            lib.categories.len(),
            lib.brands.len(),
            lib.families.len(),
            rep.errors.len(),
            rep.warnings.len()
        );
    }
    let valid = rep.errors.is_empty() && !(strict && !rep.warnings.is_empty());
    let Some(lib) = lib else {
        return ExitCode::FAILURE;
    };
    if cov {
        print!("{}", coverage::render(&lib));
    }
    if links && !links::run(&lib, limit) {
        return ExitCode::FAILURE;
    }
    if valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
