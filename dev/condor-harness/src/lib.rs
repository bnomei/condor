//! Shared fixtures, oracle comparisons, and story gates for Condor's workspace tests and benchmarks.
//!
//! Loaders turn embedded `fixtures/` data or manifests supplied by `condor-bench`
//! into runtime types from `condor_grid`, `condor_geometry`, and `condor_navmesh`.
//! They report load failures as [`CorpusError`]. Only tests depend on the
//! published `condor` facade.

#![forbid(unsafe_code)]

pub mod corpus_error;
pub use corpus_error::{ArtifactContractLocation, CorpusError};

pub mod any_angle;
pub mod atlas;
pub mod benchmark_scenario_pack;
pub mod flow_field;
/// Synthetic layouts for grid fixtures. See [`crate::atlas`] for Moving AI maps.
pub mod grid {
    pub mod generators;
}
pub mod mapf;
pub mod navmesh;
pub mod polygonal;
pub mod replanning;
pub mod story_gate;
