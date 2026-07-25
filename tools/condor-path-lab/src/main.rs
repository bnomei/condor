//! Condor Path Lab binary: mutable LDtk workbench for public planar solvers.

use std::{env, error::Error, process::ExitCode};

use condor_path_lab::{App, document::resolve_project_path, run_tui};

const HELP: &str = "\
condor-path-lab

USAGE:
    condor-path-lab [WORLD.LDTK]
    condor-path-lab --help

Resolves the project path from, in order:
  1. positional WORLD.LDTK
  2. CONDOR_PATH_LAB_WORLD
  3. ./world.ldtk

OPTIONS:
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
            let path = resolve_project_path(None)?;
            let app = App::open(path)?;
            run_tui(app)?;
            Ok(())
        }
        [flag] if flag == "--help" || flag == "-h" => {
            print!("{HELP}");
            Ok(())
        }
        [path] if !path.starts_with('-') => {
            let path = resolve_project_path(Some(path.as_str()))?;
            let app = App::open(path)?;
            run_tui(app)?;
            Ok(())
        }
        _ => Err(format!("unknown arguments: {}\n\n{HELP}", args.join(" ")).into()),
    }
}
