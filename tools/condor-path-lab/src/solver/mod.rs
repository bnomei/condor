//! Public planar solver registry, descriptors, and run reports.
//!
//! Owns the frozen Path Lab solver catalog, projection compatibility checks,
//! session lifecycle/cache identity, and dispatch into family adapters (grid,
//! any-angle, prepared, replanning, MAPF, polygon, navmesh). Runtime algorithms
//! stay in owner crates; this module only projects LDtk surfaces and normalizes
//! results into [`RunReport`] / route timelines.

mod any_angle;
mod compatibility;
mod grid;
mod mapf;
mod navmesh;
mod polygon;
mod prepared;
pub mod preview;
mod replanning;

pub use compatibility::{
    CaseSelection, ExecutionCase, Incompatibility, compatibility, default_case_selection,
    default_case_selection_with_agent, effective_endpoint_space, effective_execution_mode,
    ensure_legal_case_selection, execution_cases, planar_endpoint,
};

use std::collections::BTreeMap;
use std::time::Instant;

use condor_bench::benchmark_scorecard::{BenchmarkScorecard, BenchmarkScorecardRow};

use crate::document::{ActiveSurface, AssignmentState, ResolvedGoal, SurfaceKey};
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

/// Stable descriptor id from the frozen registry (for example `grid-astar`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SolverId(pub &'static str);

impl SolverId {
    /// Registry string used for selection, metrics keys, and catalog lookup.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl std::fmt::Display for SolverId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// How a solver interprets walkable terrain when scoring paths.
///
/// Distinct from [`CostUnit`], which names the numeric measure reported after a
/// successful search. Unit-cost solvers are disabled when IntGrid walkable
/// costs are not all `1` (see [`descriptor_compatibility_with_ids`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostModel {
    /// Integer cell traversal weights from the grid cost layer.
    WeightedTraversal,
    /// Uniform hop cost; requires all walkable IntGrid costs to be `1`.
    UnitCost,
    /// Occupancy grid with Euclidean any-angle / MAPF-style scoring.
    OccupancyEuclidean,
    /// Occupancy grid scored by turns (MAPF starter objective surface).
    OccupancyTurns,
    /// Field D* cell-length weighted v0 interpolated cost model.
    CellLengthWeightedV0,
    /// Continuous geometry Euclidean length in level pixels.
    GeometryEuclidean,
}

impl CostModel {
    /// Stable slug for UI labels and native notes.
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

/// Descriptor-level lifecycle kind: how the solver is expected to be owned.
///
/// Session cache identity for the same kind is tracked as [`LifecycleState`].
/// One-shot and MAPF rebuild per run; prepared, fixed-source, flow-field, and
/// replanner kinds keep revision-bound owners in [`SolverSession`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    /// Independent queries with no solver state retained after the run.
    OneShot,
    /// Preprocess once per input revision, then query many times (HPA*, JPS+, TRA*, …).
    Prepared,
    /// Fixed-source continuous shortest-path map keyed by Agent identity.
    FixedSource,
    /// Goal-keyed flow field reused across Agents sharing a Goal.
    FlowField,
    /// Per-Agent D* Lite / LPA* / Field D* owner retained across edits and replans.
    Replanner,
    /// Multi-agent MAPF batch (no per-Agent prepared owner).
    Mapf,
}

/// Numeric unit for the cost value on a successful [`AgentOutcome`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostUnit {
    /// Discrete hop count on a unit-cost grid.
    Hops,
    /// Sum of weighted traversal costs along grid steps.
    TraversalCost,
    /// Euclidean path length (any-angle or continuous geometry).
    EuclideanDistance,
    /// Field D* interpolated traversal cost.
    InterpolatedTraversalCost,
    /// MAPF plan sum-of-costs objective.
    SumOfCosts,
}

impl CostUnit {
    /// Stable slug for UI labels and native notes.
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

/// Path cost as either an integer (grid/MAPF) or float (any-angle/geometry).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCostValue {
    /// Discrete hop/traversal cost from grid or MAPF surfaces.
    Int(u64),
    /// Continuous Euclidean (or similar) length from geometry surfaces.
    Float(f64),
}

