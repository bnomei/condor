//! Public benchmark and capture coverage scorecard for Condor's curated surfaces.
//!
//! The scorecard is a reporting surface. It records whether a public entrypoint
//! currently has a benchmark artifact, only a capture target, or an explicit
//! public gap.
//!
//! # Examples
//!
//! ```
//! use condor::benchmark_scorecard::{BenchmarkScorecard, CoverageStatus};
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

const BENCHMARK_SCORECARD_ROWS: [BenchmarkScorecardRow; 20] = [
    BenchmarkScorecardRow {
        surface: "Static grid search (AStar/Bfs)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some("artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json"),
        capture_target: None,
        gap_note: None,
        rationale: "Uniform grid scenario pack keeps AStar/BFS on record for static pathfinding.",
    },
    BenchmarkScorecardRow {
        surface: "Story grid lab pack (AStar multi-query families)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("artifacts/benchmark-reports/astar-story-grid-lab-pack-v0-alpha.json"),
        capture_target: Some("seed_story_lab_reports"),
        gap_note: Some(
            "Path-cost and expansion gates are real CI; timing slopes are synthetic until wall-clock Criterion capture of story-grid-lab.",
        ),
        rationale: "S1 multi-query story-grid-lab (open/rooms/warehouse/comb/choke/maze) with candid discrimination gates; see docs/story-grid-lab-v0.md and StoryFamilyCatalog.",
    },
    BenchmarkScorecardRow {
        surface: "Story weighted lab pack (Dijkstra multi-query)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some(
            "artifacts/benchmark-reports/dijkstra-story-weighted-lab-pack-v0-alpha.json",
        ),
        capture_target: Some("seed_story_lab_reports"),
        gap_note: Some(
            "Weighted cost identity and hop-disagreement gates are real CI; timing slopes are synthetic until wall-clock Criterion capture of story-weighted-lab.",
        ),
        rationale: "S2 multi-query weighted bands/traps lab pack; see docs/story-weighted-any-angle-lab-v0.md and StoryFamilyCatalog.",
    },
    BenchmarkScorecardRow {
        surface: "Weighted grid search (Dijkstra)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Fixed weighted benchmark pack documents the current Dijkstra coverage.",
    },
    BenchmarkScorecardRow {
        surface: "Community-derived grid stress pack (AStar)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "artifacts/benchmark-reports/astar-community-benchmark-derived-scenario-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "Condor-owned derived families informed by Moving AI and Iron Harvest now have a canonical public benchmark artifact.",
    },
    BenchmarkScorecardRow {
        surface: "Any-angle grid paths (Anya)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some(
            "artifacts/benchmark-reports/anya-any-angle-benchmark-pack-v0-alpha.json",
        ),
        capture_target: Some("seed_any_angle_lab_reports"),
        gap_note: Some(
            "Full-pack report scenario count matches the fixture; timing slopes are synthetic via seed_any_angle_lab_reports until wall-clock Criterion.",
        ),
        rationale: "Any-angle fixture pack holds smoke plus S2 lab open/wall families; public timing coverage waits on honest wall-clock recapture.",
    },
    BenchmarkScorecardRow {
        surface: "Exact polygonal scenes (VisibilityGraph)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "artifacts/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json",
        ),
        capture_target: None,
        gap_note: None,
        rationale: "VisibilityGraph polygon scene pack serves as the exact polygonal baseline.",
    },
    BenchmarkScorecardRow {
        surface: "Continuous stress pack (VisibilityGraph)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some(
            "artifacts/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json",
        ),
        capture_target: Some("seed_continuous_stress_reports"),
        gap_note: Some(
            "Path-cost and pack identity are real; timing slopes are synthetic placeholders until wall-clock Criterion capture is checked in.",
        ),
        rationale: "Condor-owned continuous stress families provide discriminating VG/TFS path-cost surfaces beyond starter smoke scenes.",
    },
    BenchmarkScorecardRow {
        surface: "Continuous stress pack (TopologicalFractureSearch)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some(
            "artifacts/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json",
        ),
        capture_target: Some("seed_continuous_stress_reports"),
        gap_note: Some(
            "Path-cost and pack identity are real; timing slopes are synthetic placeholders until wall-clock Criterion capture is checked in.",
        ),
        rationale: "TFS stress reports share the continuous stress pack with VisibilityGraph for exact-cost portfolio comparison.",
    },
    BenchmarkScorecardRow {
        surface: "Repeated polygonal fixed-source queries",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some(
            "artifacts/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json",
        ),
        capture_target: Some("capture_continuous_shortest_path_map_report"),
        gap_note: Some(
            "SPM stress capture still deferred; story continuous depth documents repeated-query geometry for later capture_continuous_shortest_path_map_report extension.",
        ),
        rationale: "ContinuousShortestPathMap has deterministic capture evidence for preprocess-once, query-many fixed-source polygonal reuse on the starter pack; Criterion-backed coverage remains deferred. Stress-family repeated-query-static scenes (≥4 goals) exist in polygon-scene-stress-pack-v0 for future SPM capture extension.",
    },
    BenchmarkScorecardRow {
        surface: "Exact navmesh routing (TRAStarBuilder/TA*)",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some(
            "artifacts/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json",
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
        artifact_path: None,
        capture_target: Some("d-star-lite"),
        gap_note: None,
        rationale: "D* Lite coverage lives in its deterministic capture trace pack without a separate benchmark artifact.",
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
        artifact_path: Some("artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        capture_target: Some("capture_preprocessed_grid_report"),
        gap_note: None,
        rationale: "The preprocessed-grid report records the pass-through static baseline as a contract proof without claiming acceleration.",
    },
    BenchmarkScorecardRow {
        surface: "Prepared grid subgoal-graph foundation (SubgoalGraphBuilder)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        capture_target: Some("capture_preprocessed_grid_report"),
        gap_note: Some("Correctness-first foundation only; no large-map acceleration claim yet."),
        rationale: "SubgoalGraphBuilder is a PreprocessedGridBuilder consumer with A*-matched costs on starter scenarios; evidence lane is subgoal-graph-foundation.",
    },
    BenchmarkScorecardRow {
        surface: "Prepared grid HPA* consumer (HPAStarBuilder)",
        coverage_status: CoverageStatus::CaptureOnly,
        artifact_path: Some("artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        capture_target: Some("capture_preprocessed_grid_report"),
        gap_note: None,
        rationale: "The same report labels HPA* separately as the first concrete prepared-grid consumer, not as broad prepared-grid acceleration coverage.",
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
        artifact_path: Some("artifacts/solver-portfolios/solver-portfolio-catalog-v0.json"),
        capture_target: None,
        gap_note: None,
        rationale: "The solver catalog artifact enumerates the current recommendation matrix that the scorecard references.",
    },
    BenchmarkScorecardRow {
        surface: "Interpolated replanning capture catalog",
        coverage_status: CoverageStatus::Covered,
        artifact_path: Some("artifacts/replanning/interpolated-replanning-capture-catalog-v0.json"),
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
/// use condor::benchmark_scorecard::BenchmarkScorecard;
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
    /// Returns the static scorecard rows.
    #[must_use]
    pub const fn rows() -> &'static [BenchmarkScorecardRow] {
        &BENCHMARK_SCORECARD_ROWS
    }
}
