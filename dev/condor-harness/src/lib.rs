//! Private harness crate for fixture loaders, oracle helpers, and conformance
//! surfaces extracted out of runtime crates.

#![forbid(unsafe_code)]

// Corpus code keeps the established public error and grid vocabulary while the
// facade sheds its loader modules.  This is an implementation convenience in
// a private workspace crate, not a facade re-export: callers import harness
// corpus APIs from their owning modules below.
pub use condor::*;
pub mod corpus_error;
pub use corpus_error::CorpusError;

pub mod any_angle;
pub mod atlas;
pub mod benchmark_scenario_pack;
pub mod flow_field;
pub mod grid {
    pub mod generators;
}
pub mod mapf;
pub mod navmesh;
pub mod replanning;
pub mod story_gate;
