//! Limit search work by expansion count, elapsed time or both.
//!
//! Solvers check limits during search. Exhaustion leaves reachability unknown.
//! These limits do not bound the cost of building a prepared map.

use std::time::{Duration, Instant};

/// Independent limits for one search. Both default to unlimited.
///
/// A solver polls the budget at its own checkpoints. A duration limit does
/// not interrupt work between checks or bound the total call time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchBudget {
    /// Stop when the solver checks a count at or above this threshold.
    /// A solver that accepts the goal before checking can finish at the limit.
    pub max_expansions: Option<usize>,
    /// Elapsed time allowed from [`BudgetWatch::start`].
    pub max_duration: Option<Duration>,
}

impl SearchBudget {
    /// No expansion or wall-clock limit.
    pub const UNLIMITED: Self = Self {
        max_expansions: None,
        max_duration: None,
    };

    /// Expansion-only budget.
    #[must_use]
    pub const fn max_expansions(limit: usize) -> Self {
        Self {
            max_expansions: Some(limit),
            max_duration: None,
        }
    }

    /// Wall-clock-only budget.
    #[must_use]
    pub const fn max_duration(limit: Duration) -> Self {
        Self {
            max_expansions: None,
            max_duration: Some(limit),
        }
    }

    /// Sets [`Self::max_expansions`], preserving any duration limit.
    #[must_use]
    pub const fn with_max_expansions(mut self, limit: usize) -> Self {
        self.max_expansions = Some(limit);
        self
    }

    /// Sets [`Self::max_duration`], preserving any expansion limit.
    #[must_use]
    pub const fn with_max_duration(mut self, limit: Duration) -> Self {
        self.max_duration = Some(limit);
        self
    }

    /// Whether both caps are unset.
    #[must_use]
    pub const fn is_unlimited(&self) -> bool {
        self.max_expansions.is_none() && self.max_duration.is_none()
    }
}

/// The limit that stopped the search before it could return a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BudgetExhausted {
    /// Expansion count reached the configured [`SearchBudget::max_expansions`].
    Expansions {
        /// Configured expansion limit.
        limit: usize,
        /// Expansions performed when the limit was hit.
        expansions: usize,
    },
    /// Wall-clock time reached the configured [`SearchBudget::max_duration`].
    Duration {
        /// Configured duration limit.
        limit: Duration,
    },
}

impl std::fmt::Display for BudgetExhausted {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Expansions { limit, expansions } => write!(
                formatter,
                "search budget exhausted after {expansions} expansions (limit {limit})"
            ),
            Self::Duration { limit } => {
                write!(formatter, "search budget exhausted after {limit:?}")
            }
        }
    }
}

impl std::error::Error for BudgetExhausted {}

/// Tracks one search's deadline and checks the expansion count supplied by the solver.
///
/// Copies share the original deadline. Starting a new watch resets the timer.
#[derive(Debug, Clone, Copy)]
pub struct BudgetWatch {
    budget: SearchBudget,
    deadline: Option<Instant>,
}

impl BudgetWatch {
    /// Captures the wall-clock deadline for `budget` (if any).
    /// A deadline beyond the platform's `Instant` range cannot be reached.
    #[must_use]
    pub fn start(budget: SearchBudget) -> Self {
        let deadline = budget
            .max_duration
            .and_then(|limit| Instant::now().checked_add(limit));
        Self { budget, deadline }
    }

    /// Returns the budget this watch was started with.
    #[must_use]
    pub const fn budget(&self) -> SearchBudget {
        self.budget
    }

    /// Whether the solver can skip budget checks.
    #[must_use]
    pub const fn is_unlimited(&self) -> bool {
        self.budget.is_unlimited()
    }

    /// Checks the solver's cumulative expansion count and the current time.
    ///
    /// # Errors
    ///
    /// Returns [`BudgetExhausted::Expansions`] at or above the count limit,
    /// even if the deadline has also passed. Otherwise returns
    /// [`BudgetExhausted::Duration`] at or after the deadline.
    pub fn check(&self, expansions: usize) -> Result<(), BudgetExhausted> {
        if let Some(limit) = self.budget.max_expansions
            && expansions >= limit
        {
            return Err(BudgetExhausted::Expansions { limit, expansions });
        }
        if let (Some(deadline), Some(limit)) = (self.deadline, self.budget.max_duration)
            && Instant::now() >= deadline
        {
            return Err(BudgetExhausted::Duration { limit });
        }
        Ok(())
    }

    /// Whether the caller configured either limit, even if the deadline is out of range.
    #[must_use]
    pub const fn has_limits(&self) -> bool {
        !self.budget.is_unlimited()
    }
}

#[cfg(test)]
mod tests {
    use super::{BudgetExhausted, BudgetWatch, SearchBudget};
    use std::time::Duration;

    #[test]
    fn unlimited_watch_never_exhausts() {
        let watch = BudgetWatch::start(SearchBudget::UNLIMITED);
        assert!(watch.check(0).is_ok());
        assert!(watch.check(usize::MAX).is_ok());
    }

    #[test]
    fn expansion_limit_trips_at_limit() {
        let watch = BudgetWatch::start(SearchBudget::max_expansions(3));
        assert!(watch.check(2).is_ok());
        assert_eq!(
            watch.check(3),
            Err(BudgetExhausted::Expansions {
                limit: 3,
                expansions: 3
            })
        );
    }

    #[test]
    fn maximum_duration_preserves_the_budget_and_expansion_limit() {
        let budget = SearchBudget::max_duration(Duration::MAX);
        let watch = BudgetWatch::start(budget);
        assert_eq!(watch.budget(), budget);
        assert!(watch.has_limits());
        assert!(!watch.is_unlimited());
        assert_eq!(watch.check(usize::MAX), Ok(()));

        let mixed = BudgetWatch::start(budget.with_max_expansions(1));
        assert_eq!(mixed.check(0), Ok(()));
        assert_eq!(
            mixed.check(1),
            Err(BudgetExhausted::Expansions {
                limit: 1,
                expansions: 1,
            })
        );
    }

    #[test]
    fn duration_limit_trips_after_deadline() {
        let watch = BudgetWatch::start(SearchBudget::max_duration(Duration::from_millis(0)));
        let result = watch.check(0);
        assert!(matches!(result, Err(BudgetExhausted::Duration { .. })));
    }
}
