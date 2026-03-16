#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverUseCase {
    StaticUnweightedGrid,
    WeightedGrid,
    DynamicGridReplanning,
    AnyAngleGrid,
    ExactPolygonalScene,
    RepeatedPolygonalFixedSource,
    ExactNavmeshRouting,
    InterpolatedDynamicReplanning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverRecommendationStatus {
    UseNow,
    Watch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverSurface {
    AStar,
    Dijkstra,
    DStarLite,
    Anya,
    VisibilityGraph,
    ContinuousShortestPathMap,
    TRAStarBuilder,
    FieldDStar,
}

impl SolverSurface {
    #[must_use]
    pub const fn public_entrypoint(self) -> &'static str {
        match self {
            Self::AStar => "AStar",
            Self::Dijkstra => "Dijkstra",
            Self::DStarLite => "DStarLite",
            Self::Anya => "Anya",
            Self::VisibilityGraph => "VisibilityGraph",
            Self::ContinuousShortestPathMap => "ContinuousShortestPathMap",
            Self::TRAStarBuilder => "TRAStarBuilder",
            Self::FieldDStar => "FieldDStar",
        }
    }

    #[must_use]
    pub const fn integration_surface(self) -> &'static str {
        match self {
            Self::AStar | Self::Dijkstra => "Pathfinder",
            Self::DStarLite => "GridReplanner",
            Self::Anya => "AnyAnglePathfinder",
            Self::VisibilityGraph => "PolygonPathfinder",
            Self::ContinuousShortestPathMap => "preprocess/query map",
            Self::TRAStarBuilder => "PreparedNavmeshBuilder",
            Self::FieldDStar => "InterpolatedGridReplanner",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverPortfolioRecommendation {
    use_case: SolverUseCase,
    solver_surface: SolverSurface,
    status: SolverRecommendationStatus,
    rationale: &'static str,
}

impl SolverPortfolioRecommendation {
    #[must_use]
    pub const fn use_case(self) -> SolverUseCase {
        self.use_case
    }

    #[must_use]
    pub const fn solver_surface(self) -> SolverSurface {
        self.solver_surface
    }

    #[must_use]
    pub const fn status(self) -> SolverRecommendationStatus {
        self.status
    }

    #[must_use]
    pub const fn rationale(self) -> &'static str {
        self.rationale
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SolverPortfolio;

impl SolverPortfolio {
    #[must_use]
    pub const fn recommend(use_case: SolverUseCase) -> SolverPortfolioRecommendation {
        match use_case {
            SolverUseCase::StaticUnweightedGrid => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::AStar,
                status: SolverRecommendationStatus::UseNow,
                rationale: "Current README pick for static unweighted grids.",
            },
            SolverUseCase::WeightedGrid => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::Dijkstra,
                status: SolverRecommendationStatus::UseNow,
                rationale: "Current README pick for weighted grids.",
            },
            SolverUseCase::DynamicGridReplanning => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::DStarLite,
                status: SolverRecommendationStatus::UseNow,
                rationale: "Current README pick for dynamic grid replanning.",
            },
            SolverUseCase::AnyAngleGrid => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::Anya,
                status: SolverRecommendationStatus::UseNow,
                rationale: "Current README pick for any-angle grid paths.",
            },
            SolverUseCase::ExactPolygonalScene => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::VisibilityGraph,
                status: SolverRecommendationStatus::UseNow,
                rationale: "Current README pick for exact polygonal scenes.",
            },
            SolverUseCase::RepeatedPolygonalFixedSource => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::ContinuousShortestPathMap,
                status: SolverRecommendationStatus::UseNow,
                rationale: "Current README pick for repeated polygonal queries from one fixed source.",
            },
            SolverUseCase::ExactNavmeshRouting => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::TRAStarBuilder,
                status: SolverRecommendationStatus::UseNow,
                rationale: "Current README pick for exact navmesh routing on the prepared TRA* lane.",
            },
            SolverUseCase::InterpolatedDynamicReplanning => SolverPortfolioRecommendation {
                use_case,
                solver_surface: SolverSurface::FieldDStar,
                status: SolverRecommendationStatus::Watch,
                rationale: "README marks FieldDStar as the current interpolated replanning surface to watch while that lane is still expanding.",
            },
        }
    }
}
