//! Private candidate: rooted portal-interval search for exact navmesh routing.
//!
//! # Hypothesis and contract
//!
//! A rooted portal-interval search may remain exact on larger or more obstructed
//! meshes where an explicit portal-corner graph becomes dense. If implemented,
//! it may use the existing online lifecycle or the existing
//! [`crate::PreparedNavmeshBuilder`] lifecycle, but must not add a
//! candidate-specific public surface or test route.
//!
//! # Non-negotiable constraints
//!
//! - Successor generation and dominance pruning need a correctness argument;
//!   pruning must never discard the optimal reachable interval.
//! - Preserve endpoint validation, valid no-path classification, and a fully
//!   walkable start-to-goal witness.
//! - If it uses prepared maps, snapshots remain immutable; availability updates
//!   require a new static materialization and preprocess step.
//!
//! # Evidence and promotion
//!
//! Use `just test-fast navmesh` and `just clippy-target navmesh` while working.
//! Before promotion, require navmesh conformance (`just test-navmesh-conformance`),
//! oracle differential parity (`just test-navmesh-oracles` or one declared
//! `just test-navmesh-oracle <test>` case), and a measured scalability advantage
//! on declared stress families through `just bench-navmesh-prepared` when using
//! the prepared lifecycle. This candidate must first be integrated into that
//! existing benchmark lane; it does not create its own.
//! This candidate remains private unless all three conditions hold.

/// Identity and next implementation step for the private candidate.
///
/// The stub intentionally has no solver API while successor and dominance
/// semantics are unspecified.
pub struct TRAStarPortalIntervalSearchStub;

impl TRAStarPortalIntervalSearchStub {
    /// Stable portfolio id for the rooted portal-interval candidate.
    pub const CANDIDATE_ID: &str = "exact-navmesh-routing/C002-portal-interval-search";
    /// Establish the interval state and proof obligations before implementation.
    pub const NEXT_STEP: &str =
        "Specify rooted portal intervals plus successor and dominance invariants before search.";
}
