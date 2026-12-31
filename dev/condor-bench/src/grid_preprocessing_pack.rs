//! Multi-query scale scenarios for prepared-grid captures and inspection.
//! The harness builds the scenarios from `prepared-scale-benchmark.toml`
//! embedded at compile time, without reading a fixture at capture time.

use condor_harness::CorpusError;
use condor_harness::benchmark_scenario_pack::{BenchmarkScenarioPack, load_scenario_pack_from_str};

const PREP_GRID_SCALE_MANIFEST: &str =
    include_str!("../fixtures/grid/prepared-scale-benchmark.toml");

/// Materializes the prepared-grid scale pack independently of the lab story packs.
///
/// # Errors
///
/// Returns [`CorpusError`] when the embedded manifest fails harness materialization.
pub fn load_prep_grid_scale_pack() -> Result<BenchmarkScenarioPack, CorpusError> {
    load_scenario_pack_from_str(PREP_GRID_SCALE_MANIFEST)
}