impl PathCostValue {
    /// Human-readable cost for HUD and reports; floats use four decimal places.
    pub fn display(self) -> String {
        match self {
            Self::Int(v) => v.to_string(),
            Self::Float(v) => format!("{v:.4}"),
        }
    }
}

/// Frozen catalog entry for one public planar solver surface.
///
/// Describes projection, lifecycle, cost model, and owner-crate entrypoint so
/// the TUI and dispatch layer can select and run without importing algorithms.
#[derive(Debug, Clone)]
pub struct SolverDescriptor {
    /// Stable registry id (`grid-astar`, `navmesh-tra-star`, …).
    pub id: SolverId,
    /// Short UI title (A*, TRA*, Field D*, …).
    pub title: &'static str,
    /// Owner-crate type or builder path shown in diagnostics.
    pub entrypoint: &'static str,
    /// Required projection of the active LDtk level (grid, polygon, or navmesh).
    pub projection: ProjectionKind,
    /// How session ownership and caches behave for this surface.
    pub lifecycle: Lifecycle,
    /// Terrain / geometry cost interpretation used by the adapter.
    pub cost_model: CostModel,
    /// Unit of the numeric cost reported on success.
    pub cost_unit: CostUnit,
    /// Owning validation/test domain label (`grid_core`, `any_angle`, …).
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
        "navmesh-polyanya" => "Exact navmesh routing",
        _ => return None,
    };
    BenchmarkScorecard::rows()
        .iter()
        .find(|row| row.surface.starts_with(surface_prefix))
}

/// Per-Agent result of one solver batch: route quality, cost, and visit stats.
///
/// Playback and timeline construction read routes only from Found / Partial /
/// Fallback; NoPath and Error contribute quality only.
#[derive(Debug, Clone)]
pub enum AgentOutcome {
    /// Editor decision. Only an accepted proposal has a playable route.
    Preview {
        preview: preview::Preview,
        route: Vec<RoutePoint>,
    },
    /// Complete path from Agent start to Goal.
    Found {
        route: Vec<RoutePoint>,
        cost: PathCostValue,
        /// Absent when the solver returns only a path, without search statistics.
        visits: Option<usize>,
    },
    /// Incomplete or horizon-truncated path that is still playable (for example
    /// MAPF partial plan or Field D* partial path).
    Partial {
        route: Vec<RoutePoint>,
        cost: PathCostValue,
        visits: usize,
        reason: String,
    },
    /// Solver-supplied fallback path when the preferred outcome was unavailable.
    Fallback {
        route: Vec<RoutePoint>,
        cost: PathCostValue,
        visits: usize,
        reason: String,
    },
    /// Search finished without a path; `visits` still reflects expansions when known.
    NoPath { visits: Option<usize> },
    /// Adapter, assignment, projection, or search failure with a stage tag.
    Error { stage: String, message: String },
}

impl AgentOutcome {
    /// Maps this outcome to the playback [`RouteQuality`] enum.
    pub fn quality(&self) -> RouteQuality {
        match self {
            Self::Preview { preview, .. } => preview.quality(),
            Self::Found { .. } => RouteQuality::Found,
            Self::Partial { .. } => RouteQuality::Partial,
            Self::Fallback { .. } => RouteQuality::Fallback,
            Self::NoPath { .. } => RouteQuality::NoPath,
            Self::Error { .. } => RouteQuality::Error,
        }
    }

    /// Playable polyline when present; `None` for NoPath and Error.
    pub fn route(&self) -> Option<&[RoutePoint]> {
        match self {
            Self::Preview { route, .. } => (!route.is_empty()).then_some(route),
            Self::Found { route, .. }
            | Self::Partial { route, .. }
            | Self::Fallback { route, .. } => Some(route),
            Self::NoPath { .. } | Self::Error { .. } => None,
        }
    }
}

/// Aggregate success of a multi-Agent batch (all found, mixed, or all failed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchRunOutcome {
    /// Every Agent outcome is [`AgentOutcome::Found`].
    AllFound,
    /// At least one success-quality route and at least one failure among Agents.
    Mixed,
    /// No playable success; every Agent is NoPath or Error (or the batch is empty).
    AllFailed,
}

