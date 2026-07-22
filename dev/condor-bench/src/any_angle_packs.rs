//! Bench-owned generated any-angle corpora.

use condor_harness::CorpusError;
pub use condor_harness::any_angle::load_any_angle_hand_authored_benchmark;
use condor_harness::any_angle::{AnyAngleBenchmarkPack, load_any_angle_benchmark_pack_from_str};

const GENERATED: &str = include_str!("../fixtures/any-angle/generated-benchmark.toml");

/// Loads the generated any-angle benchmark corpus.
pub fn load_any_angle_generated_benchmark() -> Result<AnyAngleBenchmarkPack, CorpusError> {
    load_any_angle_benchmark_pack_from_str(GENERATED)
}
