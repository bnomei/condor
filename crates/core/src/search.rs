//! Read paths, costs and visit counts from completed searches.
//!
//! Solvers return invalid requests and exhausted budgets as an outer `Err`.
//! [`SearchPathCost`] and [`SearchVisitStats`] expose the units and counters
//! of the underlying solver without converting between cost models.

/// The result of a completed search, with statistics in both cases.
///
/// Interpret [`Self::NoPath`] under the solver's cost and output limits.
/// For example, a route may exist but cost more than the solver can represent.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchOutcome<P, S> {
    /// The solver produced a result. Check `P` for any distinction between
    /// a complete route and a partial path.
    Found {
        /// The requested result, such as a path, a list of paths or a count.
        path: P,
        /// Work counters for the search.
        stats: S,
    },
    /// The solver returned no route for this request.
    NoPath {
        /// Work counters for the search.
        stats: S,
    },
}

impl<P, S> SearchOutcome<P, S> {
    /// Records a result and the work needed to find it.
    #[must_use]
    pub const fn found(path: P, stats: S) -> Self {
        Self::Found { path, stats }
    }

    /// Records the work done when the search returns no route.
    #[must_use]
    pub const fn no_path(stats: S) -> Self {
        Self::NoPath { stats }
    }

    /// Whether the outcome carries a result of type `P`.
    #[must_use]
    pub const fn is_found(&self) -> bool {
        matches!(self, Self::Found { .. })
    }

    /// Borrows the result of [`Self::Found`], or returns `None` for [`Self::NoPath`].
    #[must_use]
    pub const fn path(&self) -> Option<&P> {
        match self {
            Self::Found { path, .. } => Some(path),
            Self::NoPath { .. } => None,
        }
    }

    /// Work counters, even when the search returned no route.
    #[must_use]
    pub const fn stats(&self) -> &S {
        match self {
            Self::Found { stats, .. } | Self::NoPath { stats } => stats,
        }
    }
}

/// Path value that exposes the cost reported by its search domain.
///
/// The solver defines the units, such as tile entry costs or Euclidean length.
/// Implementing this trait does not imply that the path is optimal.
pub trait SearchPathCost {
    /// Cost type used by this path family (for example `f64` Euclidean length).
    type Cost;

    /// Returns the path's domain-specific traversal cost.
    fn path_cost(&self) -> Self::Cost;
}

/// Search statistics that expose an algorithm-defined node-visit count.
///
/// A visit can count a cell expansion in one solver and a jump stop in
/// another. Compare counts only when the solvers count the same work.
pub trait SearchVisitStats {
    /// Returns the number of nodes visited by the search.
    fn visited_nodes(&self) -> usize;
}

impl<P, S> SearchOutcome<P, S>
where
    P: SearchPathCost,
{
    /// Path cost when found; `None` for no-path outcomes.
    #[must_use]
    pub fn cost(&self) -> Option<P::Cost> {
        self.path().map(SearchPathCost::path_cost)
    }
}

impl<P, S> SearchOutcome<P, S>
where
    S: SearchVisitStats,
{
    /// Algorithm-defined visit count from either found or no-path stats.
    #[must_use]
    pub fn visited_nodes(&self) -> usize {
        self.stats().visited_nodes()
    }
}