/// Normalized result of running one descriptor against the current Agent→Goal set.
///
/// Adapters fill per-Agent outcomes and optional MAPF metrics; the dispatch layer
/// stamps `solve_ms`, revisions, and budget disclosure. Convert to playback with
/// [`RunReport::to_timeline`].
#[derive(Debug, Clone)]
pub struct RunReport {
    /// Registry solver that produced this report.
    pub solver: SolverId,
    /// Shared-goal evidence belongs to the batch, not its first Agent.
    pub shared_preview: Option<preview::Preview>,
    /// Aggregate batch outcome across selected agents.
    pub outcome: BatchRunOutcome,
    /// Agent entity iid → outcome for every participant considered in the batch.
    pub agents: BTreeMap<String, AgentOutcome>,
    /// End-to-end wall time for the run at the dispatch layer (milliseconds).
    pub solve_ms: f64,
    /// Separately instrumented build/preparation portion, when the adapter
    /// exposes a trustworthy phase boundary.
    pub preparation_ms: Option<f64>,
    /// Separately instrumented incremental-replanning portion, when the
    /// adapter exposes a trustworthy phase boundary.
    pub replanning_ms: Option<f64>,
    /// Adapter and lifecycle notes shown in diagnostics (cache reuse, objective, …).
    pub native_notes: Vec<String>,
    /// User-visible disclosure when a configured expansion budget cannot be
    /// passed through the selected adapter's public request API.
    pub budget_disclosure: Option<String>,
    /// MAPF plan makespan when the starter planner reports metrics.
    pub mapf_makespan: Option<usize>,
    /// MAPF sum-of-costs when the starter planner reports metrics.
    pub mapf_sum_of_costs: Option<u64>,
    /// True when the MAPF starter failed or returned only a partial plan.
    pub mapf_failed: bool,
    /// Optional MAPF failure detail for status chrome and profiles.
    pub mapf_failure_reason: Option<String>,
    /// Authored starts that remain visible for MAPF participants absent from a
    /// failed partial plan. These are not solver routes.
    pub stationary_starts: BTreeMap<String, RoutePoint>,
    /// Document/input revision stamped by dispatch after the run.
    pub input_revision: u64,
    /// Assignment-state revision stamped by dispatch after the run.
    pub assignment_revision: u64,
    /// Level-aware surface identity for cache/report attribution.
    pub surface_key: Option<crate::document::SurfaceKey>,
    /// Session case selection used for this run.
    pub case_selection: CaseSelection,
    /// Soft pack provenance when the active level carries LevelMeta.
    pub pack_id: Option<String>,
    /// Soft harness kind label when present.
    pub harness_kind: Option<String>,
    /// Stable layout/level identifier (LDtk level identifier).
    pub level_identifier: Option<String>,
}

impl RunReport {
    pub(crate) fn preview(&self) -> Option<&preview::Preview> {
        if let Some(shared) = &self.shared_preview {
            return Some(shared);
        }
        match self.agents.values().next()? {
            AgentOutcome::Preview { preview, .. } => Some(preview),
            _ => None,
        }
    }

    /// Builds a multi-Agent [`RouteTimeline`] for playback from this report.
    pub fn to_timeline(&self) -> RouteTimeline {
        RouteTimeline::from_report(self)
    }
}

