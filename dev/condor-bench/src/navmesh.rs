//! Shared scenarios for direct and prepared navmesh benchmarks and report capture.
//! The harness parses the same embedded `navmesh/benchmark.toml` for each caller.

pub use condor_harness::navmesh::{NavmeshBenchmarkPack, NavmeshBenchmarkScenario};

/// Loads the bench-owned navmesh benchmark pack for capture.
///
/// # Errors
///
/// Returns [`condor_harness::CorpusError`] when the embedded manifest fails harness parsing.
pub fn load_navmesh_benchmark_pack() -> Result<NavmeshBenchmarkPack, condor_harness::CorpusError> {
    condor_harness::navmesh::load_navmesh_benchmark_pack_from_str(include_str!(
        "../fixtures/navmesh/benchmark.toml"
    ))
}
