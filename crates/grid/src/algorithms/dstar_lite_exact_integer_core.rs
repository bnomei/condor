//! Private candidate contract: exact-integer D* Lite core for dynamic replanning.
//!
//! **Hypothesis:** exact integer labels plus a generation-aware frontier can
//! preserve restart-A* outcome and cost parity across update prefixes while
//! avoiding unnecessary recomputation.
//!
//! **Non-negotiable behavior:** retain invalid-input and no-path semantics, and
//! expose queue/repair diagnostics sufficient to account for incremental work.
//! Do not reintroduce float-label ambiguity at very large integer costs or make a
//! cold no-path restart the hidden default fallback.
//!
//! **Evidence and promotion:** develop through the ordinary `replanning` target
//! (`just test-fast replanning`); promotion additionally needs restart-A* parity
//! over update prefixes and harness conformance (`just test-replanning-conformance`).
//! Measured evidence must account for total repair and fallback work. This remains
//! private: no public export, feature, fixture, or separate harness route.

/// Metadata-only stub for exact-integer incremental replanning.
///
/// It is not a public [`crate::GridReplanner`] until its source-local contract
/// has passed its promotion bar.
pub struct DStarLiteExactIntegerCoreStub;

impl DStarLiteExactIntegerCoreStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "dynamic-grid-replanning/C001-exact-integer-core";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Replace float labels with exact integer cost domain and generation-aware frontier.";
}
