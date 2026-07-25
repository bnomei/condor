//! Public planar solver registry, descriptors, and run reports.

mod any_angle;
mod grid;
mod mapf;
mod navmesh;
mod polygon;
mod prepared;
mod replanning;

use std::collections::BTreeMap;
use std::time::Instant;

use condor_bench::benchmark_scorecard::{BenchmarkScorecard, BenchmarkScorecardRow};

use crate::document::{ActiveSurface, AssignmentState, ResolvedGoal};
use crate::playback::{RoutePoint, RouteQuality, RouteTimeline};
use crate::projection::{
    NavmeshProjectionConfig, PolygonProjectionConfig, ProjectionIdentifiers, ProjectionKind,
    project_grid, project_navmesh, project_polygon,
};

pub use any_angle::run_any_angle;
pub use grid::run_grid_one_shot;
pub use mapf::run_mapf;
pub(crate) use navmesh::run_navmesh;
pub(crate) use polygon::run_polygon;
pub(crate) use prepared::run_prepared;
pub(crate) use replanning::run_replanning;

/// Stable descriptor id from the frozen registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SolverId(pub &'static str);

impl SolverId {
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl std::fmt::Display for SolverId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostModel {
    WeightedTraversal,
    UnitCost,
    OccupancyEuclidean,
    OccupancyTurns,
    CellLengthWeightedV0,
    GeometryEuclidean,
}

impl CostModel {
    pub fn label(self) -> &'static str {
        match self {
            Self::WeightedTraversal => "weighted-traversal",
            Self::UnitCost => "unit-cost",
            Self::OccupancyEuclidean => "occupancy-euclidean",
            Self::OccupancyTurns => "occupancy-turns",
            Self::CellLengthWeightedV0 => "cell-length-weighted-v0",
            Self::GeometryEuclidean => "geometry-euclidean",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    OneShot,
    Prepared,
    FixedSource,
    FlowField,
    Replanner,
    Mapf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostUnit {
    Hops,
    TraversalCost,
    EuclideanDistance,
    InterpolatedTraversalCost,
    SumOfCosts,
}

impl CostUnit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hops => "hops",
            Self::TraversalCost => "traversal-cost",
            Self::EuclideanDistance => "euclidean",
            Self::InterpolatedTraversalCost => "interpolated-traversal",
            Self::SumOfCosts => "sum-of-costs",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCostValue {
    Int(u64),
    Float(f64),
}

impl PathCostValue {
    pub fn display(self) -> String {
        match self {
            Self::Int(v) => v.to_string(),
            Self::Float(v) => format!("{v:.4}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SolverDescriptor {
    pub id: SolverId,
    pub title: &'static str,
    pub entrypoint: &'static str,
    pub projection: ProjectionKind,
    pub lifecycle: Lifecycle,
    pub cost_model: CostModel,
    pub cost_unit: CostUnit,
    pub target: &'static str,
}

/// Separately captured benchmark evidence relevant to a solver descriptor.
///
/// This is static catalog metadata, not a measurement of the current Path Lab
/// run. A missing row means Condor does not currently publish directly
/// applicable evidence for that exact solver surface.
pub fn benchmark_evidence(descriptor: &SolverDescriptor) -> Option<&'static BenchmarkScorecardRow> {
    let surface_prefix = match descriptor.id.0 {
        "grid-astar" | "grid-bfs" => "Static grid search",
        "grid-dijkstra" => "Weighted grid search",
        "grid-static-prepared" => "Prepared static grid baseline",
        "grid-hpa-star" => "Prepared grid HPA* consumer",
        "grid-jps-plus" => "Prepared JPS+ cardinal jumps",
        "grid-subgoal-graph" => "Prepared grid subgoal-graph foundation",
        "grid-flow-field" => "Flow field same-goal crowd baseline",
        "any-angle-anya" => "Any-angle grid paths",
        "grid-d-star-lite" => "Dynamic grid replanning",
        "grid-field-d-star" => "Interpolated dynamic replanning",
        "grid-mapf-starter" => "MAPF foundation and starter baseline",
        "polygon-visibility-graph" => "Exact polygonal scenes",
        "polygon-topological-fracture-search" => {
            "Continuous stress pack (TopologicalFractureSearch)"
        }
        "polygon-continuous-shortest-path-map" => "Repeated polygonal fixed-source queries",
        "navmesh-ta-star" | "navmesh-tra-star" => "Exact navmesh routing",
        _ => return None,
    };
    BenchmarkScorecard::rows()
        .iter()
        .find(|row| row.surface.starts_with(surface_prefix))
}

#[derive(Debug, Clone)]
pub enum AgentOutcome {
    Found {
        route: Vec<RoutePoint>,
        cost: PathCostValue,
        visits: usize,
    },
    Partial {
        route: Vec<RoutePoint>,
        cost: PathCostValue,
        visits: usize,
        reason: String,
    },
    Fallback {
        route: Vec<RoutePoint>,
        cost: PathCostValue,
        visits: usize,
        reason: String,
    },
    NoPath {
        visits: usize,
    },
    Error {
        stage: String,
        message: String,
    },
}

impl AgentOutcome {
    pub fn quality(&self) -> RouteQuality {
        match self {
            Self::Found { .. } => RouteQuality::Found,
            Self::Partial { .. } => RouteQuality::Partial,
            Self::Fallback { .. } => RouteQuality::Fallback,
            Self::NoPath { .. } => RouteQuality::NoPath,
            Self::Error { .. } => RouteQuality::Error,
        }
    }

    pub fn route(&self) -> Option<&[RoutePoint]> {
        match self {
            Self::Found { route, .. }
            | Self::Partial { route, .. }
            | Self::Fallback { route, .. } => Some(route),
            Self::NoPath { .. } | Self::Error { .. } => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchRunOutcome {
    AllFound,
    Mixed,
    AllFailed,
}

#[derive(Debug, Clone)]
pub struct RunReport {
    pub solver: SolverId,
    pub outcome: BatchRunOutcome,
    pub agents: BTreeMap<String, AgentOutcome>,
    pub solve_ms: f64,
    /// Separately instrumented build/preparation portion, when the adapter
    /// exposes a trustworthy phase boundary.
    pub preparation_ms: Option<f64>,
    /// Separately instrumented incremental-replanning portion, when the
    /// adapter exposes a trustworthy phase boundary.
    pub replanning_ms: Option<f64>,
    pub native_notes: Vec<String>,
    /// User-visible disclosure when a configured expansion budget cannot be
    /// passed through the selected adapter's public request API.
    pub budget_disclosure: Option<String>,
    pub mapf_makespan: Option<usize>,
    pub mapf_sum_of_costs: Option<u64>,
    pub mapf_failed: bool,
    pub mapf_failure_reason: Option<String>,
    /// Authored starts that remain visible for MAPF participants absent from a
    /// failed partial plan. These are not solver routes.
    pub stationary_starts: BTreeMap<String, RoutePoint>,
    pub input_revision: u64,
    pub assignment_revision: u64,
}

impl RunReport {
    pub fn to_timeline(&self) -> RouteTimeline {
        RouteTimeline::from_report(self)
    }
}

#[derive(Debug, Clone)]
pub struct SolverSettings {
    pub budget_expansions: Option<usize>,
    pub hpa_cluster_size: usize,
    pub flow_max_steps: usize,
    pub mapf_max_timesteps: usize,
    pub mapf_objective: condor_grid::MapfObjective,
    pub tra_cache_policy: TraCachePolicy,
}

impl Default for SolverSettings {
    fn default() -> Self {
        Self {
            budget_expansions: None,
            hpa_cluster_size: 8,
            flow_max_steps: 10_000,
            mapf_max_timesteps: 256,
            mapf_objective: condor_grid::MapfObjective::SumOfCosts,
            tra_cache_policy: TraCachePolicy::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraCachePolicy {
    None,
    PortalTransitionEager,
    WaypointStatic,
    WaypointLazyQuery,
    WaypointAdaptiveLru,
    WaypointTwoTierLru,
    WaypointCostAwareEviction,
    WaypointFixedAdmissionThreshold,
    WaypointFixedPromotionRule,
    WaypointFixedDemotionRule,
    WaypointPolicyProfileV1,
}

impl TraCachePolicy {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::PortalTransitionEager => "portal-transition-eager",
            Self::WaypointStatic => "waypoint-static",
            Self::WaypointLazyQuery => "waypoint-lazy-query",
            Self::WaypointAdaptiveLru => "waypoint-adaptive-lru",
            Self::WaypointTwoTierLru => "waypoint-two-tier-lru",
            Self::WaypointCostAwareEviction => "waypoint-cost-aware-eviction",
            Self::WaypointFixedAdmissionThreshold => "waypoint-fixed-admission-threshold",
            Self::WaypointFixedPromotionRule => "waypoint-fixed-promotion-rule",
            Self::WaypointFixedDemotionRule => "waypoint-fixed-demotion-rule",
            Self::WaypointPolicyProfileV1 => "waypoint-policy-profile-v1",
        }
    }

    pub const ALL: &'static [Self] = &[
        Self::None,
        Self::PortalTransitionEager,
        Self::WaypointStatic,
        Self::WaypointLazyQuery,
        Self::WaypointAdaptiveLru,
        Self::WaypointTwoTierLru,
        Self::WaypointCostAwareEviction,
        Self::WaypointFixedAdmissionThreshold,
        Self::WaypointFixedPromotionRule,
        Self::WaypointFixedDemotionRule,
        Self::WaypointPolicyProfileV1,
    ];
}

#[derive(Debug, Default)]
pub struct SolverSession {
    pub selected: usize,
    pub settings: SolverSettings,
    pub last_report: Option<RunReport>,
    pub projection_ids: ProjectionIdentifiers,
    /// Tagged, revision-bound ownership for stateful solver lifecycles.
    ///
    /// Concrete owner objects live in `runtime`; this map exposes their tagged
    /// revision and per-Agent/per-Goal identities for metrics and invalidation.
    pub lifecycle: BTreeMap<SolverId, LifecycleState>,
    pub(crate) runtime: SolverRuntime,
}

/// Concrete session-local owners for stateful public solver APIs.
#[derive(Default)]
pub(crate) struct SolverRuntime {
    input_revision: Option<u64>,
    pub(crate) prepared_grids:
        BTreeMap<SolverId, (String, Box<dyn condor_grid::PreparedGridSearch>)>,
    pub(crate) prepared_any_angle: Option<condor_grid::PreparedAnyAngleGrid>,
    pub(crate) flow_fields: BTreeMap<String, condor_grid::PreparedFlowField>,
    pub(crate) fixed_source_maps:
        BTreeMap<String, condor_geometry::shortest_path_map::PreparedContinuousShortestPathMap>,
    pub(crate) discrete_replanners:
        BTreeMap<(SolverId, String), (String, Box<dyn condor_grid::GridReplanner>)>,
    pub(crate) interpolated_replanners:
        BTreeMap<(SolverId, String), (String, Box<dyn condor_grid::InterpolatedGridReplanner>)>,
    pub(crate) tra: Option<navmesh::TraRuntime>,
}

impl std::fmt::Debug for SolverRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SolverRuntime")
            .field("input_revision", &self.input_revision)
            .field("prepared_grids", &self.prepared_grids.len())
            .field("prepared_any_angle", &self.prepared_any_angle.is_some())
            .field("flow_fields", &self.flow_fields.len())
            .field("fixed_source_maps", &self.fixed_source_maps.len())
            .field("discrete_replanners", &self.discrete_replanners.len())
            .field(
                "interpolated_replanners",
                &self.interpolated_replanners.len(),
            )
            .field("tra", &self.tra.is_some())
            .finish()
    }
}

impl SolverRuntime {
    fn invalidate_for_input_revision(&mut self, input_revision: u64) {
        if self.input_revision == Some(input_revision) {
            return;
        }
        self.input_revision = Some(input_revision);
        self.prepared_grids.clear();
        self.prepared_any_angle = None;
        self.flow_fields.clear();
        self.fixed_source_maps.clear();
        self.discrete_replanners.clear();
        self.interpolated_replanners.clear();
        self.tra = None;
    }
}

/// Cache identity for one descriptor lifecycle. These identities are kept
/// separate from returned-route playback and are cleared on authored input
/// revision changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleState {
    OneShot {
        input_revision: u64,
    },
    Prepared {
        input_revision: u64,
    },
    FixedSource {
        input_revision: u64,
        sources: BTreeMap<String, String>,
    },
    FlowField {
        input_revision: u64,
        goals: BTreeMap<String, String>,
    },
    Replanner {
        input_revision: u64,
        queries: BTreeMap<String, String>,
    },
    Mapf {
        input_revision: u64,
    },
}

impl LifecycleState {
    fn input_revision(&self) -> u64 {
        match self {
            Self::OneShot { input_revision }
            | Self::Prepared { input_revision }
            | Self::FixedSource { input_revision, .. }
            | Self::FlowField { input_revision, .. }
            | Self::Replanner { input_revision, .. }
            | Self::Mapf { input_revision } => *input_revision,
        }
    }
}

impl SolverSession {
    pub fn descriptor(&self) -> &'static SolverDescriptor {
        &all_descriptors()[self.selected.min(all_descriptors().len() - 1)]
    }

    pub fn select_by_id(&mut self, id: &str) -> bool {
        if let Some(index) = all_descriptors().iter().position(|d| d.id.0 == id) {
            self.selected = index;
            true
        } else {
            false
        }
    }

    pub fn next(&mut self) {
        let n = all_descriptors().len();
        self.selected = (self.selected + 1) % n;
    }

    pub fn prev(&mut self) {
        let n = all_descriptors().len();
        self.selected = (self.selected + n - 1) % n;
    }

    fn prepare_lifecycle(
        &mut self,
        desc: &SolverDescriptor,
        assignments: &AssignmentState,
        input_revision: u64,
    ) -> Vec<String> {
        let mut built = false;
        if let std::collections::btree_map::Entry::Vacant(entry) = self.lifecycle.entry(desc.id) {
            entry.insert(new_lifecycle_state(desc.lifecycle, input_revision));
            built = true;
        }
        let state = self.lifecycle.get_mut(&desc.id).expect("just inserted");
        if state.input_revision() != input_revision {
            *state = new_lifecycle_state(desc.lifecycle, input_revision);
            built = true;
        }

        match state {
            LifecycleState::OneShot { .. } | LifecycleState::Mapf { .. } => Vec::new(),
            LifecycleState::Prepared { .. } => vec![format!(
                "prepared-cache={}",
                if built { "built" } else { "reused" }
            )],
            LifecycleState::FixedSource { sources, .. } => {
                let before = sources.len();
                for (agent_iid, goal) in &assignments.resolved {
                    if let Some(goal_iid) = goal.goal_iid() {
                        sources.insert(agent_iid.clone(), goal_iid.to_string());
                    }
                }
                vec![format!(
                    "fixed-source-cache={} ({})",
                    sources.len(),
                    if built {
                        "built"
                    } else if sources.len() == before {
                        "reused"
                    } else {
                        "extended"
                    }
                )]
            }
            LifecycleState::FlowField { goals, .. } => {
                let before = goals.len();
                for (agent_iid, goal) in &assignments.resolved {
                    if let Some(goal_iid) = goal.goal_iid() {
                        goals.insert(goal_iid.to_string(), agent_iid.clone());
                    }
                }
                vec![format!(
                    "flow-field-cache={} ({})",
                    goals.len(),
                    if built {
                        "built"
                    } else if goals.len() == before {
                        "reused"
                    } else {
                        "extended"
                    }
                )]
            }
            LifecycleState::Replanner { queries, .. } => {
                let before = queries.len();
                for (agent_iid, goal) in &assignments.resolved {
                    if let Some(goal_iid) = goal.goal_iid() {
                        queries.insert(agent_iid.clone(), goal_iid.to_string());
                    }
                }
                vec![format!(
                    "replanner-cache={} ({})",
                    queries.len(),
                    if built {
                        "built"
                    } else if queries.len() == before {
                        "reused"
                    } else {
                        "extended"
                    }
                )]
            }
        }
    }

    /// Applies one supported IntGrid cell/cost delta to every initialized
    /// replanner while preserving its owner state. Callers must pass the
    /// document revision produced by the same edit.
    pub fn apply_grid_delta(
        &mut self,
        point: condor_grid::Point,
        old: crate::document::TerrainKind,
        new: crate::document::TerrainKind,
        input_revision: u64,
    ) {
        use crate::document::TerrainKind;
        let cell = match &new {
            TerrainKind::Blocked => condor_grid::Cell::Blocked,
            TerrainKind::Walkable { .. } => condor_grid::Cell::Open,
        };
        for (_, replanner) in self.runtime.discrete_replanners.values_mut() {
            replanner.update_cell(point, cell);
            if let TerrainKind::Walkable { cost, .. } = &new {
                let _ = replanner.update_cost(point, *cost as usize);
            }
        }
        for (_, replanner) in self.runtime.interpolated_replanners.values_mut() {
            replanner.update_cell(point, cell);
            if let TerrainKind::Walkable { cost, .. } = &new {
                let _ = replanner.update_cost(point, *cost as usize);
            }
        }
        self.runtime.input_revision = Some(input_revision);
        // Static grid preparations and flow integrations are snapshots. Grid
        // edits invalidate them, while geometry maps and updated replanners
        // remain valid under their own contracts.
        self.runtime.prepared_grids.clear();
        self.runtime.prepared_any_angle = None;
        self.runtime.flow_fields.clear();
        self.lifecycle.retain(|_, state| {
            !matches!(
                state,
                LifecycleState::Prepared { .. } | LifecycleState::FlowField { .. }
            )
        });
        for state in self.lifecycle.values_mut() {
            match state {
                LifecycleState::OneShot {
                    input_revision: revision,
                }
                | LifecycleState::Prepared {
                    input_revision: revision,
                }
                | LifecycleState::FixedSource {
                    input_revision: revision,
                    ..
                }
                | LifecycleState::FlowField {
                    input_revision: revision,
                    ..
                }
                | LifecycleState::Replanner {
                    input_revision: revision,
                    ..
                }
                | LifecycleState::Mapf {
                    input_revision: revision,
                } => *revision = input_revision,
            }
        }
        let _ = old;
    }

    /// Advances the document revision for an assignment-only edit. Prepared
    /// maps remain valid; per-Agent replanners compare their query marker on
    /// the next run and reinitialize only the Agent whose Goal changed.
    pub fn advance_query_revision(&mut self, input_revision: u64) {
        self.runtime.input_revision = Some(input_revision);
        for state in self.lifecycle.values_mut() {
            match state {
                LifecycleState::OneShot {
                    input_revision: revision,
                }
                | LifecycleState::Prepared {
                    input_revision: revision,
                }
                | LifecycleState::FixedSource {
                    input_revision: revision,
                    ..
                }
                | LifecycleState::FlowField {
                    input_revision: revision,
                    ..
                }
                | LifecycleState::Replanner {
                    input_revision: revision,
                    ..
                }
                | LifecycleState::Mapf {
                    input_revision: revision,
                } => *revision = input_revision,
            }
        }
    }
}

fn new_lifecycle_state(lifecycle: Lifecycle, input_revision: u64) -> LifecycleState {
    match lifecycle {
        Lifecycle::OneShot => LifecycleState::OneShot { input_revision },
        Lifecycle::Prepared => LifecycleState::Prepared { input_revision },
        Lifecycle::FixedSource => LifecycleState::FixedSource {
            input_revision,
            sources: BTreeMap::new(),
        },
        Lifecycle::FlowField => LifecycleState::FlowField {
            input_revision,
            goals: BTreeMap::new(),
        },
        Lifecycle::Replanner => LifecycleState::Replanner {
            input_revision,
            queries: BTreeMap::new(),
        },
        Lifecycle::Mapf => LifecycleState::Mapf { input_revision },
    }
}

/// Frozen 26-descriptor registry (excludes stubs/private candidates).
pub fn all_descriptors() -> &'static [SolverDescriptor] {
    use CostModel::*;
    use CostUnit::*;
    use Lifecycle::*;
    use ProjectionKind::*;
    static DESCRIPTORS: &[SolverDescriptor] = &[
        desc(
            "grid-astar",
            "A*",
            "condor_grid::AStar",
            Grid,
            OneShot,
            WeightedTraversal,
            TraversalCost,
            "grid_core",
        ),
        desc(
            "grid-bfs",
            "BFS",
            "condor_grid::Bfs",
            Grid,
            OneShot,
            UnitCost,
            Hops,
            "grid_core",
        ),
        desc(
            "grid-bidirectional-bfs",
            "Bidirectional BFS",
            "condor_grid::BidirectionalBfs",
            Grid,
            OneShot,
            UnitCost,
            Hops,
            "grid_core",
        ),
        desc(
            "grid-dijkstra",
            "Dijkstra",
            "condor_grid::Dijkstra",
            Grid,
            OneShot,
            WeightedTraversal,
            TraversalCost,
            "grid_core",
        ),
        desc(
            "grid-jump-point-search",
            "JPS",
            "condor_grid::JumpPointSearch",
            Grid,
            OneShot,
            WeightedTraversal,
            TraversalCost,
            "grid_core",
        ),
        desc(
            "grid-rectangular-symmetry-reduction",
            "RSR",
            "condor_grid::RectangularSymmetryReduction",
            Grid,
            OneShot,
            WeightedTraversal,
            TraversalCost,
            "grid_core",
        ),
        desc(
            "grid-static-prepared",
            "Static Prepared A*",
            "StaticPreparedGridBuilder",
            Grid,
            Prepared,
            WeightedTraversal,
            TraversalCost,
            "grid_preprocessing",
        ),
        desc(
            "grid-hpa-star",
            "HPA*",
            "HPAStarBuilder",
            Grid,
            Prepared,
            UnitCost,
            Hops,
            "grid_preprocessing",
        ),
        desc(
            "grid-jps-plus",
            "JPS+",
            "JpsPlusBuilder",
            Grid,
            Prepared,
            WeightedTraversal,
            TraversalCost,
            "grid_preprocessing",
        ),
        desc(
            "grid-subgoal-graph",
            "Subgoal Graph",
            "SubgoalGraphBuilder",
            Grid,
            Prepared,
            UnitCost,
            Hops,
            "grid_preprocessing",
        ),
        desc(
            "grid-flow-field",
            "Flow Field",
            "FlowFieldBuilder",
            Grid,
            FlowField,
            UnitCost,
            Hops,
            "grid_core",
        ),
        desc(
            "any-angle-theta-star",
            "Theta*",
            "condor_grid::ThetaStar",
            Grid,
            OneShot,
            OccupancyEuclidean,
            EuclideanDistance,
            "any_angle",
        ),
        desc(
            "any-angle-lazy-theta-star",
            "Lazy Theta*",
            "condor_grid::LazyThetaStar",
            Grid,
            OneShot,
            OccupancyEuclidean,
            EuclideanDistance,
            "any_angle",
        ),
        desc(
            "any-angle-anya",
            "Anya",
            "condor_grid::Anya",
            Grid,
            OneShot,
            OccupancyEuclidean,
            EuclideanDistance,
            "any_angle",
        ),
        desc(
            "any-angle-prepared",
            "Prepared Any-Angle",
            "PreparedAnyAngleGridBuilder",
            Grid,
            Prepared,
            OccupancyEuclidean,
            EuclideanDistance,
            "any_angle",
        ),
        desc(
            "grid-d-star-lite",
            "D* Lite",
            "algorithms::d_star_lite::DStarLite",
            Grid,
            Replanner,
            WeightedTraversal,
            TraversalCost,
            "replanning",
        ),
        desc(
            "grid-lpa-star",
            "LPA*",
            "algorithms::lifelong_planning_astar::LifelongPlanningAStar",
            Grid,
            Replanner,
            WeightedTraversal,
            TraversalCost,
            "replanning",
        ),
        desc(
            "grid-field-d-star",
            "Field D*",
            "algorithms::field_d_star::FieldDStar",
            Grid,
            Replanner,
            CellLengthWeightedV0,
            InterpolatedTraversalCost,
            "replanning",
        ),
        desc(
            "grid-mapf-starter",
            "MAPF Starter",
            "condor_grid::MapfStarterPlanner",
            Grid,
            Mapf,
            OccupancyTurns,
            SumOfCosts,
            "mapf",
        ),
        desc(
            "polygon-visibility-graph",
            "Visibility Graph",
            "VisibilityGraph",
            Polygon,
            OneShot,
            GeometryEuclidean,
            EuclideanDistance,
            "continuous",
        ),
        desc(
            "polygon-topological-fracture-search",
            "TFS",
            "TopologicalFractureSearch",
            Polygon,
            OneShot,
            GeometryEuclidean,
            EuclideanDistance,
            "continuous",
        ),
        desc(
            "polygon-continuous-shortest-path-map",
            "CSP Map",
            "ContinuousShortestPathMap",
            Polygon,
            FixedSource,
            GeometryEuclidean,
            EuclideanDistance,
            "continuous",
        ),
        desc(
            "navmesh-channel-search",
            "Channel Search",
            "ChannelSearch",
            Navmesh,
            OneShot,
            GeometryEuclidean,
            EuclideanDistance,
            "navmesh",
        ),
        desc(
            "navmesh-ta-star",
            "TA*",
            "TAStar",
            Navmesh,
            OneShot,
            GeometryEuclidean,
            EuclideanDistance,
            "navmesh",
        ),
        desc(
            "navmesh-tra-star",
            "TRA*",
            "TRAStarBuilder",
            Navmesh,
            Prepared,
            GeometryEuclidean,
            EuclideanDistance,
            "navmesh",
        ),
        desc(
            "navmesh-polyanya",
            "Polyanya",
            "Polyanya",
            Navmesh,
            OneShot,
            GeometryEuclidean,
            EuclideanDistance,
            "navmesh",
        ),
    ];
    DESCRIPTORS
}

#[allow(clippy::too_many_arguments)]
const fn desc(
    id: &'static str,
    title: &'static str,
    entrypoint: &'static str,
    projection: ProjectionKind,
    lifecycle: Lifecycle,
    cost_model: CostModel,
    cost_unit: CostUnit,
    target: &'static str,
) -> SolverDescriptor {
    SolverDescriptor {
        id: SolverId(id),
        title,
        entrypoint,
        projection,
        lifecycle,
        cost_model,
        cost_unit,
        target,
    }
}

pub fn descriptor_compatibility(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
) -> Result<(), String> {
    descriptor_compatibility_with_ids(desc, surface, &ProjectionIdentifiers::default())
}

/// Compatibility with the session's identifier remaps. This performs the
/// projection validation before a descriptor can be run/picked.
pub fn descriptor_compatibility_with_ids(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    projection_ids: &ProjectionIdentifiers,
) -> Result<(), String> {
    match desc.projection {
        ProjectionKind::Grid => {
            let projection = project_grid(surface).map_err(|err| err.to_string())?;
            if matches!(desc.cost_model, CostModel::UnitCost) && !projection.unit_cost_only {
                return Err(
                    "unit-cost solver disabled: walkable IntGrid costs are not all 1".into(),
                );
            }
            Ok(())
        }
        ProjectionKind::Polygon => project_polygon(
            surface,
            &PolygonProjectionConfig {
                identifiers: projection_ids.clone(),
            },
        )
        .map(|_| ())
        .map_err(|err| err.to_string()),
        ProjectionKind::Navmesh => project_navmesh(
            surface,
            &NavmeshProjectionConfig {
                identifiers: projection_ids.clone(),
            },
        )
        .map(|_| ())
        .map_err(|err| err.to_string()),
    }
}

/// Runs the selected descriptor against the active surface and assignments.
pub fn run_solver(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    settings: &SolverSettings,
    projection_ids: &ProjectionIdentifiers,
    input_revision: u64,
) -> RunReport {
    run_solver_impl(
        desc,
        surface,
        assignments,
        settings,
        projection_ids,
        input_revision,
        None,
    )
}

fn run_solver_impl(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    settings: &SolverSettings,
    projection_ids: &ProjectionIdentifiers,
    input_revision: u64,
    runtime: Option<&mut SolverRuntime>,
) -> RunReport {
    let started = Instant::now();
    if let Err(message) = descriptor_compatibility_with_ids(desc, surface, projection_ids) {
        return finalized_error_report(
            desc,
            started,
            input_revision,
            assignments.revision,
            surface,
            assignments,
            settings,
            "compatibility",
            message,
        );
    }

    let grid_pairs = collect_pairs(surface, assignments);
    let geometry_pairs = collect_geometry_pairs(surface, assignments);
    if grid_pairs.is_empty() {
        return finalized_error_report(
            desc,
            started,
            input_revision,
            assignments.revision,
            surface,
            assignments,
            settings,
            "assignment",
            "no Agent entities on the active level".into(),
        );
    }

    let result = match desc.id.0 {
        id if id.starts_with("grid-")
            && !matches!(
                id,
                "grid-static-prepared"
                    | "grid-hpa-star"
                    | "grid-jps-plus"
                    | "grid-subgoal-graph"
                    | "grid-flow-field"
                    | "grid-d-star-lite"
                    | "grid-lpa-star"
                    | "grid-field-d-star"
                    | "grid-mapf-starter"
            ) =>
        {
            match project_grid(surface) {
                Ok(grid) => run_grid_one_shot(
                    desc,
                    &grid,
                    &validated_grid_pairs(&grid, &grid_pairs),
                    settings,
                ),
                Err(err) => Err(err.to_string()),
            }
        }
        id if id.starts_with("any-angle-") && id != "any-angle-prepared" => {
            match project_grid(surface) {
                Ok(grid) => run_any_angle(
                    desc,
                    &grid,
                    &validated_grid_pairs(&grid, &grid_pairs),
                    settings,
                ),
                Err(err) => Err(err.to_string()),
            }
        }
        "grid-static-prepared"
        | "grid-hpa-star"
        | "grid-jps-plus"
        | "grid-subgoal-graph"
        | "grid-flow-field"
        | "any-angle-prepared" => match project_grid(surface) {
            Ok(grid) => run_prepared(
                desc,
                &grid,
                &validated_grid_pairs(&grid, &grid_pairs),
                settings,
                runtime,
            ),
            Err(err) => Err(err.to_string()),
        },
        "grid-d-star-lite" | "grid-lpa-star" | "grid-field-d-star" => match project_grid(surface) {
            Ok(grid) => run_replanning(
                desc,
                &grid,
                &validated_grid_pairs(&grid, &grid_pairs),
                settings,
                runtime,
            ),
            Err(err) => Err(err.to_string()),
        },
        "grid-mapf-starter" => match project_grid(surface) {
            Ok(grid) => run_mapf(
                desc,
                &grid,
                &validated_grid_pairs(&grid, &grid_pairs),
                settings,
            ),
            Err(err) => Err(err.to_string()),
        },
        id if id.starts_with("polygon-") => {
            let config = PolygonProjectionConfig {
                identifiers: projection_ids.clone(),
            };
            match project_polygon(surface, &config) {
                Ok(poly) => run_polygon(desc, &poly, surface, &geometry_pairs, settings, runtime),
                Err(err) => Err(err.to_string()),
            }
        }
        id if id.starts_with("navmesh-") => {
            let config = NavmeshProjectionConfig {
                identifiers: projection_ids.clone(),
            };
            match project_navmesh(surface, &config) {
                Ok(nav) => run_navmesh(desc, &nav, surface, &geometry_pairs, settings, runtime),
                Err(err) => Err(err.to_string()),
            }
        }
        other => Err(format!("unknown solver descriptor: {other}")),
    };

    match result {
        Ok(mut report) => {
            report.solve_ms = started.elapsed().as_secs_f64() * 1000.0;
            report.input_revision = input_revision;
            report.assignment_revision = assignments.revision;
            apply_budget_disclosure(&mut report, desc, settings);
            report
        }
        Err(message) => finalized_error_report(
            desc,
            started,
            input_revision,
            assignments.revision,
            surface,
            assignments,
            settings,
            "run",
            message,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn finalized_error_report(
    desc: &SolverDescriptor,
    started: Instant,
    input_revision: u64,
    assignment_revision: u64,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    settings: &SolverSettings,
    stage: &str,
    message: String,
) -> RunReport {
    let mut report = error_report_for_agents(
        desc,
        started,
        input_revision,
        assignment_revision,
        surface,
        assignments,
        stage,
        message,
    );
    apply_budget_disclosure(&mut report, desc, settings);
    report
}

fn apply_budget_disclosure(
    report: &mut RunReport,
    desc: &SolverDescriptor,
    settings: &SolverSettings,
) {
    if settings.budget_expansions.is_some() && !descriptor_supports_expansion_budget(desc) {
        let disclosure =
            "expansion budget unavailable for this public adapter; run was unbudgeted".to_string();
        report.native_notes.push(disclosure.clone());
        report.budget_disclosure = Some(disclosure);
    }
}

/// Public request APIs are not uniform: stateful replanners, flow/MAPF, and
/// fixed-source maps do not accept a caller expansion budget for their query.
/// Keep the global UI control honest rather than silently claiming enforcement.
fn descriptor_supports_expansion_budget(desc: &SolverDescriptor) -> bool {
    !matches!(
        desc.id.0,
        "grid-flow-field"
            | "grid-d-star-lite"
            | "grid-lpa-star"
            | "grid-field-d-star"
            | "grid-mapf-starter"
            | "polygon-continuous-shortest-path-map"
    )
}

/// Runs through a session so lifecycle identities survive independent query
/// batches. The standalone [`run_solver`] remains available for callers that
/// intentionally require a cold run.
pub fn run_solver_in_session(
    session: &mut SolverSession,
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    input_revision: u64,
) -> RunReport {
    session
        .runtime
        .invalidate_for_input_revision(input_revision);
    let lifecycle_notes = session.prepare_lifecycle(desc, assignments, input_revision);
    let mut report = run_solver_impl(
        desc,
        surface,
        assignments,
        &session.settings,
        &session.projection_ids,
        input_revision,
        Some(&mut session.runtime),
    );
    // `solve_ms` is the only end-to-end timer measured at this layer. Adapters
    // do not expose phase boundaries uniformly, so never relabel the complete
    // run as preparation or replanning work.
    report.native_notes.extend(lifecycle_notes);
    session.last_report = Some(report.clone());
    report
}

pub type AgentPair = (
    String,
    Result<(condor_grid::Point, condor_grid::Point, String), String>,
);

fn collect_pairs(surface: &ActiveSurface, assignments: &AssignmentState) -> Vec<AgentPair> {
    let config = &assignments.config;
    let mut out = Vec::new();
    for agent in surface.agents(config) {
        let resolved = assignments.resolved.get(&agent.iid);
        let pair = match resolved {
            Some(ResolvedGoal::Invalid(err)) => Err(err.to_string()),
            Some(goal) => {
                let goal_iid = goal.goal_iid().unwrap();
                let goal_entity = surface.entities.iter().find(|e| e.iid == goal_iid);
                match goal_entity {
                    Some(goal_ent) => {
                        match (
                            crate::projection::grid_point_from_entity(agent, surface),
                            crate::projection::grid_point_from_entity(goal_ent, surface),
                        ) {
                            (Ok(start), Ok(goal_pt)) => Ok((start, goal_pt, goal_iid.to_string())),
                            (Err(err), _) | (_, Err(err)) => Err(err.to_string()),
                        }
                    }
                    None => Err(format!("goal entity {goal_iid} missing")),
                }
            }
            None => Err("assignment missing".into()),
        };
        out.push((agent.iid.clone(), pair));
    }
    out
}

/// Geometry adapters use authored pixel pivots and do not require a grid-cell
/// endpoint conversion. Keep assignment/role errors per Agent while avoiding
/// an unrelated IntGrid-bound rejection for polygon/navmesh queries.
fn collect_geometry_pairs(
    surface: &ActiveSurface,
    assignments: &AssignmentState,
) -> Vec<AgentPair> {
    surface
        .agents(&assignments.config)
        .into_iter()
        .map(|agent| {
            let pair = match assignments.resolved.get(&agent.iid) {
                Some(ResolvedGoal::Invalid(err)) => Err(err.to_string()),
                Some(goal) => {
                    let goal_iid = goal.goal_iid().expect("valid resolved goal");
                    if surface.entities.iter().any(|entity| entity.iid == goal_iid) {
                        Ok((
                            condor_grid::Point::new(0, 0),
                            condor_grid::Point::new(0, 0),
                            goal_iid.to_string(),
                        ))
                    } else {
                        Err(format!("goal entity {goal_iid} missing"))
                    }
                }
                None => Err("assignment missing".into()),
            };
            (agent.iid.clone(), pair)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn error_report_for_agents(
    desc: &SolverDescriptor,
    started: Instant,
    input_revision: u64,
    assignment_revision: u64,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    stage: &str,
    message: String,
) -> RunReport {
    RunReport {
        solver: desc.id,
        outcome: BatchRunOutcome::AllFailed,
        agents: surface
            .agents(&assignments.config)
            .into_iter()
            .map(|agent| {
                (
                    agent.iid.clone(),
                    AgentOutcome::Error {
                        stage: stage.into(),
                        message: message.clone(),
                    },
                )
            })
            .collect(),
        solve_ms: started.elapsed().as_secs_f64() * 1000.0,
        native_notes: vec![message.clone()],
        budget_disclosure: None,
        mapf_makespan: None,
        mapf_sum_of_costs: None,
        mapf_failed: false,
        mapf_failure_reason: None,
        stationary_starts: BTreeMap::new(),
        preparation_ms: None,
        replanning_ms: None,
        input_revision,
        assignment_revision,
    }
    .with_batch_error(stage, message)
}

trait WithBatchError {
    fn with_batch_error(self, stage: &str, message: String) -> Self;
}

impl WithBatchError for RunReport {
    fn with_batch_error(mut self, stage: &str, message: String) -> Self {
        if self.agents.is_empty() {
            self.agents.insert(
                "*".into(),
                AgentOutcome::Error {
                    stage: stage.into(),
                    message,
                },
            );
        }
        self
    }
}

pub(crate) fn batch_from_agents(
    solver: SolverId,
    agents: BTreeMap<String, AgentOutcome>,
    notes: Vec<String>,
) -> RunReport {
    let total = agents.len();
    let found = agents
        .values()
        .filter(|o| matches!(o, AgentOutcome::Found { .. }))
        .count();
    let failed = agents
        .values()
        .filter(|o| matches!(o, AgentOutcome::NoPath { .. } | AgentOutcome::Error { .. }))
        .count();
    let outcome = if found == total && total > 0 {
        BatchRunOutcome::AllFound
    } else if failed == total {
        BatchRunOutcome::AllFailed
    } else {
        BatchRunOutcome::Mixed
    };
    RunReport {
        solver,
        outcome,
        agents,
        solve_ms: 0.0,
        native_notes: notes,
        budget_disclosure: None,
        mapf_makespan: None,
        mapf_sum_of_costs: None,
        mapf_failed: false,
        mapf_failure_reason: None,
        stationary_starts: BTreeMap::new(),
        preparation_ms: None,
        replanning_ms: None,
        input_revision: 0,
        assignment_revision: 0,
    }
}

pub(crate) fn grid_route_points(path: &condor_grid::Path) -> Vec<RoutePoint> {
    path.steps()
        .iter()
        .enumerate()
        .map(|(turn, p)| RoutePoint::grid(turn, p.x, p.y))
        .collect()
}

pub(crate) fn planar_route_points(
    points: &[condor_geometry::polygonal::Point2],
) -> Vec<RoutePoint> {
    points
        .iter()
        .enumerate()
        .map(|(turn, p)| RoutePoint::planar(turn, p.x, p.y))
        .collect()
}

/// Geometry-path points are level pixels, unlike any-angle points which are
/// already expressed in grid coordinates.
pub(crate) fn level_pixel_route_points(
    points: &[condor_geometry::polygonal::Point2],
) -> Vec<RoutePoint> {
    points
        .iter()
        .enumerate()
        .map(|(turn, p)| RoutePoint::level_pixel(turn, p.x, p.y))
        .collect()
}

fn validated_grid_pairs(
    projection: &crate::projection::GridProjection,
    pairs: &[AgentPair],
) -> Vec<AgentPair> {
    pairs
        .iter()
        .map(|(agent_iid, pair)| {
            let pair = match pair {
                Ok((start, _goal, _goal_iid)) if !projection.grid.is_walkable(*start) => {
                    Err(format!("agent start {start:?} is blocked or out of bounds"))
                }
                Ok((start, goal, goal_iid)) if !projection.grid.is_walkable(*goal) => Err(format!(
                    "goal {goal_iid} at {goal:?} is blocked or out of bounds"
                )),
                Ok(value) => Ok(value.clone()),
                Err(message) => Err(message.clone()),
            };
            (agent_iid.clone(), pair)
        })
        .collect()
}

/// Alias used by app for the frozen registry list.
pub type SolverRegistry = &'static [SolverDescriptor];
