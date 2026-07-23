//! Bench-owned navmesh capture scenarios.
//!
//! Owns the capture fixture `include_str!` and re-exports harness pack types so
//! [`crate::capture_benchmark_report`] depends on a single bench entry. Shared
//! materialization remains in `condor_harness::navmesh`.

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
