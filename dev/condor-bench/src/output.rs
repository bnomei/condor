//! Generated-evidence output-root resolution.
//!
//! Catalogs retain logical evidence identifiers (`benchmark-report:…`, catalog ids).
//! Capture and seed commands resolve those identifiers at the filesystem boundary,
//! defaulting to ignored `target/condor/{reports,catalogs}` and allowing
//! [`OUTPUT_ROOT_ENV`] (`CONDOR_EVIDENCE_OUTPUT_ROOT`) as an explicit override.
//!
//! Not a catalog of what evidence exists — only path construction for writers.

use std::{
    env,
    path::{Path, PathBuf},
};

/// Environment variable for a caller-selected generated-evidence root.
pub const OUTPUT_ROOT_ENV: &str = "CONDOR_EVIDENCE_OUTPUT_ROOT";

/// Returns the explicit output root or the ignored local default.
#[must_use]
pub fn output_root() -> PathBuf {
    env::var_os(OUTPUT_ROOT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/condor"))
}

/// Resolves a logical report identifier at the generated-output boundary.
#[must_use]
pub fn report_output_path(evidence_id: &str) -> PathBuf {
    output_root()
        .join("reports")
        .join(format!("{}.json", evidence_slug(evidence_id)))
}

/// Resolves a logical catalog identifier at the generated-output boundary.
#[must_use]
pub fn catalog_output_path(evidence_id: &str) -> PathBuf {
    output_root()
        .join("catalogs")
        .join(format!("{}.json", evidence_slug(evidence_id)))
}

/// Returns the filesystem slug from a logical evidence identifier.
///
/// Catalog rows retain category-qualified identifiers such as
/// `benchmark-report:foo`; the generated-output boundary deliberately omits
/// that logical category because the resolver already selects the directory.
fn evidence_slug(evidence_id: &str) -> &str {
    evidence_id
        .split_once(':')
        .map_or(evidence_id, |(_, slug)| slug)
}

/// Resolves a non-JSON generated-evidence file beneath the local output root.
///
/// Capture and seed commands use this only for generated notes or supporting
/// Criterion fixtures. JSON catalogs and reports should use their dedicated
/// resolvers above so their output kind stays explicit at the boundary.
#[must_use]
pub fn supporting_output_path(category: &str, file_name: impl AsRef<Path>) -> PathBuf {
    output_root().join(category).join(file_name)
}
