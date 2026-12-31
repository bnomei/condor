//! Hand-authored and generated v1 any-angle packs for benchmarks and capture.
//!
//! The harness embeds the hand-authored manifest and parses both packs.
//! The generated pack uses `generated-benchmark.toml` embedded here at compile time.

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