/// Session-tunable knobs shared across solvers (budget, HPA* cluster, MAPF, TRA*).
#[derive(Debug, Clone)]
pub struct SolverSettings {
    /// Optional max expansions; omitted means unlimited where the adapter supports it.
    pub budget_expansions: Option<usize>,
    /// HPA* cluster size used when building or reusing prepared hierarchical grids.
    pub hpa_cluster_size: usize,
    /// Cap on flow-field path sampling steps from start toward Goal.
    pub flow_max_steps: usize,
    /// MAPF starter planning horizon in timesteps.
    pub mapf_max_timesteps: usize,
    /// MAPF objective (sum-of-costs or makespan) passed to the starter planner.
    pub mapf_objective: condor_grid::MapfObjective,
    /// TRA* prepared cache / waypoint database policy for navmesh TRA*.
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

/// TRA* prepared-cache policy selected in the Path Lab for navmesh TRA*.
///
/// Each variant maps to a distinct owner-crate builder; changing policy rebuilds
/// the session `navmesh::TraRuntime` on the next TRA* run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraCachePolicy {
    /// Baseline prepared TRA* without an extra waypoint/portal cache layer.
    None,
    /// Eager portal-transition cache.
    PortalTransitionEager,
    /// Static waypoint database.
    WaypointStatic,
    /// Lazy query-time waypoint materialization.
    WaypointLazyQuery,
    /// Adaptive LRU waypoint cache.
    WaypointAdaptiveLru,
    /// Two-tier LRU waypoint cache.
    WaypointTwoTierLru,
    /// Cost-aware eviction waypoint cache.
    WaypointCostAwareEviction,
    /// Fixed admission-threshold waypoint policy.
    WaypointFixedAdmissionThreshold,
    /// Fixed promotion-rule waypoint policy.
    WaypointFixedPromotionRule,
    /// Fixed demotion-rule waypoint policy.
    WaypointFixedDemotionRule,
    /// Bundled policy profile v1.
    WaypointPolicyProfileV1,
}

impl TraCachePolicy {
    /// Stable slug for UI labels and TRA* native notes.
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

    /// Every selectable TRA* cache policy, in UI cycle order.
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

/// In-memory Path Lab solver session: selection, settings, last report, and caches.
///
/// Use [`run_solver_in_session`] so prepared grids, flow fields, fixed-source maps,
/// replanners, and TRA* survive across batches. Cold runs use standalone
/// [`run_solver`] without touching this session's `runtime`.
#[derive(Debug, Default)]
pub struct SolverSession {
    /// Index into [`all_descriptors`].
    pub selected: usize,
    pub settings: SolverSettings,
    /// Most recent report from [`run_solver_in_session`], if any.
    pub last_report: Option<RunReport>,
    /// Identifier remaps applied when projecting polygon/navmesh surfaces.
    pub projection_ids: ProjectionIdentifiers,
    /// Session-only case selection (never written to LDtk).
    pub case_selection: CaseSelection,
    /// Solver selection intent: Auto follows soft LevelMeta; UserPinned holds a pick.
    pub selection_intent: SelectionIntent,
    /// Tagged, revision-bound ownership for stateful solver lifecycles.
    ///
    /// Concrete owner objects live in `runtime`; this map exposes their tagged
    /// revision and per-Agent/per-Goal identities for metrics and invalidation.
    pub lifecycle: BTreeMap<SolverId, LifecycleState>,
    pub(crate) runtime: SolverRuntime,
}

/// Whether the user pinned a solver or Auto should re-pick on transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectionIntent {
    /// Re-select the endorsed solver when surface/compatibility changes.
    #[default]
    Auto,
    /// Keep the user's chosen registry id until they change it.
    UserPinned,
}

/// Concrete session-local owners for stateful public solver APIs.
///
/// Cleared when the active [`SurfaceKey`] changes (level switch, document edit,
/// or project reload). Partial clears also happen on IntGrid deltas via
/// [`SolverSession::apply_grid_delta`]. Assignment-only edits bump
/// [`SolverRuntime::case_revision`] without dropping geometry owners.
#[derive(Default)]
pub(crate) struct SolverRuntime {
    surface_key: Option<SurfaceKey>,
    /// Assignment/case grain; independent of geometry surface identity.
    case_revision: Option<u64>,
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
            .field("surface_key", &self.surface_key)
            .field("case_revision", &self.case_revision)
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
    fn invalidate_for_surface(&mut self, surface_key: &SurfaceKey) {
        if self.surface_key.as_ref() == Some(surface_key) {
            return;
        }
        self.surface_key = Some(surface_key.clone());
        self.prepared_grids.clear();
        self.prepared_any_angle = None;
        self.flow_fields.clear();
        self.fixed_source_maps.clear();
        self.discrete_replanners.clear();
        self.interpolated_replanners.clear();
        self.tra = None;
    }

