//! Inspect-mode expansion counters for the row-interval Anya candidate.
//!
//! These tallies exist only for [`super::Anya::inspect`]. They are not part of
//! public [`crate::AnyAngleSearchStats`] and must not be compared to Theta*
//! vertex-pop counts.

/// Solver-local diagnostics for row-interval Anya (inspect path only).
///
/// Public search does not fill these counters; interval generation, dominance,
/// and exact-supervisor replacement fields apply only to instrumented runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyaDiagnostics {
    pub generated: usize,
    pub pushed: usize,
    pub popped: usize,
    pub stale: usize,
    pub expanded: usize,
    pub dominated: usize,
    pub flat_states: usize,
    pub cone_states: usize,
    pub flat_successors: usize,
    pub cone_successors: usize,
    pub interval_splits: usize,
    pub interval_merges: usize,
    pub run_projections: usize,
    pub goal_candidates: usize,
    pub goal_improvements: usize,
    pub heap_peak: usize,
    pub state_bytes: usize,
    pub run_index_bytes: usize,
    pub path_points: usize,
    pub validation_segments: usize,
    /// Exact visibility-graph supervisor queries issued for this search.
    pub exact_supervisor_queries: usize,
    /// Interval candidates replaced by the exact supervisor.
    pub exact_supervisor_replacements: usize,
}

/// Instrumented Anya outcome: pathfinder result plus expansion diagnostics.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyaInspection {
    pub result: crate::any_angle::AnyAngleSearchResult,
    pub diagnostics: AnyaDiagnostics,
}
