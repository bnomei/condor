//! Private candidate: TFS incumbent search with an exact-proof companion.
//!
//! # Hypothesis and contract
//!
//! A fast TFS-derived incumbent can guide exact polygonal search if a separate,
//! admissible proof mechanism establishes that no shorter free-space witness
//! remains. The incumbent is guidance, not evidence of optimality.
//!
//! This candidate remains an online pair-search refinement, not a second public
//! quality class. Until the proof closes, it must continue exact search or use
//! the established exact fallback; it may not expose an incumbent as a final
//! exact result.
//!
//! # Non-negotiable constraints
//!
//! - Preserve typed endpoint errors, no-path classification, Euclidean cost,
//!   and legal polyline witnesses.
//! - The proof lower bound must be admissible under the same floating geometry
//!   predicates as the produced witness.
//! - Account for incumbent generation, proof search, and fallback together;
//!   fewer TFS fractures alone is not a runtime claim.
//!
//! # Evidence and promotion
//!
//! Use `just test-fast continuous` and `just clippy-target continuous` while
//! implementing. Promotion requires exact geometry conformance
//! (`just test-geometry-conformance`) and reproducible end-to-end evidence
//! through `just bench-continuous-core`, with `just bench-continuous-stress` for
//! stress claims. This candidate creates no feature, fixture, target, or
//! separate harness route.

/// Identity and next implementation step for the private candidate.
pub struct TopologicalFractureSearchIncumbentExactProofStub;

impl TopologicalFractureSearchIncumbentExactProofStub {
    /// Stable portfolio identity for the online exact hybrid.
    pub const CANDIDATE_ID: &str = "exact-polygonal-scene/tfs-incumbent-exact-proof";
    /// Start by separating incumbent generation from a provably admissible proof bound.
    pub const NEXT_STEP: &str =
        "Define an admissible proof lower bound and exact termination after a TFS incumbent.";
}
