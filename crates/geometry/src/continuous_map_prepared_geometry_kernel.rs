//! Private candidate: prepared geometry kernel for fixed-source polygonal maps.
//!
//! # Hypothesis and contract
//!
//! A prepared scene-geometry kernel with a direct source-to-goal incumbent can
//! improve repeated-query work while preserving the exact Euclidean path cost
//! and witness contract of [`crate::shortest_path_map::ContinuousShortestPathMap`]
//! for one source on one immutable, validated scene.
//!
//! The candidate is private and unconstructed. It must not expand the prepared
//! contract to arbitrary changing start-goal pairs or expose a second public
//! preprocessing surface.
//!
//! # Non-negotiable constraints
//!
//! - The prepared scene is an immutable validated snapshot; changing geometry
//!   requires a new preprocess step.
//! - Source and goal validation, no-path classification, path witness, and
//!   Euclidean cost semantics must remain identical to the established map.
//! - One-shot timing captures are not benchmark authority. A promotion claim
//!   needs a reproducible multi-goal workload and a declared break-even.
//!
//! # Evidence and promotion
//!
//! Use the ordinary geometry owner route during implementation:
//! `just test-fast continuous` and `just clippy-target continuous`. Before a
//! public decision, require `just test-geometry-conformance` plus reproducible
//! repeated-query evidence through `just bench-continuous-core` and, for stress
//! workload claims, `just bench-continuous-stress`. This candidate must first be
//! integrated into those existing benchmark lanes; it does not create its own.
//! Promote only when exact cost/witness parity is established and the
//! preprocess/query break-even is explicit for the measured workload.

/// Identity and next implementation step for the private candidate.
///
/// The stub has no builder or query API, preserving one supported fixed-source
/// surface until a promotion decision.
pub struct ContinuousMapPreparedGeometryKernelStub;

impl ContinuousMapPreparedGeometryKernelStub {
    /// Stable portfolio id for the repeated polygonal fixed-source family.
    pub const CANDIDATE_ID: &str = "repeated-polygonal-fixed-source/prepared-geometry-kernel";
    /// Start with the immutable geometry kernel and direct-incumbent query path.
    pub const NEXT_STEP: &str =
        "Build prepared scene geometry kernel with direct source-goal incumbent path.";
}
