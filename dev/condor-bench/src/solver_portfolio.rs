//! Solver recommendations by use case for Condor Lab.
//!
//! These display rows are maintained separately from the public
//! `condor::SolverPortfolio`, which supplies the `capture_solver_portfolio_catalog`
//! JSON export. Lab reads these constants, not the export or benchmark timings.

/// A solver or builder recommendation and the API used to integrate it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverPortfolioPresentationRow {
    use_case: &'static str,
    solver: &'static str,
    status: &'static str,
    integration_surface: &'static str,
    rationale: &'static str,
    next_step: &'static str,
}

impl SolverPortfolioPresentationRow {
    /// Problem-model slug (mirrors the facade solver-portfolio use-case keys).
    #[must_use]
    pub const fn use_case(self) -> &'static str {
        self.use_case
    }

    /// Recommended public solver or builder name for this use case.
    #[must_use]
    pub const fn solver(self) -> &'static str {
        self.solver
    }

    /// Readiness label (`use-now` / `watch`) for catalog consumers.
    #[must_use]
    pub const fn status(self) -> &'static str {
        self.status
    }

    /// Trait or workflow surface consumers should integrate against.
    #[must_use]
    pub const fn integration_surface(self) -> &'static str {
        self.integration_surface
    }

    /// Reason for the recommendation.
    #[must_use]
    pub const fn rationale(self) -> &'static str {
        self.rationale
    }

    /// Suggested first call or usage guidance.
    #[must_use]
    pub const fn next_step(self) -> &'static str {
        self.next_step
    }
}

const ROWS: [SolverPortfolioPresentationRow; 8] = [
    SolverPortfolioPresentationRow {
        use_case: "static-unweighted-grid",
        solver: "AStar",
        status: "use-now",
        integration_surface: "Pathfinder",
        rationale: "Current README pick for static unweighted grids.",
        next_step: "Call AStar.search(&grid, request).",
    },
    SolverPortfolioPresentationRow {
        use_case: "weighted-grid",
        solver: "Dijkstra",
        status: "use-now",
        integration_surface: "Pathfinder",
        rationale: "Current README pick for weighted grids.",
        next_step: "Call Dijkstra.search(&grid, request) on weighted cells.",
    },
    SolverPortfolioPresentationRow {
        use_case: "dynamic-grid-replanning",
        solver: "DStarLite",
        status: "use-now",
        integration_surface: "GridReplanner",
        rationale: "Current README pick for dynamic grid replanning.",
        next_step: "Initialize a DStarLite-style replanner and feed grid updates.",
    },
    SolverPortfolioPresentationRow {
        use_case: "any-angle-grid",
        solver: "Anya",
        status: "use-now",
        integration_surface: "AnyAnglePathfinder",
        rationale: "Current README pick for any-angle grid paths.",
        next_step: "Call Anya.search(&grid, request).",
    },
    SolverPortfolioPresentationRow {
        use_case: "exact-polygonal-scene",
        solver: "VisibilityGraph",
        status: "use-now",
        integration_surface: "PolygonPathfinder",
        rationale: "Current README pick for exact polygonal scenes.",
        next_step: "Call VisibilityGraph.search(&scene, request).",
    },
    SolverPortfolioPresentationRow {
        use_case: "repeated-polygonal-fixed-source",
        solver: "ContinuousShortestPathMap",
        status: "use-now",
        integration_surface: "preprocess/query map",
        rationale: "Current README pick for repeated polygonal queries from one fixed source.",
        next_step: "Preprocess once from a fixed source, then query(goal).",
    },
    SolverPortfolioPresentationRow {
        use_case: "exact-navmesh-routing",
        solver: "Polyanya",
        status: "use-now",
        integration_surface: "NavmeshPathfinder",
        rationale: "Polyanya searches portal intervals for a shortest path across all corridors.",
        next_step: "Enable the polyanya feature (on by default) and call Polyanya.search(&navmesh, query).",
    },
    SolverPortfolioPresentationRow {
        use_case: "interpolated-dynamic-replanning",
        solver: "FieldDStar",
        status: "watch",
        integration_surface: "InterpolatedGridReplanner",
        rationale: "README marks FieldDStar as the current interpolated replanning surface to watch while that lane is still expanding.",
        next_step: "Treat FieldDStar as a watch-only lane until that surface settles further.",
    },
];

/// Static recommendations in the same use-case order as the facade portfolio.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SolverPortfolioCatalog;

impl SolverPortfolioCatalog {
    /// Returns one display row per listed use case.
    #[must_use]
    pub const fn rows() -> &'static [SolverPortfolioPresentationRow] {
        &ROWS
    }
}
