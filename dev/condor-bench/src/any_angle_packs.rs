//! Bench-owned any-angle corpus entrypoints for capture lanes.
//!
//! Holds `include_str!` ownership of the generated any-angle benchmark TOML and re-exports
//! the harness hand-authored loader so capture code depends on one bench-facing module.
//! Materialization still runs through harness generators — do not duplicate parse logic here.

use condor_harness::CorpusError;
pub use condor_harness::any_angle::load_any_angle_hand_authored_benchmark;
use condor_harness::any_angle::{AnyAngleBenchmarkPack, load_any_angle_benchmark_pack_from_str};

const GENERATED: &str = include_str!("../fixtures/any-angle/generated-benchmark.toml");

/// Loads the bench-owned generated any-angle benchmark corpus (v1 capture pack).
///
/// # Errors
///
/// Returns [`CorpusError`] when harness materialization rejects the embedded manifest.
pub fn load_any_angle_generated_benchmark() -> Result<AnyAngleBenchmarkPack, CorpusError> {
    load_any_angle_benchmark_pack_from_str(GENERATED)
}
