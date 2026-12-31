//! Private D* Lite candidate that selects repair or restart by edit count.
//!
//! After initialization, each `replan` also runs [`AStar`] on the portfolio's
//! snapshot. If both searches complete but disagree on path presence or cost,
//! the portfolio returns the A* result. It does not compare routes or visits.

use crate::{
    algorithms::{astar::AStar, dstar_lite_exact_integer_core::DStarLiteExactIntegerCore},
    grid::{Cell, Grid, GridEditError},
    point::Point,
    replanning::GridReplanner,
    search::{Pathfinder, SearchRequest, SearchResult},
};

/// Edits at or below this count use incremental repair; above uses cold restart.
const INCREMENTAL_DAMAGE_THRESHOLD: usize = 2;

/// Dispatch decision, independent of whether the search found a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortfolioRoute {
    /// Called the integer core's `replan`, which can itself restart.
    IncrementalExact,
    /// Called the integer core's `initialize` directly.
    RestartExact,
    /// Returned the A* outcome and attempted to reinitialize the core.
    RestartAStarFallback,
}

/// Mirrors edits into a grid snapshot and the integer replanner.
///
/// Damage counts edits accepted by the snapshot, including repeated writes
/// to the same cell. Successful initialization resets the count, and each
/// replan consumes the batch even when the search fails.
pub struct DStarLiteDamageAdaptivePortfolio {
    core: DStarLiteExactIntegerCore,
    grid: Grid,
    request: SearchRequest,
    initialized: bool,
    pending_damage: usize,
    last_route: Option<PortfolioRoute>,
}

impl DStarLiteDamageAdaptivePortfolio {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "dynamic-grid-replanning/C002-damage-adaptive-portfolio";

    /// Creates an uninitialized portfolio; call [`GridReplanner::initialize`] before replan.
    #[must_use]
    pub fn new() -> Self {
        Self {
            core: DStarLiteExactIntegerCore::new(),
            grid: Grid::new(1, 1).expect("grid dimensions are valid"),
            request: SearchRequest::new(Point::new(0, 0), Point::new(0, 0)),
            initialized: false,
            pending_damage: 0,
            last_route: None,
        }
    }

    /// Last dispatch decision, or `None` before the first successful initialization.
    #[must_use]
    pub fn last_route(&self) -> Option<PortfolioRoute> {
        self.last_route
    }

    fn cold_astar(&self) -> SearchResult {
        AStar.search(&self.grid, self.request)
    }
}

impl Default for DStarLiteDamageAdaptivePortfolio {
    fn default() -> Self {
        Self::new()
    }
}

