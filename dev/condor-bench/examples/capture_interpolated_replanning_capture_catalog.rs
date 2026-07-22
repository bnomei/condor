//! Emit the interpolated replanning capture/report catalog as JSON.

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
    artifact_path: &'static str,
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

/// Writes the interpolated replanning capture catalog JSON to `output_path`.
pub fn capture_catalog(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let rows = InterpolatedReplanningCaptureCatalog::catalog()
        .iter()
        .copied()
        .map(|surface| InterpolatedReplanningCaptureCatalogRow {
            family: surface.family().slug(),
            stage: surface.stage().slug(),
            capture_target: surface.capture_target(),
            pack_id: surface.pack_id(),
            artifact_path: surface.artifact_path(),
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
    Path::new("target").join("condor")
        .join("replanning")
        .join("interpolated-replanning-capture-catalog-v0.json")
}
