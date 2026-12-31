//! Turn logical evidence IDs into local output paths without touching the filesystem.
//!
//! Callers select the directory by choosing the report or catalog resolver.
//! Both take a bare slug or strip the prefix through the first `:`. For
//! example, the report resolver maps `benchmark-report:foo` to `reports/foo.json`.
//! Inputs must be trusted path components: the resolvers do not sanitize them.

use std::{
    env,
    path::{Path, PathBuf},
};

/// Environment variable for a caller-selected generated-evidence root.
pub const OUTPUT_ROOT_ENV: &str = "CONDOR_EVIDENCE_OUTPUT_ROOT";

/// Uses `CONDOR_EVIDENCE_OUTPUT_ROOT` if set, otherwise `target/condor`
/// relative to the process working directory.
#[must_use]
pub fn output_root() -> PathBuf {
    env::var_os(OUTPUT_ROOT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/condor"))
}

/// Maps a report ID to `reports/{slug}.json` under [`output_root`].
#[must_use]
pub fn report_output_path(evidence_id: &str) -> PathBuf {
    output_root()
        .join("reports")
        .join(format!("{}.json", evidence_slug(evidence_id)))
}

/// Maps a catalog ID to `catalogs/{slug}.json` under [`output_root`].
#[must_use]
pub fn catalog_output_path(evidence_id: &str) -> PathBuf {
    output_root()
        .join("catalogs")
        .join(format!("{}.json", evidence_slug(evidence_id)))
}

fn evidence_slug(evidence_id: &str) -> &str {
    evidence_id
        .split_once(':')
        .map_or(evidence_id, |(_, slug)| slug)
}

/// Joins a supporting file's category and name to [`output_root`] without
/// stripping prefixes or adding a file extension.
#[must_use]
pub fn supporting_output_path(category: &str, file_name: impl AsRef<Path>) -> PathBuf {
    output_root().join(category).join(file_name)
}
