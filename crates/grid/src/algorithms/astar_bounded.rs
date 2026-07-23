//! Private candidate contract: bounded-escape A* for the static-grid family.
//!
//! **Hypothesis:** a deterministic expansion budget with a broad-frontier escape
//! can improve bounded work without changing the canonical A* answer.
//!
//! **Non-negotiable behavior:** retain four-way shortest-path and `NoPath`
//! semantics, deterministic behavior where the existing contract requires it,
//! and an exact fallback handoff. The bounded phase must never be reported as a
//! complete result merely because its budget is exhausted.
//!
//! **Evidence and promotion:** use the ordinary `grid_core` target
//! (`just test-fast grid_core`) while developing and retain exact parity through
//! grid conformance (`just test-grid-conformance`). Performance evidence must
//! include the escape/fallback work, not just the bounded prefix. No feature,
//! fixture, target, or separate harness route belongs to this candidate.

/// Metadata-only stub for expansion-budgeted A* with exact fallback handoff.
///
/// It is not a public [`crate::Pathfinder`] until its source-local contract has
/// passed its promotion bar.
#[allow(
    dead_code,
    reason = "private candidate is intentionally retained until promotion or discard"
)]
pub struct AStarBoundedStub;

#[allow(
    dead_code,
    reason = "private candidate contract is intentionally retained until promotion or discard"
)]
impl AStarBoundedStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "static-unweighted-grid/bounded-astar-escape";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Implement deterministic expansion budget and exact fallback handoff.";
}
