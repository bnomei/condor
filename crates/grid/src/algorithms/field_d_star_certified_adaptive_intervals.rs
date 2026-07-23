//! Private candidate contract: certified adaptive intervals for Field D*.
//!
//! **Hypothesis:** adaptive intervals with explicit lower/upper-bound
//! certificates can provide a quality-governed mode without overstating
//! boundedness.
//!
//! **Non-negotiable behavior:** each result must carry reproducibly checkable
//! bounds and remain clearly distinct from exact quality classes. It must never
//! silently replace the supported [`crate::algorithms::field_d_star::FieldDStar`]
//! or [`crate::InterpolatedGridReplanner`] surfaces.
//!
//! **Evidence and promotion:** use the ordinary `replanning` target
//! (`just test-fast replanning`) while implementing. Promotion requires
//! reproducible certificate checks, preserved partial/fallback/no-path semantics,
//! and owner conformance (`just test-replanning-conformance`). This stays private:
//! no feature, fixture, target, or separate harness route.

/// Metadata-only stub for bound-bearing adaptive interpolation intervals.
///
/// It is not a public [`crate::InterpolatedGridReplanner`] until its source-local
/// contract has passed its promotion bar.
pub struct FieldDStarCertifiedAdaptiveIntervalsStub;

impl FieldDStarCertifiedAdaptiveIntervalsStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str =
        "interpolated-dynamic-replanning/C002-certified-adaptive-intervals";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Define bound-bearing output and a reproducible certificate checker.";
}
