//! Private candidate: prepared portal-corner graph for exact TRA* routing.
//!
//! # Hypothesis and contract
//!
//! A prepared portal-corner visibility graph with an exact query overlay can
//! provide global Euclidean exactness and repeated-query wins where the current
//! corridor-local refinement has no global proof. It would implement the
//! existing [`crate::PreparedNavmeshBuilder`] lifecycle: preprocess one valid
//! static mesh, then run many queries against that immutable snapshot.
//!
//! The candidate is not constructed, re-exported, or supported. Public callers
//! continue to use the waypoint-database policies in [`super::tra_star`].
//!
//! # Non-negotiable constraints
//!
//! - Preserve typed invalid-endpoint errors, valid no-path results, and a
//!   walkable witness from the requested start through the requested goal.
//! - Exact overlay and graph construction must match the harness oracle; cache
//!   policy variation alone cannot establish the missing global-proof claim.
//! - Prepared maps remain immutable snapshots. Availability changes materialize
//!   a new static mesh and require preprocessing again.
//!
//! # Evidence and promotion
//!
//! Implement under the ordinary navmesh owner route: `just test-fast navmesh`
//! and `just clippy-target navmesh`. Before a public decision, require
//! fixture-backed endpoint/walkability conformance (`just test-navmesh-conformance`),
//! exact differential evidence (`just test-navmesh-oracles` or one declared
//! `just test-navmesh-oracle <test>` case), and reproducible prepared-query
//! evidence through `just bench-navmesh-prepared`. Promotion requires zero oracle
//! mismatches and a declared preprocess/query break-even.

/// Identity and next implementation step for the private candidate.
///
/// No builder or pathfinder API exists here, so consumers cannot accidentally
/// rely on the candidate instead of the supported TRA* surface.
pub struct TRAStarPortalCornerGraphStub;

impl TRAStarPortalCornerGraphStub {
    /// Stable portfolio id while the candidate remains private.
    pub const CANDIDATE_ID: &str = "exact-navmesh-routing/C001-portal-corner-graph";
    /// Start by implementing the exact overlay on a prepared portal-corner graph.
    pub const NEXT_STEP: &str =
        "Implement prepared portal-corner visibility graph with exact overlay query.";
}
