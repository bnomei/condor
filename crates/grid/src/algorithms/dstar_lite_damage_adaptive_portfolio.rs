//! Private candidate contract: damage-adaptive incremental replanning portfolio.
//!
//! **Hypothesis:** deterministic dispatch between incremental repair and restart
//! exact search can improve adverse update batches while preserving exactness.
//!
//! **Non-negotiable behavior:** dispatch criteria must be explicit and
//! deterministic. Every route, including fallback, remains answer-equivalent to
//! the exact baseline; total-work accounting includes classification, repair,
//! restart, and fallback work.
//!
//! **Evidence and promotion:** use the ordinary `replanning` target
//! (`just test-fast replanning`) while implementing. Promotion requires held-out
//! validation of dispatch criteria, exact-oracle parity, and owner conformance
//! (`just test-replanning-conformance`). This stays private beside D* Lite: no
//! feature, fixture, target, or separate harness route.

/// Metadata-only stub for deterministic incremental-versus-restart dispatch.
///
/// It is not a public [`crate::GridReplanner`] until its source-local contract
/// has passed its promotion bar.
pub struct DStarLiteDamageAdaptivePortfolioStub;

impl DStarLiteDamageAdaptivePortfolioStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "dynamic-grid-replanning/C002-damage-adaptive-portfolio";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Define deterministic damage classification and account for every fallback route.";
}
