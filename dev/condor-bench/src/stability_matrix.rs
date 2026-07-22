//! External-facing stability classification over Condor's curated surfaces.
//!
//! Turns solver-portfolio recommendation status, benchmark/capture evidence, and
//! supporting docs into one **stable / watch-only / supporting** statement per
//! surface. Complements the scorecard (coverage) and portfolio (which solver to
//! call); this matrix answers “how ready is this surface for default use?”.
//!
//! Static catalog only — no filesystem reads. Export via the capture example
//! documented on each row's evidence pointers.
//!
//! # Examples
//!
//! ```
//! use condor_bench::stability_matrix::{StabilityClass, StabilityMatrix};
//!
//! let rows = StabilityMatrix::rows();
//! assert!(rows
//!     .iter()
//!     .any(|row| row.stability_class == StabilityClass::WatchOnly));
//! ```

use serde::Serialize;

/// Public support class for a curated Condor surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StabilityClass {
    /// Recommended as a stable public default.
    Stable,
    /// Publicly visible, but still expanding or not yet a default.
    WatchOnly,
    /// Supporting or reference-only surface rather than a primary default.
    Supporting,
}

impl StabilityClass {
    /// Returns the stable export label for this class.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            StabilityClass::Stable => "stable",
            StabilityClass::WatchOnly => "watch-only",
            StabilityClass::Supporting => "supporting",
        }
    }
}

/// One row in the external-facing stability matrix.
#[derive(Debug, Clone, Serialize)]
pub struct StabilityMatrixRow {
    /// Human-readable surface name.
    pub surface: &'static str,
    /// Current stability class for the surface.
    pub stability_class: StabilityClass,
    /// Primary public entrypoint or doc anchor.
    pub entrypoint: &'static str,
    /// Evidence sources that justify the current class.
    pub evidence: &'static [&'static str],
    /// Optional clarifying note.
    pub note: Option<&'static str>,
}

