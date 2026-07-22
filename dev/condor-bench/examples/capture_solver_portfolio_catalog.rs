//! Capture the endorsed solver-portfolio catalog as a versioned report artifact.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor::SolverPortfolio;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct SolverPortfolioCatalogExportRow {
    use_case: &'static str,
    solver: &'static str,
    integration_surface: &'static str,
    status: &'static str,
    rationale: &'static str,
    next_step: &'static str,
}

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_output_path);
    capture_catalog(&output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

pub fn capture_catalog(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let rows = SolverPortfolio::catalog()
        .iter()
        .copied()
        .map(|recommendation| SolverPortfolioCatalogExportRow {
            use_case: recommendation.use_case().slug(),
            solver: recommendation.solver(),
            integration_surface: recommendation.integration_surface(),
            status: recommendation.status().slug(),
            rationale: recommendation.rationale(),
            next_step: recommendation.next_step(),
        })
        .collect::<Vec<_>>();

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(output_path, serde_json::to_string_pretty(&rows)?)?;
    Ok(())
}

fn default_output_path() -> PathBuf {
    Path::new("target")
        .join("condor")
        .join("solver-portfolios")
        .join("solver-portfolio-catalog-v0.json")
}
