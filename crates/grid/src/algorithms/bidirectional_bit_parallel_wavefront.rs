//! Private candidate contract: bit-parallel bidirectional wavefront search.
//!
//! **Hypothesis:** packed frontier expansion from both endpoints can reduce
//! unit-cost four-connected search work on wide static grids while retaining
//! the canonical shortest-path answer.
//!
//! **Non-negotiable behavior:** word boundaries, frontier meeting, parent
//! reconstruction, and disconnected grids must retain BFS-equivalent cost,
//! witness, no-path, and deterministic behavior. Packed operations must never
//! turn diagonal adjacency, bit leakage, or a partial meeting into a path.
//!
//! **Failure memory:** relaxed cardinal JPS branch skipping previously accepted
//! an invalid route of cost `472` where the exact answer was `400`. This
//! candidate must not inherit relaxed pruning or skip rules without a proof of
//! complete cardinal successor coverage.
//!
//! **Evidence and promotion:** use the ordinary `grid_core` route
//! (`just test-fast grid_core`, `just clippy-target grid_core`) while
//! implementing, then require exact owner conformance
//! (`just test-grid-conformance`) and reproducible end-to-end evidence through
//! `just bench-grid-core`. This remains private: no feature, fixture, target,
//! or separate harness route.

/// Metadata-only stub for packed bidirectional unit-cost wavefront search.
///
/// It is not a public [`crate::Pathfinder`] until its source-local contract has
/// passed its promotion bar.
pub struct BidirectionalBitParallelWavefrontStub;

impl BidirectionalBitParallelWavefrontStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "static-unweighted-grid/bit-parallel-bidirectional-wavefront";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Implement packed four-connected frontiers and exact meeting-path reconstruction.";
}
