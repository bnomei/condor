//! Export the public API and documentation inventory to `public-surface-audit-v0.json`
//! or the path supplied as the first argument.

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
    evidence_id: Option<&'static str>,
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

/// Write source and documentation paths alongside each surface's category, role and domain.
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
            evidence_id: row.evidence_id(),
        })
        .collect::<Vec<_>>();

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(output_path, serde_json::to_string_pretty(&rows)?)?;
    Ok(())
}

fn default_output_path() -> PathBuf {
    condor_bench::output::catalog_output_path("public-surface-audit-v0")
}