const STABILITY_MATRIX_ROWS: [StabilityMatrixRow; 18] = [
    StabilityMatrixRow {
        surface: "Static grid search (AStar/Bfs)",
        stability_class: StabilityClass::Stable,
        entrypoint: "AStar",
        evidence: &[
            "SolverPortfolio UseNow pick",
            "target/condor/benchmark-reports/astar-scenario-pack-v0-alpha.json",
        ],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Weighted grid search (Dijkstra)",
        stability_class: StabilityClass::Stable,
        entrypoint: "Dijkstra",
        evidence: &[
            "SolverPortfolio UseNow pick",
            "target/condor/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json",
        ],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Any-angle grid paths (Anya)",
        stability_class: StabilityClass::Stable,
        entrypoint: "Anya",
        evidence: &[
            "SolverPortfolio UseNow pick",
            "target/condor/benchmark-reports/anya-any-angle-hand-authored-benchmark.json",
        ],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Exact polygonal scenes (VisibilityGraph)",
        stability_class: StabilityClass::Stable,
        entrypoint: "VisibilityGraph",
        evidence: &[
            "SolverPortfolio UseNow pick",
            "target/condor/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json",
        ],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Continuous stress polygonal portfolio (VG/TFS)",
        stability_class: StabilityClass::WatchOnly,
        entrypoint: "load_polygon_scene_stress_pack",
        evidence: &[
            "docs/continuous-stress-pack-v0.md",
            "target/condor/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json",
            "target/condor/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json",
        ],
        note: Some(
            "Discriminating continuous stress pack is published; algorithm standings may still shift as TFS engineering proceeds.",
        ),
    },
    StabilityMatrixRow {
        surface: "Repeated polygonal fixed-source queries",
        stability_class: StabilityClass::Supporting,
        entrypoint: "ContinuousShortestPathMap",
        evidence: &[
            "SolverPortfolio UseNow pick",
            "docs/consumer-surface-index-v0.md",
            "target/condor/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json",
        ],
        note: Some(
            "Capture evidence exists for fixed-source repeated polygonal queries; this remains supporting because the lane is not yet a Criterion-backed canonical benchmark pack.",
        ),
    },
    StabilityMatrixRow {
        surface: "Exact navmesh routing (TRAStarBuilder/PreparedNavmeshBuilder)",
        stability_class: StabilityClass::Stable,
        entrypoint: "TRAStarBuilder",
        evidence: &[
            "SolverPortfolio UseNow pick",
            "target/condor/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json",
        ],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Dynamic navmesh availability foundation",
        stability_class: StabilityClass::Supporting,
        entrypoint: "DynamicNavmeshState",
        evidence: &[
            "docs/dynamic-navmesh-update-foundation-v0.md",
            "capture target capture_dynamic_navmesh_report",
        ],
        note: Some(
            "Rebuild-only foundation for bounded cell/portal availability updates; prepared data is invalidated and rebuilt, not repaired in place.",
        ),
    },
    StabilityMatrixRow {
        surface: "Dynamic grid replanning (D* Lite)",
        stability_class: StabilityClass::WatchOnly,
        entrypoint: "DStarLite",
        evidence: &["SolverPortfolio UseNow pick", "capture target d-star-lite"],
        note: Some("Field guidance marks this lane as watch-only while it expands."),
    },
    StabilityMatrixRow {
        surface: "Interpolated dynamic replanning (FieldDStar)",
        stability_class: StabilityClass::WatchOnly,
        entrypoint: "FieldDStar",
        evidence: &[
            "SolverPortfolio Watch status",
            "capture target field-d-star",
        ],
        note: Some("FieldDStar remains watch-only until the interpolated lane settles further."),
    },
    StabilityMatrixRow {
        surface: "Prepared static grid baseline (StaticPreparedGrid)",
        stability_class: StabilityClass::Supporting,
        entrypoint: "StaticPreparedGrid",
        evidence: &[
            "docs/preprocessed-grid-foundation-v0.md",
            "target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json",
        ],
        note: Some(
            "This is a pass-through contract proof with separated build metadata, not an acceleration claim.",
        ),
    },
    StabilityMatrixRow {
        surface: "Prepared grid subgoal-graph foundation (SubgoalGraphBuilder)",
        stability_class: StabilityClass::WatchOnly,
        entrypoint: "SubgoalGraphBuilder",
        evidence: &[
            "docs/subgoal-graph-foundation-v0.md",
            "target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json",
        ],
        note: Some(
            "Correctness-first subgoal foundation only; no large-map acceleration claim until atlas evidence.",
        ),
    },
    StabilityMatrixRow {
        surface: "Prepared grid HPA* consumer (HPAStarBuilder)",
        stability_class: StabilityClass::WatchOnly,
        entrypoint: "HPAStarBuilder",
        evidence: &[
            "docs/preprocessed-grid-foundation-v0.md",
            "target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json",
        ],
        note: Some(
            "HPA* is the first concrete prepared-grid consumer; broader prepared-grid acceleration families remain outside this foundation.",
        ),
    },
    StabilityMatrixRow {
        surface: "MAPF foundation and starter baseline",
        stability_class: StabilityClass::Supporting,
        entrypoint: "condor::mapf",
        evidence: &[
            "docs/mapf-foundation-v0.md",
            "capture target capture_mapf_report",
        ],
        note: Some(
            "Supports validation semantics and a bounded fixed-order starter baseline only; no complete, optimal, or benchmark-comparable MAPF solver is claimed.",
        ),
    },
    StabilityMatrixRow {
        surface: "Solver portfolio catalog",
        stability_class: StabilityClass::Supporting,
        entrypoint: "SolverPortfolio::catalog",
        evidence: &["target/condor/solver-portfolios/solver-portfolio-catalog-v0.json"],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Consumer surface index discovery",
        stability_class: StabilityClass::Supporting,
        entrypoint: "condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog",
        evidence: &[
            "docs/consumer-surface-index-v0.md",
            "dev/condor-bench/examples/capture_consumer_surface_index.rs",
        ],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Interpolated replanning capture catalog",
        stability_class: StabilityClass::Supporting,
        entrypoint: "condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog",
        evidence: &[
            "target/condor/replanning/interpolated-replanning-capture-catalog-v0.json",
            "docs/interpolated-replanning-capture-catalog-v0.md",
        ],
        note: None,
    },
    StabilityMatrixRow {
        surface: "Benchmark progress tracker",
        stability_class: StabilityClass::Supporting,
        entrypoint: "condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::rows",
        evidence: &[
            "target/condor/catalogs/benchmark-progress-tracker-v0.json",
            "cargo run -p condor-bench --example capture_benchmark_progress_tracker",
        ],
        note: Some(
            "Static/export-first progress catalog; consumers can use the Rust API or regenerated JSON without a hosted service.",
        ),
    },
];

/// Static readiness matrix over Condor's curated public surfaces.
///
/// Rows are compile-time constants. Class labels feed release readiness and
/// the condor-lab TUI; they do not gate compilation or CI by themselves.
///
/// # Examples
///
/// ```
/// use condor_bench::stability_matrix::{StabilityClass, StabilityMatrix};
///
/// let stable_count = StabilityMatrix::rows()
///     .iter()
///     .filter(|row| row.stability_class == StabilityClass::Stable)
///     .count();
///
/// assert!(stable_count >= 4);
/// ```
pub struct StabilityMatrix;

impl StabilityMatrix {
    /// Returns the static stability rows in declaration order.
    #[must_use]
    pub const fn rows() -> &'static [StabilityMatrixRow] {
        &STABILITY_MATRIX_ROWS
    }
}
