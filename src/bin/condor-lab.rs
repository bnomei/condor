//! Read-only Condor Lab binary: TUI browser or `--summary` plain-text dump.
//!
//! # Modes
//!
//! | Invocation | Behavior |
//! |------------|----------|
//! | `condor-lab` | Full-screen TUI over [`condor::condor_lab::CondorLabModel`] |
//! | `condor-lab --summary` | Deterministic text summary to stdout |
//! | `condor-lab --help` | Usage text |
//!
//! Exit code 2 on argument or catalog-build errors.

use std::{env, error::Error, process::ExitCode};

use condor::condor_lab::{CondorLabApp, CondorLabModel, render_summary, run_tui};

const HELP: &str = "\
condor-lab

USAGE:
    condor-lab [--summary]

OPTIONS:
    --summary    Print a deterministic read-only summary
    -h, --help   Print this help
";

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: impl IntoIterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let args = args.into_iter().collect::<Vec<_>>();

    match args.as_slice() {
        [] => {
            let model = CondorLabModel::from_catalogs()?;
            run_tui(CondorLabApp::new(model))?;
            Ok(())
        }
        [flag] if flag == "--summary" => {
            let model = CondorLabModel::from_catalogs()?;
            print!("{}", render_summary(&model));
            Ok(())
        }
        [flag] if flag == "--help" || flag == "-h" => {
            print!("{HELP}");
            Ok(())
        }
        _ => Err(format!("unknown arguments: {}\n\n{HELP}", args.join(" ")).into()),
    }
}
