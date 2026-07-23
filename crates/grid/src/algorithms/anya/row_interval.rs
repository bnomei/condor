//! Private candidate contract: successor-complete row-interval Anya search.
//!
//! **Hypothesis:** a true row-interval/root-search kernel can replace the
//! oracle-supervised path only after it is independently exact. Its successor
//! representation must cover both observable and taut intervals, including
//! obstacle-boundary splitting.
//!
//! **Failure memory:** the earlier interval prototype omitted legal turning
//! connections on small discriminator grids. Local clipping or rounding patches
//! are not a promotion path; successor-kernel completeness is.
//!
//! **Evidence and promotion:** keep this private beside Anya and use the normal
//! `any_angle` route. Once focused row-interval cases exist in that established
//! target, run them with `just test-any-angle-case <filter>` while developing;
//! do not create a candidate-specific target or route.
//! Promotion requires zero mismatches against the corner-visibility oracle on
//! discriminator coverage, preserved public request/result semantics, and the
//! owner-level oracle evidence route (`just test-any-angle-oracles`). No feature,
//! fixture, target, or harness route belongs to this candidate.

/// Metadata-only stub for any-angle successor-complete interval search.
///
/// This is not a public pathfinder and must not alter [`super::Anya::search`]
/// until the module contract's promotion bar is met.
pub struct AnyaRowIntervalStub;

impl AnyaRowIntervalStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "any-angle-grid/C001-row-interval-search";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Implement successor completeness with obstacle-boundary interval splitting.";
}
