//! Bench-owned prepared-grid multi-query scale corpus.
//!
//! Capture-only scenario pack for prepared-grid growth / multi-query scale evidence.
//! Bytes live under `fixtures/grid/prepared-scale-benchmark.toml`; parsing uses the harness
//! scenario-pack materializer. Not a default CI story family — opt-in capture/scale lane.

use condor_harness::CorpusError;
use condor_harness::benchmark_scenario_pack::{BenchmarkScenarioPack, load_scenario_pack_from_str};

const PREP_GRID_SCALE_MANIFEST: &str =
    include_str!("../fixtures/grid/prepared-scale-benchmark.toml");

/// Loads the capture-only prepared-grid multi-query scale corpus.
///
/// # Errors
///
/// Returns [`CorpusError`] when the embedded manifest fails harness materialization.
pub fn load_prep_grid_scale_pack() -> Result<BenchmarkScenarioPack, CorpusError> {
    load_scenario_pack_from_str(PREP_GRID_SCALE_MANIFEST)
}
