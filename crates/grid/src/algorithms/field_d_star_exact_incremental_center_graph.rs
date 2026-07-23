//! Private candidate contract: exact incremental center-graph engine for Field D*.
//!
//! **Hypothesis:** an exact incremental engine for the declared center-graph
//! semantics can be both a migration-safe baseline and an oracle for stencil
//! candidate work.
//!
//! **Non-negotiable behavior:** preserve exact center-graph parity and the
//! existing partial/fallback/no-path distinctions. Do not use fixture witnesses
//! to imply global continuous optimality outside that declared contract.
//!
//! **Evidence and promotion:** use the ordinary `replanning` target
//! (`just test-fast replanning`) while implementing. Promotion requires exact
//! center-graph parity, reproducible update-locality improvement over cold
//! recompute, and owner conformance (`just test-replanning-conformance`). This
//! stays private: no feature, fixture, target, or separate harness route.

/// Metadata-only stub for exact incremental center-graph replanning.
///
/// It is not a public [`crate::InterpolatedGridReplanner`] until its source-local
/// contract has passed its promotion bar.
pub struct FieldDStarExactIncrementalCenterGraphStub;

impl FieldDStarExactIncrementalCenterGraphStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str =
        "interpolated-dynamic-replanning/C003-exact-incremental-center-graph";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Implement exact center-graph repair with update-locality diagnostics.";
}
