//! Static **benchmark progress tracker** over Condor's curated benchmark surfaces.
//!
//! Export-first catalog: reuses scorecard coverage labels
//! ([`crate::benchmark_scorecard::CoverageStatus`]) while adding stable `row_id`s,
//! domain/family grouping, evidence kinds, and optional community-atlas
//! provenance. Capture tooling serializes [`BenchmarkProgressTracker::export`]
//! to JSON; Condor Lab browses [`BenchmarkProgressTracker::rows`].
//!
//! Does not run benches or read artifacts from disk.

use serde::Serialize;

use crate::benchmark_scorecard::CoverageStatus;

/// Stable progress status used by [`BenchmarkProgressRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BenchmarkProgressStatus {
    /// A tracked benchmark or catalog artifact exists.
    Covered,
    /// Coverage exists through a capture target or trace pack only.
    CaptureOnly,
    /// No public benchmark artifact currently exists.
    Gap,
}

impl BenchmarkProgressStatus {
    /// Returns the stable export label for this progress class.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Covered => CoverageStatus::Covered.label(),
            Self::CaptureOnly => CoverageStatus::CaptureOnly.label(),
            Self::Gap => CoverageStatus::Gap.label(),
        }
    }
}

/// Primary evidence class for a benchmark progress row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BenchmarkProgressEvidenceKind {
    /// Canonical benchmark or catalog artifact.
    Artifact,
    /// Capture command or trace-pack evidence without a dedicated benchmark artifact.
    Capture,
    /// Community-atlas provenance for Condor-owned derived families.
    AtlasProvenance,
    /// Explicitly tracked missing benchmark artifact.
    Gap,
}

impl BenchmarkProgressEvidenceKind {
    /// Returns the stable export label for this evidence class.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Artifact => "artifact",
            Self::Capture => "capture",
            Self::AtlasProvenance => "atlas-provenance",
            Self::Gap => "gap",
        }
    }
}

/// One static row in the benchmark progress tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BenchmarkProgressRow {
    /// Stable machine-readable row id.
    pub row_id: &'static str,
    /// Broad benchmark or productization domain.
    pub domain: &'static str,
    /// Optional family/group inside the domain.
    pub family: Option<&'static str>,
    /// Human-readable tracked surface.
    pub tracked_surface: &'static str,
    /// Stable progress status.
    pub status: BenchmarkProgressStatus,
    /// Primary evidence class.
    pub evidence_kind: BenchmarkProgressEvidenceKind,
    /// Canonical benchmark or catalog artifact path, if one exists.
    pub artifact_path: Option<&'static str>,
    /// Canonical documentation path, if one exists.
    pub doc_path: Option<&'static str>,
    /// Capture target or example command, when applicable.
    pub capture_target: Option<&'static str>,
    /// Community atlas family id, when this row is atlas-derived.
    pub atlas_family_id: Option<&'static str>,
    /// Cited community source name for atlas-derived rows.
    pub atlas_source_name: Option<&'static str>,
    /// Condor-owned provenance note for atlas-derived rows.
    pub atlas_provenance: Option<&'static str>,
    /// Optional evidence-pointer standing summary.
    pub standing_summary: Option<&'static str>,
    /// Explicit note for a known public coverage gap.
    pub gap_note: Option<&'static str>,
    /// Short rationale explaining the row.
    pub rationale: &'static str,
}

/// Versioned machine-readable tracker export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BenchmarkProgressExport {
    /// Stable schema version for the export envelope.
    pub schema_version: &'static str,
    /// Export producer for audit trails and release evidence.
    pub generated_by: &'static str,
    /// Canonical deterministic row set.
    pub rows: Vec<BenchmarkProgressExportRow>,
}

/// One row in the versioned machine-readable tracker export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BenchmarkProgressExportRow {
    /// Stable machine-readable row id.
    pub row_id: &'static str,
    /// Broad benchmark or productization domain.
    pub domain: &'static str,
    /// Optional family/group inside the domain.
    pub family: Option<&'static str>,
    /// Human-readable tracked surface.
    pub tracked_surface: &'static str,
    /// Stable progress status label.
    pub status: &'static str,
    /// Primary evidence class label.
    pub evidence_kind: &'static str,
    /// Structured evidence pointers for this row.
    pub evidence: BenchmarkProgressEvidencePointers,
    /// Optional evidence-pointer standing summary.
    pub standing_summary: Option<&'static str>,
    /// Explicit note for a known public coverage gap.
    pub gap_note: Option<&'static str>,
    /// Short rationale explaining the row.
    pub rationale: &'static str,
}

