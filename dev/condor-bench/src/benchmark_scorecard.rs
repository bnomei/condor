//! Public benchmark and capture **coverage scorecard** for Condor's curated surfaces.
//!
//! Reporting surface only: each row states whether a public entrypoint has a
//! tracked Criterion/catalog **artifact**, only a **capture** target/trace pack,
//! or an explicit public **gap**. Complements [`crate::benchmark_progress_tracker`]
//! (stable row ids + evidence pointers) and [`crate::stability_matrix`] (readiness
//! class, not coverage).
//!
//! Static catalog — no filesystem reads at query time.
//!
//! # Examples
//!
//! ```
//! use condor_bench::benchmark_scorecard::{BenchmarkScorecard, CoverageStatus};
//!
//! let rows = BenchmarkScorecard::rows();
//! assert!(rows
//!     .iter()
//!     .any(|row| row.coverage_status == CoverageStatus::CaptureOnly));
//! ```

use serde::Serialize;

/// Coverage classification used by [`BenchmarkScorecardRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CoverageStatus {
    /// A tracked benchmark or catalog artifact exists.
    Covered,
    /// Coverage exists through a capture target or trace pack only.
    CaptureOnly,
    /// No public benchmark artifact currently exists.
    Gap,
}

impl CoverageStatus {
    /// Returns the stable export label for this coverage class.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            CoverageStatus::Covered => "covered",
            CoverageStatus::CaptureOnly => "capture-only",
            CoverageStatus::Gap => "gap",
        }
    }
}

/// One public coverage row in the benchmark scorecard.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct BenchmarkScorecardRow {
    /// Human-readable surface name.
    pub surface: &'static str,
    /// Current public coverage class.
    pub coverage_status: CoverageStatus,
    /// Canonical benchmark or catalog artifact path, if one exists.
    pub artifact_path: Option<&'static str>,
    /// CLI capture target, when coverage is capture-only.
    pub capture_target: Option<&'static str>,
    /// Explicit note for a known public coverage gap.
    pub gap_note: Option<&'static str>,
    /// Short rationale explaining the row.
    pub rationale: &'static str,
}

