//! Private candidate contract: fixed-goal reverse distance field for weighted grids.
//!
//! **Hypothesis:** one reverse exact-distance preprocess from an immutable goal
//! can amortize many start queries on one static weighted grid.
//!
//! **Non-negotiable behavior:** the prepared snapshot must bind grid costs,
//! blocked cells, and goal identity. Reverse labels must use the established
//! destination-cell cost model, and each query must preserve exact path cost,
//! witness, invalid-input, and no-path behavior. Stale geometry or costs require
//! rebuilding; they may not silently reuse an old field.
//!
//! **Evidence and promotion:** use the ordinary `grid_preprocessing` route
//! (`just test-fast grid_preprocessing`, `just clippy-target grid_preprocessing`)
//! while implementing. Promotion needs exact owner conformance
//! (`just test-grid-conformance`) and reproducible preprocess-plus-query
//! break-even evidence through `just bench-grid-core`. This remains private: no
//! feature, fixture, target, or separate harness route.

/// Metadata-only stub for a source-queryable reverse exact-distance field.
///
/// It is not a public prepared surface until its source-local contract has
/// passed its promotion bar.
pub struct FixedGoalReverseDistanceFieldStub;

impl FixedGoalReverseDistanceFieldStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "static-weighted-grid/fixed-goal-reverse-distance-field";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Build an immutable fixed-goal reverse field with exact start-query reconstruction.";
}
