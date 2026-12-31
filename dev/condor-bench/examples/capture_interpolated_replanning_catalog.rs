//! Export interpolated replanning targets without replaying their traces.
//! The optional first argument sets the JSON output path.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct InterpolatedReplanningCaptureCatalogRow {
    family: &'static str,
    stage: &'static str,
    capture_target: &'static str,
    pack_id: &'static str,
    evidence_id: &'static str,
    rationale: &'static str,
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

/// Write each family's foundation and Field D* targets with their pack and evidence IDs.
pub fn capture_catalog(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let rows = InterpolatedReplanningCaptureCatalog::catalog()
        .iter()
        .copied()
        .map(|surface| InterpolatedReplanningCaptureCatalogRow {
            family: surface.family().slug(),
            stage: surface.stage().slug(),
            capture_target: surface.capture_target(),
            pack_id: surface.pack_id(),
            evidence_id: surface.evidence_id(),
            rationale: surface.rationale(),
        })
        .collect::<Vec<_>>();

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(output_path, serde_json::to_string_pretty(&rows)?)?;
    Ok(())
}

fn default_output_path() -> PathBuf {
    condor_bench::output::catalog_output_path("interpolated-replanning-capture-catalog-v0")
}
