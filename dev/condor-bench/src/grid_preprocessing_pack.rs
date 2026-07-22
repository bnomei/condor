//! Bench-owned prepared-grid scale corpus.

use condor_harness::CorpusError;
use condor_harness::benchmark_scenario_pack::{BenchmarkScenarioPack, load_scenario_pack_from_str};

const PREP_GRID_SCALE_MANIFEST: &str =
    include_str!("../fixtures/grid/prepared-scale-benchmark.toml");

/// Loads the capture-only prepared-grid multi-query scale corpus.
pub fn load_prep_grid_scale_pack() -> Result<BenchmarkScenarioPack, CorpusError> {
    load_scenario_pack_from_str(PREP_GRID_SCALE_MANIFEST)
}
