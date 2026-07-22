//! Emit the public consumer surface discovery index as JSON.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::consumer_surface_index::ConsumerSurfaceIndex;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct ConsumerSurfaceIndexRow {
    packet_id: &'static str,
    domain: &'static str,
    kind: &'static str,
    doc_path: &'static str,
    rust_entrypoint: Option<&'static str>,
    example_command: Option<&'static str>,
    artifact_path: Option<&'static str>,
    rationale: &'static str,
}

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_output_path);
    capture_index(&output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

/// Writes the consumer surface index catalog JSON to `output_path`.
pub fn capture_index(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let rows = ConsumerSurfaceIndex::catalog()
        .iter()
        .copied()
        .map(|entry| ConsumerSurfaceIndexRow {
            packet_id: entry.packet_id(),
            domain: entry.domain().slug(),
            kind: entry.kind().slug(),
            doc_path: entry.doc_path(),
            rust_entrypoint: entry.rust_entrypoint(),
            example_command: entry.example_command(),
            artifact_path: entry.artifact_path(),
            rationale: entry.rationale(),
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
        .join("catalogs")
        .join("consumer-surface-index-v0.json")
}
