//! Private candidate: indexed lazy reflex-visibility search for exact polygonal scenes.
//!
//! # Hypothesis and contract
//!
//! A conservative visibility index plus lazy reflex-edge generation can reduce
//! online graph construction while preserving [`crate::visibility_graph::VisibilityGraph`]
//! exactness under Condor's floating geometry predicates and the
//! [`crate::continuous::PolygonPathfinder`] endpoint contract.
//!
//! This is not a prepared public surface: it remains an online pair-search
//! candidate, is neither constructed nor re-exported, and may be discarded.
//!
//! # Non-negotiable constraints
//!
//! - Index rejection must be conservative: it must never hide a walkable edge.
//! - Invalid endpoints remain typed errors; valid but disconnected endpoints
//!   remain no-path, never a panic or a fabricated witness.
//! - Fewer visited nodes is not promotion evidence. Historical comparisons show
//!   that node count does not reliably predict runtime across solver families.
//!
//! # Evidence and promotion
//!
//! Implement the candidate beside the ordinary geometry owner route:
//! `just test-fast continuous` and `just clippy-target continuous`. Before a
//! public decision, also require geometry-corpus conformance through
//! `just test-geometry-conformance` and reproducible continuous benchmark
//! evidence through `just bench-continuous-core` and, for stress workload claims,
//! `just bench-continuous-stress`. This candidate must first be integrated into
//! those existing benchmark lanes; it does not create its own. Promotion requires
//! exact-cost/witness parity with the established solver contract and a
//! reproducible runtime win; one-shot captures do not establish either claim.

/// Identity and next implementation step for the private candidate.
///
/// The stub deliberately exposes no search API, so no caller can mistake it
/// for the established [`crate::visibility_graph::VisibilityGraph`] surface.
pub struct VisibilityGraphLazyIndexedStub;

impl VisibilityGraphLazyIndexedStub {
    /// Stable portfolio id for the exact polygonal-scene family.
    pub const CANDIDATE_ID: &str = "exact-polygonal-scene/indexed-lazy-reflex-vg";
    /// Implement a conservative index before considering exactness or timing evidence.
    pub const NEXT_STEP: &str =
        "Add conservative edge index and lazy edge generation under exact checks.";
}