/// Structured evidence pointers for a tracker export row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BenchmarkProgressEvidencePointers {
    /// Canonical benchmark or catalog artifact path, if one exists.
    pub artifact_path: Option<&'static str>,
    /// Canonical documentation path, if one exists.
    pub doc_path: Option<&'static str>,
    /// Capture target or example command, when applicable.
    pub capture_target: Option<&'static str>,
    /// Community atlas family id, when this row is atlas-derived.
    pub atlas_family_id: Option<&'static str>,
    /// Cited community source name for atlas-derived rows.
    pub atlas_source_name: Option<&'static str>,
    /// Condor-owned provenance note for atlas-derived rows.
    pub atlas_provenance: Option<&'static str>,
}

impl From<&BenchmarkProgressRow> for BenchmarkProgressExportRow {
    fn from(row: &BenchmarkProgressRow) -> Self {
        Self {
            row_id: row.row_id,
            domain: row.domain,
            family: row.family,
            tracked_surface: row.tracked_surface,
            status: row.status.label(),
            evidence_kind: row.evidence_kind.label(),
            evidence: BenchmarkProgressEvidencePointers {
                artifact_path: row.artifact_path,
                doc_path: row.doc_path,
                capture_target: row.capture_target,
                atlas_family_id: row.atlas_family_id,
                atlas_source_name: row.atlas_source_name,
                atlas_provenance: row.atlas_provenance,
            },
            standing_summary: row.standing_summary,
            gap_note: row.gap_note,
            rationale: row.rationale,
        }
    }
}

