//! Private candidate contract: exact separator/portal prepared hierarchy.
//!
//! **Hypothesis:** a static-grid separator hierarchy with exact portal
//! distances can amortize repeated weighted queries without presenting an
//! approximate hierarchical route as the canonical answer.
//!
//! **Non-negotiable behavior:** preprocess an immutable validated grid and
//! account for every boundary crossing and portal stitch. Query reconstruction
//! must retain exact cost, a contiguous legal witness, invalid-input, and
//! no-path behavior; a missing portal route must fall back or report no-path
//! under the declared exact contract, never return a locally optimal fragment.
//!
//! **Evidence and promotion:** use the ordinary `grid_preprocessing` route
//! (`just test-fast grid_preprocessing`, `just clippy-target grid_preprocessing`)
//! while implementing. Promotion needs exact owner conformance
//! (`just test-grid-conformance`) plus reproducible build, retained-memory, and
//! query break-even evidence through `just bench-grid-core`. This remains
//! private: no feature, fixture, target, or separate harness route.

/// Metadata-only stub for an exact separator/portal prepared hierarchy.
///
/// It is not a public prepared surface until its source-local contract has
/// passed its promotion bar.
pub struct PreparedSeparatorPortalHierarchyStub;

impl PreparedSeparatorPortalHierarchyStub {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "static-weighted-grid/exact-separator-portal-hierarchy";
    /// First implementation step before the candidate can collect evidence.
    pub const NEXT_STEP: &str =
        "Define immutable separators, exact portal distances, and stitch reconstruction.";
}
