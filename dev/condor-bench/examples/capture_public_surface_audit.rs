//! Emit the external-facing public surface audit inventory as JSON.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::public_surface_audit::PublicSurfaceAudit;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct PublicSurfaceAuditExportRow {
    surface_name: &'static str,
    category: &'static str,
    role: &'static str,
    domain: &'static str,
    source_path: &'static str,
    primary_doc_path: &'static str,
    example_command: Option<&'static str>,
    artifact_path: Option<&'static str>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_output_path);
    capture_audit(&output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

/// Writes the public surface audit inventory JSON to `output_path`.
pub fn capture_audit(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let rows = PublicSurfaceAudit::catalog()
        .iter()
        .copied()
        .map(|row| PublicSurfaceAuditExportRow {
            surface_name: row.surface_name(),
            category: row.category().slug(),
            role: row.role().slug(),
            domain: row.domain().slug(),
            source_path: row.source_path(),
            primary_doc_path: row.primary_doc_path(),
            example_command: row.example_command(),
            artifact_path: row.artifact_path(),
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
        .join("catalogs")
        .join("public-surface-audit-v0.json")
}
