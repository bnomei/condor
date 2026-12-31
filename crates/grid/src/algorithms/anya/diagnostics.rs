//! Interval work and oracle comparisons recorded by [`super::Anya::inspect`].

/// Counters for the interval candidate, separate from [`crate::AnyAngleSearchStats`].
///
/// An interval can be proposed but never queued. The initial state counts as
/// a proposal, not as a successor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyaDiagnostics {
    /// Interval proposals before validity, dominance and priority checks.
    pub generated: usize,
    /// Accepted proposals allocated in the arena and queued for expansion.
    pub pushed: usize,
    /// Heap pops (including stale).
    pub popped: usize,
    /// Generation mismatches on pop. The append-only arena never advances a generation.
    pub stale: usize,
    /// States fully expanded for successors.
    pub expanded: usize,
    /// Candidates discarded by dominance.
    pub dominated: usize,
    /// Queued flat spans, including the initial state if accepted.
    pub flat_states: usize,
    /// Queued cone projections.
    pub cone_states: usize,
    /// Flat successors proposed at turns, regardless of parent kind.
    pub flat_successors: usize,
    /// Cone successors proposed on adjacent rows, regardless of parent kind.
    pub cone_successors: usize,
    /// Reserved split count; the interval candidate does not record splits.
    pub interval_splits: usize,
    /// Reserved merge count; the interval candidate does not record merges.
    pub interval_merges: usize,
    /// Cone projections onto adjacent rows before clipping to runs.
    pub run_projections: usize,
    /// Legal goal connections considered, including repeated probes.
    pub goal_candidates: usize,
    /// Goal connections that improved the incumbent.
    pub goal_improvements: usize,
    /// Peak open-heap size.
    pub heap_peak: usize,
    /// Approximate arena storage bytes for interval states.
    pub state_bytes: usize,
    /// Approximate storage bytes for the row-run index.
    pub run_index_bytes: usize,
    /// Candidate vertices before validation, not the oracle's path length.
    /// A direct segment records two; equal endpoints leave this at zero.
    pub path_points: usize,
    /// Segments submitted for candidate validation, even if it stops early.
    pub validation_segments: usize,
    /// One when the visibility-graph oracle ran after interval expansion.
    pub exact_supervisor_queries: usize,
    /// One if the candidate and oracle disagree on outcome or cost beyond
    /// tolerance. Different waypoints at equal cost do not count.
    pub exact_supervisor_replacements: usize,
}

/// Outcome and diagnostic counters from [`super::Anya::inspect`].
#[derive(Debug, Clone, PartialEq)]
pub struct AnyaInspection {
    /// The oracle's result when queried, otherwise the early return from inspection.
    pub result: crate::any_angle::AnyAngleSearchResult,
    /// Work performed by the candidate and its comparison with the oracle.
    pub diagnostics: AnyaDiagnostics,
}
