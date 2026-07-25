//! Private **harness** crate: fixture loaders, corpus adapters, oracle helpers, and story gates.
//!
//! Workspace-only support for Condor's test, capture, and conformance lanes. Owns embedded
//! TOML/binary fixtures under `fixtures/`, materializes them into runtime types from owner
//! crates (`condor_grid`, `condor_geometry`, `condor_navmesh`), and surfaces
//! [`CorpusError`] at the artifact boundary. Does **not** publish consumer APIs, run Criterion,
//! or write capture reports — those live in `condor-bench` and examples.
//!
//! # Module map
//!
//! | Module | Role |
//! |--------|------|
//! | [`any_angle`] | Any-angle packs, correctness witnesses, oracle-grounded baseline harness |
//! | [`atlas`] | Closed Moving AI `.map`/`.scen` loader (logical keys only) |
//! | [`benchmark_scenario_pack`] | Grid scenario packs for Criterion / capture |
//! | [`flow_field`] / [`mapf`] / [`replanning`] | Domain corpus adapters |
//! | [`navmesh`] / [`polygonal`] | Navmesh and continuous-scene corpora |
//! | [`story_gate`] | Multi-query discrimination thresholds |
//! | [`grid::generators`] | Synthetic layout mutators used by story packs |
//!
//! Never depend upward into the published facade for normal deps (dev-deps only).

#![forbid(unsafe_code)]

pub mod corpus_error;
pub use corpus_error::{ArtifactContractLocation, CorpusError};

pub mod any_angle;
pub mod atlas;
pub mod benchmark_scenario_pack;
pub mod flow_field;
pub mod grid {
    //! Synthetic grid layout helpers shared by story and flow-field materializers.
    //!
    //! Crate-internal generators only — not Moving AI atlas loaders ([`crate::atlas`]).
    pub mod generators;
}
pub mod mapf;
pub mod navmesh;
pub mod polygonal;
pub mod replanning;
pub mod story_gate;