    fn clear_geometry_owners(&mut self) {
        self.prepared_grids.clear();
        self.prepared_any_angle = None;
        self.flow_fields.clear();
        self.fixed_source_maps.clear();
        // Replanners and TRA* are updated in place by apply_grid_delta / rebuild paths.
    }
}

/// Session-local cache identity for one descriptor, bound to a [`SurfaceKey`].
///
/// Distinct from the descriptor kind [`Lifecycle`]: this enum records which
/// Agents/Goals/sources are known to the session maps. Identities are separate
/// from returned-route playback. Full runtime clear happens on surface key
/// change; IntGrid cell edits drop prepared/flow owners while updating
/// replanner owners in place.
///
/// Re-exported from the package root as `LifecycleState` (not `Lifecycle`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleState {
    /// Stateless one-shot; only tracks the surface last used.
    OneShot { surface_key: SurfaceKey },
    /// Prepared preprocess owner valid for this surface.
    Prepared { surface_key: SurfaceKey },
    /// Fixed-source map: Agent iid → Goal iid known to the continuous CSP cache.
    FixedSource {
        surface_key: SurfaceKey,
        sources: BTreeMap<String, String>,
    },
    /// Flow field: Goal iid → representative Agent iid for cache metrics.
    FlowField {
        surface_key: SurfaceKey,
        goals: BTreeMap<String, String>,
    },
    /// Replanner: Agent iid → Goal iid query marker for reinitialize-vs-replan.
    Replanner {
        surface_key: SurfaceKey,
        queries: BTreeMap<String, String>,
    },
    /// MAPF batch; no per-Agent prepared owner.
    Mapf { surface_key: SurfaceKey },
}

impl LifecycleState {
    fn surface_key(&self) -> &SurfaceKey {
        match self {
            Self::OneShot { surface_key }
            | Self::Prepared { surface_key }
            | Self::FixedSource { surface_key, .. }
            | Self::FlowField { surface_key, .. }
            | Self::Replanner { surface_key, .. }
            | Self::Mapf { surface_key } => surface_key,
        }
    }
}

