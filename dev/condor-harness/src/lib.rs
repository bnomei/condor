//! Private harness crate for fixture loaders, oracle helpers, and conformance
//! surfaces extracted out of runtime crates.

#![forbid(unsafe_code)]

pub mod corpus_error;
pub use corpus_error::{ArtifactContractLocation, CorpusError};

pub mod any_angle;
pub mod atlas;
pub mod benchmark_scenario_pack;
pub mod flow_field;
pub mod grid {
    pub mod generators;
}
pub mod mapf;
pub mod navmesh;
pub mod polygonal;
pub mod replanning;
pub mod story_gate;