const BENCHMARK_PROGRESS_ROWS: [BenchmarkProgressRow; 25] = [
    BenchmarkProgressRow {
        row_id: "grid-static-astar-bfs",
        domain: "grid",
        family: Some("static-grid"),
        tracked_surface: "Static grid search (AStar/Bfs)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some("target/condor/benchmark-reports/astar-scenario-pack-v0-alpha.json"),
        doc_path: Some("docs/benchmark-scorecard-v0.md"),
        capture_target: None,
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Canonical uniform grid scenario pack is published."),
        gap_note: None,
        rationale: "Uniform grid scenario pack keeps AStar/BFS on record for static pathfinding.",
    },
    BenchmarkProgressRow {
        row_id: "grid-story-lab-astar",
        domain: "grid",
        family: Some("story-grid-lab"),
        tracked_surface: "Story grid lab pack (AStar multi-query families)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some("target/condor/benchmark-reports/astar-story-grid-lab-pack-v0-alpha.json"),
        doc_path: Some("docs/story-grid-lab-v0.md"),
        capture_target: Some("capture_benchmark_report story-grid-lab astar"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Wall-clock Criterion published for 152 multi-query story-grid scenarios (120 lab + 32 stress).",
        ),
        gap_note: None,
        rationale: "StoryFamilyCatalog active grid-story-* rows; candid A*/BFS/RSR gates in tests/story_grid_lab_pack_v0.rs.",
    },
    BenchmarkProgressRow {
        row_id: "grid-story-weighted-lab-dijkstra",
        domain: "grid",
        family: Some("story-weighted-lab"),
        tracked_surface: "Story weighted lab pack (Dijkstra multi-query)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some(
            "target/condor/benchmark-reports/dijkstra-story-weighted-lab-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/story-weighted-any-angle-lab-v0.md"),
        capture_target: Some("capture_benchmark_report story-weighted-lab dijkstra"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Wall-clock Criterion published for 32 multi-query weighted story scenarios.",
        ),
        gap_note: None,
        rationale: "StoryFamilyCatalog active weighted story rows; see tests/story_weighted_lab_pack_v0.rs.",
    },
    BenchmarkProgressRow {
        row_id: "grid-weighted-dijkstra",
        domain: "grid",
        family: Some("weighted-grid"),
        tracked_surface: "Weighted grid search (Dijkstra)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some(
            "target/condor/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/benchmark-scorecard-v0.md"),
        capture_target: None,
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Canonical weighted grid benchmark pack is published."),
        gap_note: None,
        rationale: "Fixed weighted benchmark pack documents the current Dijkstra coverage.",
    },
    BenchmarkProgressRow {
        row_id: "grid-community-derived-astar",
        domain: "grid",
        family: Some("community-derived"),
        tracked_surface: "Community-derived grid stress pack (AStar)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::AtlasProvenance,
        artifact_path: Some(
            "target/condor/benchmark-reports/astar-community-benchmark-derived-scenario-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/community-benchmark-atlas-v0.md"),
        capture_target: None,
        atlas_family_id: Some("mai-rts-frontier,ih-raster-choke"),
        atlas_source_name: Some("Moving AI Benchmarks; Iron Harvest Benchmarks"),
        atlas_provenance: Some(
            "Condor-owned local fixtures derived from Moving AI-style frontier pressure and inspired by Iron Harvest raster choke pressure; no official upstream parity is claimed.",
        ),
        standing_summary: Some(
            "Canonical community-derived AStar benchmark artifact is published.",
        ),
        gap_note: None,
        rationale: "Condor-owned derived families now have a canonical public benchmark artifact with atlas provenance.",
    },
    BenchmarkProgressRow {
        row_id: "grid-any-angle-anya",
        domain: "grid",
        family: Some("any-angle"),
        tracked_surface: "Any-angle grid paths (Anya)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some(
            "target/condor/benchmark-reports/anya-any-angle-hand-authored-benchmark.json",
        ),
        doc_path: Some("docs/story-weighted-any-angle-lab-v0.md"),
        capture_target: Some("capture_benchmark_report any-angle anya"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Wall-clock Criterion published for full any-angle pack (26 scenarios).",
        ),
        gap_note: None,
        rationale: "Any-angle fixture pack holds smoke plus S2 lab open/wall families with honest wall-clock recapture.",
    },
    BenchmarkProgressRow {
        row_id: "polygonal-visibility-graph",
        domain: "polygonal",
        family: Some("exact-scenes"),
        tracked_surface: "Exact polygonal scenes (VisibilityGraph)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some(
            "target/condor/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/benchmark-scorecard-v0.md"),
        capture_target: None,
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Canonical exact polygonal scene pack is published."),
        gap_note: None,
        rationale: "VisibilityGraph polygon scene pack serves as the exact polygonal baseline.",
    },
    BenchmarkProgressRow {
        row_id: "polygonal-continuous-stress-visibility-graph",
        domain: "polygonal",
        family: Some("continuous-stress"),
        tracked_surface: "Continuous stress pack (VisibilityGraph)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some(
            "target/condor/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/continuous-stress-pack-v0.md"),
        capture_target: Some("capture_benchmark_report continuous-stress visibility-graph"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Wall-clock Criterion + path-cost portfolio published for continuous stress (17 scenes).",
        ),
        gap_note: None,
        rationale: "Stress families (macro boulder, U-trap, pillar forest, repeated-query, separators) discriminate continuous solvers beyond starter smoke scenes.",
    },
    BenchmarkProgressRow {
        row_id: "polygonal-continuous-stress-tfs",
        domain: "polygonal",
        family: Some("continuous-stress"),
        tracked_surface: "Continuous stress pack (TopologicalFractureSearch)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some(
            "target/condor/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/continuous-stress-pack-v0.md"),
        capture_target: Some(
            "capture_benchmark_report continuous-stress topological-fracture-search",
        ),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Wall-clock Criterion published; path costs match VG. Family latency portfolio drives keep/revert (see tfs-engineering-baseline-keep-v0).",
        ),
        gap_note: None,
        rationale: "TFS stress path-cost + wall-clock evidence for original-algo keep/revert claims (G-CONT-ORIG).",
    },
    BenchmarkProgressRow {
        row_id: "polygonal-repeated-fixed-source",
        domain: "polygonal",
        family: Some("repeated-query"),
        tracked_surface: "Repeated polygonal fixed-source queries",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: Some(
            "target/condor/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/benchmark-scorecard-v0.md"),
        capture_target: Some("capture_continuous_shortest_path_map_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Capture evidence records preprocess-once, query-many on starter pack; stress multi-goal group also captured.",
        ),
        gap_note: Some(
            "Stress artifact: continuous-shortest-path-map-polygon-scene-stress-pack-v0-alpha.json (`capture … -- stress`). Criterion SPM coverage deferred.",
        ),
        rationale: "ContinuousShortestPathMap has deterministic repeated-query capture evidence on starter and stress repeated-query-static (shared-source multi-goal), but not a Criterion-backed pack.",
    },
    BenchmarkProgressRow {
        row_id: "navmesh-ta-star",
        domain: "navmesh",
        family: Some("exact-routing"),
        tracked_surface: "Exact navmesh routing (TRAStarBuilder/TA*)",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some(
            "target/condor/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json",
        ),
        doc_path: Some("docs/benchmark-scorecard-v0.md"),
        capture_target: None,
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Canonical TA*/TRA* navmesh benchmark pack is published."),
        gap_note: None,
        rationale: "Navmesh benchmark pack records the prepared intervals for practical navmesh routing.",
    },
    BenchmarkProgressRow {
        row_id: "navmesh-dynamic-availability-foundation",
        domain: "navmesh",
        family: Some("dynamic-availability"),
        tracked_surface: "Dynamic navmesh availability foundation",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: None,
        doc_path: Some("docs/dynamic-navmesh-update-foundation-v0.md"),
        capture_target: Some("capture_dynamic_navmesh_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Capture evidence covers rebuild-backed availability updates only."),
        gap_note: None,
        rationale: "Dynamic navmesh evidence is bounded to cell/portal availability updates, prepared invalidation, and rebuild-backed prepared requery.",
    },
    BenchmarkProgressRow {
        row_id: "grid-dstar-lite-capture",
        domain: "grid",
        family: Some("dynamic-replanning"),
        tracked_surface: "Dynamic grid replanning (D* Lite capture)",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: Some("target/condor/benchmark-reports/replan-story-pack-v0.json"),
        doc_path: Some("docs/replan-story-pack-v0.md"),
        capture_target: Some("capture_replan_story_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Micro traces + replan-story pack with incremental D* Lite vs restart A*.",
        ),
        gap_note: Some(
            "Cost match always; off-path local updates expand ≤50% of restart A* on ≥50% of those traces; CaptureOnly.",
        ),
        rationale: "D* Lite (LPA*-backed) story pack measures update→replan vs cold A* (docs/abc-corpus-v0.md).",
    },
    BenchmarkProgressRow {
        row_id: "grid-field-d-star-capture",
        domain: "grid",
        family: Some("dynamic-replanning"),
        tracked_surface: "Interpolated dynamic replanning (FieldDStar capture)",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: None,
        doc_path: Some("docs/interpolated-replanning-capture-catalog-v0.md"),
        capture_target: Some("field-d-star"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Interpolated replanning evidence is currently trace-pack based."),
        gap_note: None,
        rationale: "FieldDStar trace packs document the interpolated replanning lane but still rely on capture artifacts.",
    },
    BenchmarkProgressRow {
        row_id: "grid-static-prepared-baseline",
        domain: "grid",
        family: Some("preprocessed-grid"),
        tracked_surface: "Prepared static grid baseline (StaticPreparedGrid)",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: Some("target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        doc_path: Some("docs/preprocessed-grid-foundation-v0.md"),
        capture_target: Some("capture_preprocessed_grid_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Foundation + story multi-query amortization captures exist; no acceleration claim.",
        ),
        gap_note: Some(
            "Lab + S4 stress multi-query: open-field-128×32 and warehouse-128×96×64 (capture_preprocessed_grid_multi_query_report).",
        ),
        rationale: "The preprocessed-grid report records the pass-through static baseline without claiming acceleration.",
    },
    BenchmarkProgressRow {
        row_id: "grid-subgoal-graph-foundation",
        domain: "grid",
        family: Some("preprocessed-grid"),
        tracked_surface: "Prepared grid subgoal-graph foundation (SubgoalGraphBuilder)",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: Some("target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        doc_path: Some("docs/subgoal-graph-foundation-v0.md"),
        capture_target: Some("capture_preprocessed_grid_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "A*-matched costs on starter and story multi-query; lab + S4 scale do not justify acceleration claims.",
        ),
        gap_note: Some(
            "See multi-query lab/stress artifacts; S4 warehouse-128×96×64 still no prep win vs online A*.",
        ),
        rationale: "SubgoalGraphBuilder implements PreprocessedGridBuilder with A*-matched path costs on starter and story multi-query scenarios.",
    },
    BenchmarkProgressRow {
        row_id: "grid-hpa-star-consumer",
        domain: "grid",
        family: Some("preprocessed-grid"),
        tracked_surface: "Prepared grid HPA* consumer (HPAStarBuilder)",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: Some("target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json"),
        doc_path: Some("docs/preprocessed-grid-foundation-v0.md"),
        capture_target: Some("capture_preprocessed_grid_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "First prepared-grid consumer; A*-matched costs on story lab + S4 scale after full-run entrances.",
        ),
        gap_note: Some(
            "Lab + open-field-128×32 + warehouse-128×96×64 multi-query; no acceleration claim (query stitch cost dominates).",
        ),
        rationale: "The report labels HPA* separately as a concrete prepared-grid consumer, not broad prepared-grid acceleration coverage.",
    },
    BenchmarkProgressRow {
        row_id: "grid-flow-field-same-goal",
        domain: "grid",
        family: Some("flow-field"),
        tracked_surface: "Flow field same-goal crowd baseline (FlowFieldBuilder)",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: Some("target/condor/benchmark-reports/flow-field-story-v0.json"),
        doc_path: Some("docs/flow-field-foundation-v0.md"),
        capture_target: Some("capture_flow_field_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Same-goal integration+direction field; multi-agent sample capture vs N×A*; not MAPF.",
        ),
        gap_note: Some(
            "See flow-field-story-v0.json and docs/abc-corpus-v0.md; N=1 is anti-thesis for speed claims.",
        ),
        rationale: "Flow fields amortize one build across many agents sharing a goal; distinct from point-to-point prep multi-query.",
    },
    BenchmarkProgressRow {
        row_id: "grid-jps-plus-prepared",
        domain: "grid",
        family: Some("preprocessed-grid"),
        tracked_surface: "Prepared JPS+ cardinal jumps (JpsPlusBuilder)",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: Some("target/condor/benchmark-reports/jps-plus-story-v0.json"),
        doc_path: Some("docs/jps-plus-v0.md"),
        capture_target: Some("capture_jps_plus_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Precomputed 4-way jump stops; A*/online-JPS cost match on discriminating story maps.",
        ),
        gap_note: Some(
            "Open-field 4-way jumps are often length-1; maze is anti-thesis; see jps-plus-story-v0.json.",
        ),
        rationale: "JPS+ is a light prep consumer over Condor's existing cardinal JPS model.",
    },
    BenchmarkProgressRow {
        row_id: "mapf-foundation-starter-baseline",
        domain: "mapf",
        family: Some("foundation"),
        tracked_surface: "MAPF foundation and starter baseline",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: None,
        doc_path: Some("docs/mapf-foundation-v0.md"),
        capture_target: Some("capture_mapf_report"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Capture evidence covers fixtures and bounded fixed-order starter planning.",
        ),
        gap_note: None,
        rationale: "MAPF evidence is limited to validation fixtures and a bounded fixed-order starter planner baseline.",
    },
    BenchmarkProgressRow {
        row_id: "solver-portfolio-catalog",
        domain: "productization",
        family: Some("solver-portfolio"),
        tracked_surface: "Solver portfolio catalog",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some("target/condor/solver-portfolios/solver-portfolio-catalog-v0.json"),
        doc_path: Some("docs/solver-portfolio-catalog-export-v0.md"),
        capture_target: Some("capture_solver_portfolio_catalog"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Recommendation matrix export is published."),
        gap_note: None,
        rationale: "The solver catalog artifact enumerates the current recommendation matrix.",
    },
    BenchmarkProgressRow {
        row_id: "interpolated-replanning-capture-catalog",
        domain: "productization",
        family: Some("replanning"),
        tracked_surface: "Interpolated replanning capture catalog",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::Artifact,
        artifact_path: Some("target/condor/replanning/interpolated-replanning-capture-catalog-v0.json"),
        doc_path: Some("docs/interpolated-replanning-capture-catalog-v0.md"),
        capture_target: Some("capture_interpolated_replanning_capture_catalog"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some("Capture catalog export is published."),
        gap_note: None,
        rationale: "The capture catalog artifact keeps the interpolated trace pack matrix recorded.",
    },
    BenchmarkProgressRow {
        row_id: "condor-lab-readiness-browser",
        domain: "productization",
        family: Some("condor-lab"),
        tracked_surface: "Condor Lab readiness browser",
        status: BenchmarkProgressStatus::CaptureOnly,
        evidence_kind: BenchmarkProgressEvidenceKind::Capture,
        artifact_path: None,
        doc_path: Some("docs/condor-lab-tui-v0.md"),
        capture_target: Some("cargo run -p condor-lab --bin condor-lab -- --summary"),
        atlas_family_id: None,
        atlas_source_name: None,
        atlas_provenance: None,
        standing_summary: Some(
            "Read-only TUI summary consumes public catalogs and readiness APIs.",
        ),
        gap_note: None,
        rationale: "Condor Lab is represented as a consumer of public tracker/readiness surfaces rather than an owner of tracker data.",
    },
    BenchmarkProgressRow {
        row_id: "atlas-mai-rts-frontier",
        domain: "community-atlas",
        family: Some("mai-rts-frontier"),
        tracked_surface: "Moving AI RTS Frontier derived family",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::AtlasProvenance,
        artifact_path: Some("target/condor/catalogs/community-benchmark-atlas-v0.json"),
        doc_path: Some("docs/community-benchmark-atlas-v0.md"),
        capture_target: Some("capture_community_benchmark_atlas"),
        atlas_family_id: Some("mai-rts-frontier"),
        atlas_source_name: Some("Moving AI Benchmarks"),
        atlas_provenance: Some(
            "Derived from Moving AI's RTS-style low-linearity frontier layouts and bucketed scenario-selection discipline; not an official Moving AI map.",
        ),
        standing_summary: Some("Atlas export records the local family and staged scenario rows."),
        gap_note: None,
        rationale: "Atlas provenance keeps the community-derived benchmark evidence auditable without redistributing upstream assets.",
    },
    BenchmarkProgressRow {
        row_id: "atlas-ih-raster-choke",
        domain: "community-atlas",
        family: Some("ih-raster-choke"),
        tracked_surface: "Iron Harvest Raster Choke inspired family",
        status: BenchmarkProgressStatus::Covered,
        evidence_kind: BenchmarkProgressEvidenceKind::AtlasProvenance,
        artifact_path: Some("target/condor/catalogs/community-benchmark-atlas-v0.json"),
        doc_path: Some("docs/community-benchmark-atlas-v0.md"),
        capture_target: Some("capture_community_benchmark_atlas"),
        atlas_family_id: Some("ih-raster-choke"),
        atlas_source_name: Some("Iron Harvest Benchmarks"),
        atlas_provenance: Some(
            "Inspired by Iron Harvest rasterization-sensitive choke pressure and cross-surface intent; uses only Condor-owned local fixtures.",
        ),
        standing_summary: Some("Atlas export records the local family and staged scenario rows."),
        gap_note: None,
        rationale: "Atlas provenance keeps the community-inspired benchmark evidence auditable without claiming official upstream parity.",
    },
];

/// Static export-first benchmark progress tracker.
///
/// Rows are defined at compile time. [`Self::export`] sorts by `row_id` for
/// deterministic JSON capture; it does not read the filesystem.
pub struct BenchmarkProgressTracker;

impl BenchmarkProgressTracker {
    /// Returns the static tracker rows in deterministic export order.
    #[must_use]
    pub const fn rows() -> &'static [BenchmarkProgressRow] {
        &BENCHMARK_PROGRESS_ROWS
    }

    /// Returns the versioned export envelope with rows ordered by stable row id.
    #[must_use]
    pub fn export() -> BenchmarkProgressExport {
        let mut rows = BENCHMARK_PROGRESS_ROWS
            .iter()
            .map(BenchmarkProgressExportRow::from)
            .collect::<Vec<_>>();
        rows.sort_by(|left, right| left.row_id.cmp(right.row_id));

        BenchmarkProgressExport {
            schema_version: "benchmark-progress-tracker-v0",
            generated_by: "condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::export",
            rows,
        }
    }
}
