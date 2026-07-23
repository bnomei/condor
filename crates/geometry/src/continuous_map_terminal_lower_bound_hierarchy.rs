//! Private candidate: lower-bound terminal hierarchy for fixed-source maps.
//!
//! # Hypothesis and contract
//!
//! A hierarchy of admissible lower bounds over source-rooted terminal regions
//! can reject uncompetitive terminals before exact visibility work, improving
//! repeated fixed-source queries without changing map semantics.
//!
//! This is an internal acceleration of the established fixed-source map, not a
//! separate approximate map. Every accepted terminal still needs an exact
//! source-to-terminal distance plus a walkable terminal-to-goal segment.
//!
//! # Non-negotiable constraints
//!
//! - Bounds must be admissible under the same Euclidean and walkability
//!   predicates as [`crate::shortest_path_map`].
//! - A pruned terminal may not hide the exact optimum; uncertainty must retain
//!   the terminal or invoke the exact scan.
//! - Immutable scene/source identity, endpoint validation, no-path, and path
//!   witness behavior remain identical to the supported prepared map.
//!
//! # Evidence and promotion
//!
//! Use `just test-fast continuous` and `just clippy-target continuous` while
//! implementing. Promotion requires `just test-geometry-conformance` and
//! reproducible repeated-query evidence through `just bench-continuous-core`;
//! use `just bench-continuous-stress` for stress claims. This candidate creates
//! no feature, fixture, target, or separate harness route.

/// Identity and next implementation step for the private candidate.
pub struct ContinuousMapTerminalLowerBoundHierarchyStub;

impl ContinuousMapTerminalLowerBoundHierarchyStub {
    /// Stable portfolio identity for fixed-source terminal pruning.
    pub const CANDIDATE_ID: &str = "repeated-polygonal-fixed-source/terminal-lower-bound-hierarchy";
    /// Start with an admissible terminal bound and exact fallback scan.
    pub const NEXT_STEP: &str =
        "Define admissible terminal-region bounds with exact-scan fallback on ambiguity.";
}