impl GridReplanner for DStarLiteDamageAdaptivePortfolio {
    fn name(&self) -> &'static str {
        "dstar-lite-damage-adaptive"
    }

    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult {
        // A rejected request keeps the old snapshot and its pending edits.
        // A completed NoPath search still establishes a new snapshot.
        let outcome = self.core.initialize(grid, request)?;
        self.grid = grid.clone();
        self.request = request;
        self.initialized = true;
        self.pending_damage = 0;
        self.last_route = Some(PortfolioRoute::RestartExact);
        Ok(outcome)
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if self.grid.set_cell(point, cell).is_err() {
            return;
        }
        self.pending_damage = self.pending_damage.saturating_add(1);
        self.core.update_cell(point, cell);
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        self.grid.set_traversal_cost(point, cost)?;
        self.pending_damage = self.pending_damage.saturating_add(1);
        self.core.update_cost(point, cost)?;
        Ok(())
    }

    fn replan(&mut self) -> SearchResult {
        if !self.initialized {
            return crate::search::not_found(0);
        }

        let damage = self.pending_damage;
        self.pending_damage = 0;

        let (route, result) = if damage <= INCREMENTAL_DAMAGE_THRESHOLD {
            (PortfolioRoute::IncrementalExact, self.core.replan())
        } else {
            let grid = self.grid.clone();
            let request = self.request;
            (
                PortfolioRoute::RestartExact,
                self.core.initialize(&grid, request),
            )
        };

        // A* errors leave the core result intact. A core error is replaced
        // only when A* actually found a path.
        let astar = self.cold_astar();
        let needs_fallback = match (&result, &astar) {
            (Ok(cand), Ok(base)) if cand.is_found() != base.is_found() => true,
            (Ok(cand), Ok(base)) if cand.is_found() && base.is_found() => {
                cand.cost() != base.cost()
            }
            (Err(_), Ok(base)) if base.is_found() => true,
            _ => false,
        };

        if needs_fallback {
            self.last_route = Some(PortfolioRoute::RestartAStarFallback);
            let grid = self.grid.clone();
            let request = self.request;
            let _ = self.core.initialize(&grid, request);
            return astar;
        }

        self.last_route = Some(route);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{DStarLiteDamageAdaptivePortfolio, PortfolioRoute};
    use crate::{
        algorithms::{astar::AStar, dstar_lite_exact_integer_core::DStarLiteExactIntegerCore},
        grid::{Cell, Grid, GridEditError},
        point::Point,
        replanning::GridReplanner,
        search::{GridSearchError, Pathfinder, SearchRequest},
    };

    #[test]
    fn rejected_replacement_and_cost_edit_leave_the_original_route_intact() {
        let original = Grid::try_from_rows([".#", ".."]).expect("grid");
        let replacement = Grid::try_from_rows(["..", "##"]).expect("grid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(1, 1));
        let blocked = Point::new(1, 0);
        let mut portfolio = DStarLiteDamageAdaptivePortfolio::new();
        let initial = portfolio.initialize(&original, request).expect("valid");
        assert_eq!(initial.cost(), Some(2));

        assert_eq!(
            portfolio.initialize(&replacement, request),
            Err(GridSearchError::InvalidGoal {
                point: request.goal
            })
        );
        assert_eq!(
            portfolio.update_cost(blocked, 7),
            Err(GridEditError::BlockedCell { point: blocked })
        );
        // Opening the goal would make the rejected grid routable via the other cell.
        portfolio.update_cell(request.goal, Cell::Open);
        let result = portfolio.replan().expect("valid");
        assert_eq!(result.cost(), Some(2));
        assert_eq!(result.path(), initial.path());
        assert_eq!(
            portfolio.last_route(),
            Some(PortfolioRoute::IncrementalExact)
        );
    }

    #[test]
    fn rejected_request_preserves_pending_damage_after_no_path() {
        let grid = Grid::try_from_rows([".#."]).expect("grid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let middle = Point::new(1, 0);
        let mut portfolio = DStarLiteDamageAdaptivePortfolio::new();
        let initial = portfolio.initialize(&grid, request).expect("valid");
        assert!(!initial.is_found());

        portfolio.update_cell(middle, Cell::Open);
        portfolio.update_cost(middle, 3).expect("opened cell");
        let invalid = SearchRequest::new(request.start, middle);
        assert_eq!(
            portfolio.initialize(&grid, invalid),
            Err(GridSearchError::InvalidGoal { point: middle })
        );

        // The third accepted edit must restart on the edited grid and original goal.
        portfolio.update_cost(request.goal, 2).expect("open goal");
        assert_eq!(portfolio.replan().expect("valid").cost(), Some(5));
        assert_eq!(portfolio.last_route(), Some(PortfolioRoute::RestartExact));
    }

    #[test]
    fn every_dispatch_route_answer_equivalent_to_exact_baseline() {
        let mut grid = Grid::new(20, 20).expect("grid");
        let request = SearchRequest::new(Point::new(1, 10), Point::new(18, 10));

        let mut portfolio = DStarLiteDamageAdaptivePortfolio::new();
        let mut exact = DStarLiteExactIntegerCore::new();
        let p_init = portfolio.initialize(&grid, request).expect("valid");
        let e_init = exact.initialize(&grid, request).expect("valid");
        assert_eq!(p_init.cost(), e_init.cost());
        assert_eq!(
            p_init.cost(),
            AStar.search(&grid, request).expect("valid").cost()
        );

        portfolio.update_cell(Point::new(10, 10), Cell::Blocked);
        exact.update_cell(Point::new(10, 10), Cell::Blocked);
        grid.set_cell(Point::new(10, 10), Cell::Blocked)
            .expect("valid");

        let p_inc = portfolio.replan().expect("valid");
        let e_inc = exact.replan().expect("valid");
        let a_inc = AStar.search(&grid, request).expect("valid");
        assert_eq!(
            portfolio.last_route(),
            Some(PortfolioRoute::IncrementalExact)
        );
        assert_eq!(p_inc.cost(), e_inc.cost());
        assert_eq!(p_inc.cost(), a_inc.cost());

        for k in 0..4 {
            let p = Point::new(12, 8 + k);
            portfolio.update_cell(p, Cell::Blocked);
            exact.update_cell(p, Cell::Blocked);
            grid.set_cell(p, Cell::Blocked).expect("valid");
        }
        let p_restart = portfolio.replan().expect("valid");
        let e_restart = exact.replan().expect("valid");
        let a_restart = AStar.search(&grid, request).expect("valid");
        assert_eq!(portfolio.last_route(), Some(PortfolioRoute::RestartExact));
        assert_eq!(p_restart.cost(), e_restart.cost());
        assert_eq!(p_restart.cost(), a_restart.cost());
    }

    #[test]
    fn damage_threshold_boundary_selects_incremental_then_restart() {
        let grid = Grid::new(12, 12).expect("grid");
        let request = SearchRequest::new(Point::new(1, 6), Point::new(10, 6));
        let mut portfolio = DStarLiteDamageAdaptivePortfolio::new();
        let _ = portfolio.initialize(&grid, request).expect("valid");

        portfolio.update_cell(Point::new(5, 6), Cell::Blocked);
        portfolio.update_cell(Point::new(6, 6), Cell::Blocked);
        let _ = portfolio.replan().expect("valid");
        assert_eq!(
            portfolio.last_route(),
            Some(PortfolioRoute::IncrementalExact)
        );

        portfolio.update_cell(Point::new(4, 5), Cell::Blocked);
        portfolio.update_cell(Point::new(4, 6), Cell::Blocked);
        portfolio.update_cell(Point::new(4, 7), Cell::Blocked);
        let _ = portfolio.replan().expect("valid");
        assert_eq!(portfolio.last_route(), Some(PortfolioRoute::RestartExact));
    }

    #[test]
    fn retains_candidate_id() {
        assert_eq!(
            DStarLiteDamageAdaptivePortfolio::CANDIDATE_ID,
            "dynamic-grid-replanning/C002-damage-adaptive-portfolio"
        );
    }
}