impl SolverSession {
    /// Currently selected frozen descriptor (clamps a stale index to the last entry).
    pub fn descriptor(&self) -> &'static SolverDescriptor {
        &all_descriptors()[self.selected.min(all_descriptors().len() - 1)]
    }

    /// Selects a descriptor by registry id string. Returns `false` if unknown.
    pub fn select_by_id(&mut self, id: &str) -> bool {
        if let Some(index) = all_descriptors().iter().position(|d| d.id.0 == id) {
            self.selected = index;
            true
        } else {
            false
        }
    }

    /// Cycles selection forward through [`all_descriptors`] (wraps).
    pub fn next(&mut self) {
        let n = all_descriptors().len();
        self.selected = (self.selected + 1) % n;
    }

    /// Cycles selection backward through [`all_descriptors`] (wraps).
    pub fn prev(&mut self) {
        let n = all_descriptors().len();
        self.selected = (self.selected + n - 1) % n;
    }

    fn prepare_lifecycle(
        &mut self,
        desc: &SolverDescriptor,
        assignments: &AssignmentState,
        surface_key: &SurfaceKey,
    ) -> Vec<String> {
        let mut built = false;
        if let std::collections::btree_map::Entry::Vacant(entry) = self.lifecycle.entry(desc.id) {
            entry.insert(new_lifecycle_state(desc.lifecycle, surface_key.clone()));
            built = true;
        }
        let state = self.lifecycle.get_mut(&desc.id).expect("just inserted");
        if state.surface_key() != surface_key {
            *state = new_lifecycle_state(desc.lifecycle, surface_key.clone());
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
    /// surface key produced after the same edit (new document revision).
    pub fn apply_grid_delta(
        &mut self,
        point: condor_grid::Point,
        old: crate::document::TerrainKind,
        new: crate::document::TerrainKind,
        surface_key: SurfaceKey,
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
        self.runtime.surface_key = Some(surface_key.clone());
        // Static grid preparations and flow integrations are snapshots. Grid
        // edits invalidate them, while geometry maps and updated replanners
        // remain valid under their own contracts.
        self.runtime.clear_geometry_owners();
        self.lifecycle.retain(|_, state| {
            !matches!(
                state,
                LifecycleState::Prepared { .. } | LifecycleState::FlowField { .. }
            )
        });
        for state in self.lifecycle.values_mut() {
            match state {
                LifecycleState::OneShot { surface_key: key }
                | LifecycleState::Prepared { surface_key: key }
                | LifecycleState::FixedSource {
                    surface_key: key, ..
                }
                | LifecycleState::FlowField {
                    surface_key: key, ..
                }
                | LifecycleState::Replanner {
                    surface_key: key, ..
                }
                | LifecycleState::Mapf { surface_key: key } => *key = surface_key.clone(),
            }
        }
        let _ = old;
    }

    /// Records an assignment-only edit. Prepared geometry owners remain valid;
    /// per-Agent replanners compare their query marker on the next run and
    /// reinitialize only the Agent whose Goal changed.
    pub fn advance_query_revision(&mut self, case_revision: u64) {
        self.runtime.case_revision = Some(case_revision);
    }
}

fn new_lifecycle_state(lifecycle: Lifecycle, surface_key: SurfaceKey) -> LifecycleState {
    match lifecycle {
        Lifecycle::OneShot => LifecycleState::OneShot { surface_key },
        Lifecycle::Prepared => LifecycleState::Prepared { surface_key },
        Lifecycle::FixedSource => LifecycleState::FixedSource {
            surface_key,
            sources: BTreeMap::new(),
        },
        Lifecycle::FlowField => LifecycleState::FlowField {
            surface_key,
            goals: BTreeMap::new(),
        },
        Lifecycle::Replanner => LifecycleState::Replanner {
            surface_key,
            queries: BTreeMap::new(),
        },
        Lifecycle::Mapf => LifecycleState::Mapf { surface_key },
    }
}

/// Frozen registry of every runnable public planar Path Lab solver.
///
/// Excludes stubs and private candidates. Order is the TUI cycle order used by
/// [`SolverSession::next`] / [`SolverSession::prev`].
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
            "grid-terrain-skeleton",
            "Terrain Skeleton",
            "condor_grid::TerrainSkeleton",
            Grid,
            OneShot,
            WeightedTraversal,
            TraversalCost,
            "grid_preprocessing",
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

/// Projection compatibility for a descriptor using default identifier remaps.
///
/// Thin wrapper over the shared [`compatibility`] join with
/// [`CaseSelection::AllIndependent`] and empty assignment checks deferred to
/// pair collection. Prefer [`descriptor_compatibility_with_ids`] when the
/// session has custom projection identifiers.
pub fn descriptor_compatibility(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
) -> Result<(), String> {
    descriptor_compatibility_with_ids(desc, surface, &ProjectionIdentifiers::default())
}

/// Compatibility with the session's identifier remaps before a descriptor can
/// be run or picked.
///
/// Uses the single typed join with a **legal** default case selection for the
/// surface execution mode (One for SharedGoalBatch/JointMapf). Prefer
/// [`descriptor_compatibility_with_case`] when the session owns a case selection.
pub fn descriptor_compatibility_with_ids(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    projection_ids: &ProjectionIdentifiers,
) -> Result<(), String> {
    let selection = default_case_selection(surface);
    descriptor_compatibility_with_case(desc, surface, projection_ids, &selection)
}

/// Compatibility using an explicit session case selection.
pub fn descriptor_compatibility_with_case(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    projection_ids: &ProjectionIdentifiers,
    case_selection: &CaseSelection,
) -> Result<(), String> {
    let empty = AssignmentState::new(crate::document::AssignmentConfig::default(), 0);
    compatibility(desc, surface, &empty, projection_ids, case_selection, false)
        .map_err(|e| e.as_status_string())
}

/// Cold run of one descriptor: no session cache reuse.
///
/// Projects the surface, dispatches to the matching family adapter, and stamps
/// `solve_ms` plus revisions onto the [`RunReport`]. Prefer
/// [`run_solver_in_session`] when prepared/replanner/TRA* owners should survive.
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
        &CaseSelection::AllIndependent,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_solver_impl(
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    settings: &SolverSettings,
    projection_ids: &ProjectionIdentifiers,
    input_revision: u64,
    runtime: Option<&mut SolverRuntime>,
    case_selection: &CaseSelection,
) -> RunReport {
    let started = Instant::now();
    if let Err(message) =
        descriptor_compatibility_with_case(desc, surface, projection_ids, case_selection)
    {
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

    let grid_pairs = collect_pairs_for_case(surface, assignments, case_selection);
    let geometry_pairs = collect_geometry_pairs_for_case(surface, assignments, case_selection);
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
                    surface,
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
                surface,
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
                surface,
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
            stamp_report_identity(&mut report, surface, None);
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

/// Terrain Skeleton, stateful replanners, flow/MAPF, and fixed-source maps
/// do not accept a caller expansion budget for their query.
/// Keep the global UI control honest rather than silently claiming enforcement.
fn descriptor_supports_expansion_budget(desc: &SolverDescriptor) -> bool {
    !matches!(
        desc.id.0,
        "grid-terrain-skeleton"
            | "grid-flow-field"
            | "grid-d-star-lite"
            | "grid-lpa-star"
            | "grid-field-d-star"
            | "grid-mapf-starter"
            | "polygon-continuous-shortest-path-map"
    )
}

/// Runs through a session so lifecycle identities and prepared owners survive
/// independent query batches.
///
/// Invalidates `runtime` when [`SurfaceKey`] changes, refreshes
/// [`LifecycleState`] metrics notes, dispatches with session settings and
/// projection ids, and stores a clone on `session.last_report`. Standalone
/// [`run_solver`] remains available for intentional cold runs.
pub fn run_solver_in_session(
    session: &mut SolverSession,
    desc: &SolverDescriptor,
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    surface_key: SurfaceKey,
) -> RunReport {
    session.runtime.invalidate_for_surface(&surface_key);
    let lifecycle_notes = session.prepare_lifecycle(desc, assignments, &surface_key);
    let case_selection = session.case_selection.clone();
    let mut report = run_solver_impl(
        desc,
        surface,
        assignments,
        &session.settings,
        &session.projection_ids,
        surface_key.document_revision,
        Some(&mut session.runtime),
        &case_selection,
    );
    // `solve_ms` is the only end-to-end timer measured at this layer. Adapters
    // do not expose phase boundaries uniformly, so never relabel the complete
    // run as preparation or replanning work.
    report.native_notes.extend(lifecycle_notes);
    report.case_selection = session.case_selection.clone();
    stamp_report_identity(&mut report, surface, Some(surface_key));
    session.last_report = Some(report.clone());
    report
}

/// One Agent entity: iid plus resolved start/goal grid points and Goal iid, or
/// an assignment/projection error string for that Agent.
///
/// Geometry adapters ignore the grid points and resolve pixel pivots from entity
/// iids; the Goal iid in the `Ok` triple is still required.
pub type AgentPair = (
    String,
    Result<(condor_grid::Point, condor_grid::Point, String), String>,
);

#[allow(dead_code)]
fn collect_pairs(surface: &ActiveSurface, assignments: &AssignmentState) -> Vec<AgentPair> {
    collect_pairs_for_case(surface, assignments, &CaseSelection::AllIndependent)
}

/// Collect Agent→Goal pairs filtered by session case selection.
pub fn collect_pairs_for_case(
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    case_selection: &CaseSelection,
) -> Vec<AgentPair> {
    let cases = execution_cases(surface, &assignments.config.agent_identifier);
    let allowed: std::collections::BTreeSet<String> = match case_selection {
        CaseSelection::AllIndependent => cases.into_iter().flat_map(|c| c.agent_iids).collect(),
        CaseSelection::One(id) => cases
            .into_iter()
            .find(|c| c.case_id == *id)
            .map(|c| c.agent_iids.into_iter().collect())
            .unwrap_or_default(),
    };
    let mut pairs = collect_pairs_all(surface, assignments);
    pairs.retain(|(iid, _)| allowed.contains(iid) && assignments.participates(iid));
    pairs
}

fn collect_pairs_all(surface: &ActiveSurface, assignments: &AssignmentState) -> Vec<AgentPair> {
    let config = &assignments.config;
    let mut out = Vec::new();
    for agent in surface.agents(config) {
        if !assignments.participates(&agent.iid) {
            continue;
        }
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
#[allow(dead_code)]
fn collect_geometry_pairs(
    surface: &ActiveSurface,
    assignments: &AssignmentState,
) -> Vec<AgentPair> {
    collect_geometry_pairs_for_case(surface, assignments, &CaseSelection::AllIndependent)
}

fn collect_geometry_pairs_for_case(
    surface: &ActiveSurface,
    assignments: &AssignmentState,
    case_selection: &CaseSelection,
) -> Vec<AgentPair> {
    let cases = execution_cases(surface, &assignments.config.agent_identifier);
    let allowed: std::collections::BTreeSet<String> = match case_selection {
        CaseSelection::AllIndependent => cases.into_iter().flat_map(|c| c.agent_iids).collect(),
        CaseSelection::One(id) => cases
            .into_iter()
            .find(|c| c.case_id == *id)
            .map(|c| c.agent_iids.into_iter().collect())
            .unwrap_or_default(),
    };
    surface
        .agents(&assignments.config)
        .into_iter()
        .filter(|agent| allowed.contains(&agent.iid) && assignments.participates(&agent.iid))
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
        shared_preview: None,
        outcome: BatchRunOutcome::AllFailed,
        agents: surface
            .agents(&assignments.config)
            .into_iter()
            .filter(|agent| assignments.participates(&agent.iid))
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
        surface_key: None,
        case_selection: CaseSelection::default(),
        pack_id: surface.meta.as_ref().map(|m| m.pack_id.clone()),
        harness_kind: surface
            .meta
            .as_ref()
            .map(|m| m.harness_kind.as_str().to_string()),
        level_identifier: Some(surface.level_identifier.clone()),
    }
    .with_batch_error(stage, message)
}

fn stamp_report_identity(
    report: &mut RunReport,
    surface: &ActiveSurface,
    surface_key: Option<crate::document::SurfaceKey>,
) {
    report.surface_key = surface_key;
    report.pack_id = surface.meta.as_ref().map(|m| m.pack_id.clone());
    report.harness_kind = surface
        .meta
        .as_ref()
        .map(|m| m.harness_kind.as_str().to_string());
    report.level_identifier = Some(surface.level_identifier.clone());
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

/// Builds a [`RunReport`] skeleton from per-Agent outcomes and adapter notes.
///
/// Derives [`BatchRunOutcome`] from Found vs NoPath/Error counts. Leaves
/// `solve_ms` and revisions at zero for the dispatch layer to stamp.
pub(crate) fn batch_from_agents(
    solver: SolverId,
    agents: BTreeMap<String, AgentOutcome>,
    notes: Vec<String>,
) -> RunReport {
    let total = agents.len();
    let found = agents
        .values()
        .filter(|o| o.quality() == RouteQuality::Found)
        .count();
    let failed = agents
        .values()
        .filter(|o| matches!(o.quality(), RouteQuality::NoPath | RouteQuality::Error))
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
        shared_preview: None,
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
        surface_key: None,
        case_selection: CaseSelection::default(),
        pack_id: None,
        harness_kind: None,
        level_identifier: None,
    }
}

/// Converts a discrete grid [`condor_grid::Path`] into turn-indexed grid route points.
pub(crate) fn grid_route_points(path: &condor_grid::Path) -> Vec<RoutePoint> {
    path.steps()
        .iter()
        .enumerate()
        .map(|(turn, p)| RoutePoint::grid(turn, p.x, p.y))
        .collect()
}

/// Converts continuous points already in grid-cell coordinates (any-angle / Field D*)
/// into planar route points for playback.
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

/// Alias for the frozen descriptor slice returned by [`all_descriptors`].
pub type SolverRegistry = &'static [SolverDescriptor];
