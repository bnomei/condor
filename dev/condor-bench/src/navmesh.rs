//! Bench-owned navmesh capture scenarios.

pub use condor_harness::navmesh::{NavmeshBenchmarkPack, NavmeshBenchmarkScenario};

/// Loads the bench-owned navmesh scenario pack.
pub fn load_navmesh_benchmark_pack() -> Result<NavmeshBenchmarkPack, condor_harness::CorpusError> {
    condor_harness::navmesh::load_navmesh_benchmark_pack_from_str(include_str!(
        "../fixtures/navmesh/benchmark.toml"
    ))
}
