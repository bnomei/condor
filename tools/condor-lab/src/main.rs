//! Read-only **condor-lab** binary: full-screen TUI browser or `--summary` plain-text dump.
//!
//! Default (no args) builds [`CondorLabModel::from_catalogs`] and enters the TUI. `--summary`
//! prints the same snapshot as deterministic grouped text for scripting. No network, no
//! Criterion, no artifact writes.

use std::{env, error::Error, process::ExitCode};

use condor_lab::{CondorLabApp, CondorLabModel, render_summary, run_tui};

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