const BENCHMARK_SCORECARD_ROWS: [BenchmarkScorecardRow; 22] = [
    BenchmarkScorecardRow {
        surface: "Static grid search (AStar/Bfs)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some("target/condor/benchmark-reports/astar-scenario-pack-v0-alpha.json"),
        capture_target: None,
        gap_note: None,
        rationale: "Uniform grid scenario pack keeps AStar/BFS on record for static pathfinding.",
    },
    BenchmarkScorecardRow {
        surface: "Story grid lab pack (AStar multi-query families)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some("target/condor/benchmark-reports/astar-story-grid-lab-pack-v0-alpha.json"),
        capture_target: None,
        gap_note: None,
        rationale: "Wall-clock Criterion on story-grid-lab-pack-v0-alpha (152 scenarios: 120 lab + 32 stress open-field-128). Expansion gates remain CI; recapture with CONDOR_STORY_STRESS=1 CONDOR_BENCH_PACKS=story-grid.",
    },
    BenchmarkScorecardRow {
        surface: "Story weighted lab pack (Dijkstra multi-query)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/dijkstra-story-weighted-lab-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Wall-clock Criterion on story-weighted-lab-pack-v0-alpha (32 multi-query scenarios). Cost gates remain CI; recapture with CONDOR_BENCH_PACKS=story-weighted.",
    },
    BenchmarkScorecardRow {
        surface: "Weighted grid search (Dijkstra)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Fixed weighted benchmark pack documents the current Dijkstra coverage.",
    },
    BenchmarkScorecardRow {
        surface: "Community-derived grid stress pack (AStar)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/astar-community-benchmark-derived-scenario-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Condor-owned derived families informed by Moving AI and Iron Harvest now have a canonical public benchmark artifact.",
    },
    BenchmarkScorecardRow {
        surface: "Any-angle grid paths (Anya)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/anya-any-angle-hand-authored-benchmark.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Wall-clock Criterion on full any-angle pack (26 scenarios: smoke + 64x64 story open/walls). Sibling theta-star report also recaptured; LazyTheta* not scorecard-primary.",
    },
    BenchmarkScorecardRow {
        surface: "Exact polygonal scenes (VisibilityGraph)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "VisibilityGraph polygon scene pack serves as the exact polygonal baseline.",
    },
    BenchmarkScorecardRow {
        surface: "Continuous stress pack (VisibilityGraph)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Wall-clock Criterion capture on polygon-scene-stress-pack-v0-alpha (17 scenes) with exact path-cost portfolio vs TFS; use CONDOR_BENCH_PACKS=continuous-stress for retargeted recapture.",
    },
    BenchmarkScorecardRow {
        surface: "Continuous stress pack (TopologicalFractureSearch)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Wall-clock Criterion capture on the continuous stress pack; exact costs match VisibilityGraph. Latency portfolio is family-dependent (see TFS keep note).",
    },
    BenchmarkScorecardRow {
        surface: "Repeated polygonal fixed-source queries",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some(
            "target/condor/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json",
        ),
        capture_target: Some("capture_continuous_shortest_path_map_report"),
        gap_note: Some(
            "Starter pack capture is primary; stress multi-goal artifact also published at continuous-shortest-path-map-polygon-scene-stress-pack-v0-alpha.json (cargo run -p condor-bench --example capture_continuous_shortest_path_map_report -- stress). Criterion-backed SPM coverage remains deferred.",
        ),
        rationale: "ContinuousShortestPathMap has deterministic capture evidence for preprocess-once, query-many fixed-source polygonal reuse on starter pack and stress repeated-query-static (4 goals, shared source).",
    },
    BenchmarkScorecardRow {
        surface: "Exact navmesh routing (TRAStarBuilder/TA*)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "target/condor/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Navmesh benchmark pack records the TA*/TRA* prepared intervals for practical navmesh routing.",
    },
    BenchmarkScorecardRow {
        surface: "Dynamic navmesh availability foundation",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: None,
        capture_target: Some("capture_dynamic_navmesh_report"),
        gap_note: None,
        rationale: "Dynamic navmesh evidence is limited to bounded cell/portal availability updates, prepared invalidation, and rebuild-backed prepared requery; it does not claim incremental repair, tactical routing, steering, or mesh generation.",
    },
    BenchmarkScorecardRow {
        surface: "Dynamic grid replanning (D* Lite capture)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("target/condor/benchmark-reports/replan-story-pack-v0.json"),
        capture_target: Some("capture_replan_story_report"),
        gap_note: Some(
            "replan-story-pack-v0: cost match always; off-path local-block expansion win ≥50%; on-path open-field may expand more than A*; CaptureOnly.",
        ),
        rationale: "D* Lite micro traces plus replan-story-pack-v0 (docs/replan-story-pack-v0.md, docs/abc-corpus-v0.md).",
    },
    BenchmarkScorecardRow {
        surface: "Interpolated dynamic replanning (FieldDStar capture)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: None,
        capture_target: Some("field-d-star"),
        gap_note: None,
        rationale: "FieldDStar trace packs document the interpolated replanning lane but still rely on capture artifacts.",
    },
    BenchmarkScorecardRow {
        surface: "Prepared static grid baseline (StaticPreparedGrid)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        capture_target: Some("capture_preprocessed_grid_report"),
        gap_note: Some(
            "Multi-query amortization: static-prepared-grid-story-multi-query-v0.json (lab) and static-prepared-grid-story-multi-query-stress-v0.json (open-field-128 × 32 + warehouse-128×96 × 64).",
        ),
        rationale: "The preprocessed-grid report records the pass-through static baseline as a contract proof without claiming acceleration.",
    },
    BenchmarkScorecardRow {
        surface: "Prepared grid subgoal-graph foundation (SubgoalGraphBuilder)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        capture_target: Some("capture_preprocessed_grid_report"),
        gap_note: Some(
            "Correctness-first foundation; A*-matched costs on story multi-query maps, but lab + S4 stress/scale totals do not justify an acceleration claim (see multi-query lab/stress artifacts).",
        ),
        rationale: "SubgoalGraphBuilder is a PreprocessedGridBuilder consumer with A*-matched costs on starter and story multi-query scenarios; evidence lane is subgoal-graph-foundation.",
    },
    BenchmarkScorecardRow {
        surface: "Prepared grid HPA* consumer (HPAStarBuilder)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        capture_target: Some("capture_preprocessed_grid_report"),
        gap_note: Some(
            "Story multi-query amortization (lab + open-field-128×32 + warehouse-128×96×64); A*-matched costs with full-run entrances (cluster_size=8). Still no acceleration claim.",
        ),
        rationale: "The foundation report labels HPA* as the first concrete prepared-grid consumer, not as broad prepared-grid acceleration coverage.",
    },
    BenchmarkScorecardRow {
        surface: "Flow field same-goal crowd baseline (FlowFieldBuilder)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("target/condor/benchmark-reports/flow-field-story-v0.json"),
        capture_target: Some("capture_flow_field_report"),
        gap_note: Some(
            "Build once per goal + N field samples vs N×A*; thesis multi-agent open/warehouse/rooms; anti-thesis N=1. Not MAPF; no automatic acceleration claim.",
        ),
        rationale: "Flow-field foundation records same-goal multi-agent amortization on a discriminating story pack (docs/abc-corpus-v0.md).",
    },
    BenchmarkScorecardRow {
        surface: "Prepared JPS+ cardinal jumps (JpsPlusBuilder)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("target/condor/benchmark-reports/jps-plus-story-v0.json"),
        capture_target: Some("capture_jps_plus_report"),
        gap_note: Some(
            "Cost-matched vs A* and online JPS on open/warehouse/maze story groups; 4-way open fields often short jumps — no automatic speed claim.",
        ),
        rationale: "JPS+ precomputes cardinal jump stops as a PreprocessedGridBuilder consumer (docs/jps-plus-v0.md, docs/abc-corpus-v0.md).",
    },
    BenchmarkScorecardRow {
        surface: "MAPF foundation and starter baseline",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: None,
        capture_target: Some("capture_mapf_report"),
        gap_note: None,
        rationale: "MAPF evidence is limited to Condor-owned validation fixtures and a bounded fixed-order starter planner baseline; it does not claim complete, optimal, or benchmark-comparable solver coverage.",
    },
    BenchmarkScorecardRow {
        surface: "Solver portfolio catalog",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some("target/condor/solver-portfolios/solver-portfolio-catalog-v0.json"),
        capture_target: None,
        gap_note: None,
        rationale: "The solver catalog artifact enumerates the current recommendation matrix that the scorecard references.",
    },
    BenchmarkScorecardRow {
        surface: "Interpolated replanning capture catalog",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some("target/condor/replanning/interpolated-replanning-capture-catalog-v0.json"),
        capture_target: None,
        gap_note: None,
        rationale: "The capture catalog artifact keeps the trace pack matrix explicitly recorded.",
    },
];

/// Static transparency surface over Condor's benchmark and capture coverage.
///
/// # Examples
///
/// ```
/// use condor_bench::benchmark_scorecard::BenchmarkScorecard;
///
/// let navmesh_row = BenchmarkScorecard::rows()
///     .iter()
///     .find(|row| row.surface.contains("navmesh"))
///     .expect("navmesh row");
///
/// assert!(navmesh_row.artifact_path.is_some());
/// ```
pub struct BenchmarkScorecard;

impl BenchmarkScorecard {
    /// Returns the static scorecard rows in declaration order.
    #[must_use]
    pub const fn rows() -> &'static [BenchmarkScorecardRow] {
        &BENCHMARK_SCORECARD_ROWS
    }
}
