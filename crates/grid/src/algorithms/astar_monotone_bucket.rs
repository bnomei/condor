//! Private candidate contract: monotone-bucket A* for static unweighted grids.
//!
//! **Hypothesis:** a bounded, monotone `f`-cost bucket frontier can reduce
//! priority-queue overhead on four-connected unit-cost grids without changing
//! canonical A* results.
//!
//! **Non-negotiable behavior:** preserve the established A* path-cost, no-path,
//! invalid-input, and deterministic tie behavior. Bucket rollover and stale
//! entries must not alter when a goal is settled or make a bounded frontier an
//! implicit approximation mode.
//!
//! **Failure memory:** an indexed decrease-key A* previously regressed the
//! fast static scenarios. Do not promote a more elaborate frontier merely by
//! reducing duplicate entries; compare complete end-to-end work against the
//! existing A* baseline.
//!
//! **Evidence and promotion:** use the ordinary `grid_core` route
//! (`just test-fast grid_core`, `just clippy-target grid_core`) while
//! implementing, then require exact owner conformance
//! (`just test-grid-conformance`) and reproducible end-to-end evidence through
//! `just bench-grid-core`. This remains private: no feature, fixture, target,
//! or separate harness route.

/// Metadata-only stub for a monotone-bucket A* frontier.
///
/// It is not a public [`crate::Pathfinder`] until its source-local contract has
/// passed its promotion bar.
pub struct AStarMonotoneBucketStub;

impl AStarMonotoneBucketStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "static-unweighted-grid/monotone-bucket-astar";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Implement unit-cost monotone buckets with canonical A* tie and stale-entry semantics.";
}
