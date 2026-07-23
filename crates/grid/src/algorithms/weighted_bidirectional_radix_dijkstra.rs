//! Private candidate contract: bidirectional radix-queue Dijkstra for weighted grids.
//!
//! **Hypothesis:** monotone radix frontiers from both endpoints can reduce
//! integer-weighted search overhead when reverse relaxation is made explicit.
//!
//! **Non-negotiable behavior:** backward relaxation must charge the same
//! destination-cell traversal costs as the forward contract, and the meeting
//! rule must preserve checked accumulation, exact cost, path witness, no-path,
//! and invalid-input semantics. A queue threshold or one-sided early exit is
//! not a correctness proof.
//!
//! **Evidence and promotion:** use the ordinary `grid_core` route
//! (`just test-fast grid_core`, `just clippy-target grid_core`) while
//! implementing, then require exact owner conformance
//! (`just test-grid-conformance`) and reproducible weighted end-to-end evidence
//! through `just bench-grid-core`. This remains private: no feature, fixture,
//! target, or separate harness route.

/// Metadata-only stub for exact weighted bidirectional radix Dijkstra.
///
/// It is not a public [`crate::Pathfinder`] until its source-local contract has
/// passed its promotion bar.
pub struct WeightedBidirectionalRadixDijkstraStub;

impl WeightedBidirectionalRadixDijkstraStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "weighted-grid/bidirectional-radix-dijkstra";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Define reverse destination-cost relaxation and exact bidirectional termination.";
}
