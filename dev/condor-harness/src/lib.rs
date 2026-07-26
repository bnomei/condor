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

/// Fixture and pack load failures with optional artifact location.
pub mod corpus_error;
pub use corpus_error::{ArtifactContractLocation, CorpusError};

/// Any-angle packs, correctness witnesses, and oracle-grounded baseline harness.
pub mod any_angle;
/// Closed Moving AI `.map`/`.scen` loader keyed by logical atlas ids.
pub mod atlas;
/// Grid scenario packs shared by Criterion and capture lanes.
pub mod benchmark_scenario_pack;
/// Flow-field story corpus adapter.
pub mod flow_field;
/// Synthetic grid layout helpers (not Moving AI atlas loaders).
pub mod grid {
    //! Synthetic grid layout helpers shared by story and flow-field materializers.
    //!
    //! Crate-internal generators only — not Moving AI atlas loaders ([`crate::atlas`]).

    /// Procedural layout mutators used by story and flow-field packs.
    pub mod generators;
}
/// MAPF fixture pack materialization.
pub mod mapf;
/// Navmesh fixture and dynamic-update trace corpora.
pub mod navmesh;
/// Build-time Path Lab corpus IR emitter (stdout JSONL; no LDtk dependency).
pub mod path_lab_export;
/// Continuous polygonal scene pack loaders.
pub mod polygonal;
/// Replanning and interpolated-trace pack loaders.
pub mod replanning;
/// Multi-query discrimination thresholds for story gates.
pub mod story_gate;
