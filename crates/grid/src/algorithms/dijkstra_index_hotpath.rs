//! Private candidate contract: index-native Dijkstra hotpath for weighted grids.
//!
//! **Hypothesis:** index-native neighbor traversal and a reusable workspace can
//! reduce exact weighted-search overhead without assuming a single frontier
//! policy fits every workload.
//!
//! **Non-negotiable behavior:** preserve destination-cell traversal costs,
//! checked accumulation, and exact path-cost parity. Reuse must not leak state
//! between searches or silently change no-path and invalid-input behavior.
//!
//! **Evidence and promotion:** use the ordinary `grid_core` target
//! (`just test-fast grid_core`) while developing and retain exact parity through
//! grid conformance (`just test-grid-conformance`). Compare representative
//! weighted workload families rather than claiming universal queue-policy wins.
//! No feature, fixture, target, or separate harness route belongs to this
//! candidate.

/// Metadata-only stub for index-native neighbor traversal Dijkstra.
///
/// It is not a public [`crate::Pathfinder`] until its source-local contract has
/// passed its promotion bar.
#[allow(
    dead_code,
    reason = "private candidate is intentionally retained until promotion or discard"
)]
pub struct DijkstraIndexHotpathStub;

#[allow(
    dead_code,
    reason = "private candidate contract is intentionally retained until promotion or discard"
)]
impl DijkstraIndexHotpathStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "weighted-grid/index-hotpath";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Implement index-native neighbor traversal and reusable workspace baseline.";
}
