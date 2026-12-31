//! Read-only catalog snapshot that backs Condor Lab sections and rows.
//!
//! Materialized once from portfolio, scorecard, progress tracker, consumer surface,
//! atlas, and stability APIs so the TUI never re-queries live loaders mid-session.
//! The only fallible path is community-atlas scenario indexing (embedded pack load).
//! Section builders map bench catalog rows into lab presentation shapes only.

use std::error::Error;

use condor_bench::{
    benchmark_progress_tracker::BenchmarkProgressTracker,
    benchmark_scorecard::{BenchmarkScorecard, BenchmarkScorecardRow},
    community_benchmark_atlas::CommunityBenchmarkAtlas,
    consumer_surface_index::{ConsumerSurfaceIndex, ConsumerSurfaceKind},
    solver_portfolio::SolverPortfolioCatalog,
    stability_matrix::StabilityMatrix,
};

/// Owned read-only snapshot of all Condor Lab sections and rows.
///
/// Built once per process invocation; safe to clone for rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CondorLabModel {
    sections: Vec<CondorLabSection>,
}

impl CondorLabModel {
    /// Builds a transient model from the current catalog APIs.
    ///
    /// Does not execute benchmarks, mutate artifacts, download datasets, or
    /// parse exported JSON artifacts.
    ///
    /// # Errors
    ///
    /// Returns an error when community-atlas scenario indexing fails to load
    /// or join the embedded derived pack.
    pub fn from_catalogs() -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            sections: vec![
                solver_pick_section(),
                consumer_surface_section(),
                benchmark_coverage_section(),
                benchmark_progress_section(),
                stability_section(),
                atlas_family_section(),
                atlas_scenario_section()?,
            ],
        })
    }

    /// Returns grouped sections in deterministic render order.
    #[must_use]
    pub fn sections(&self) -> &[CondorLabSection] {
        &self.sections
    }

    /// Returns true when the model contains no sections with rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sections
            .iter()
            .all(|section| section.rows().is_empty())
    }
}

/// A grouped section in the Condor lab model (sidebar entry + row table).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CondorLabSection {
    id: &'static str,
    title: &'static str,
    rows: Vec<CondorLabRow>,
}

impl CondorLabSection {
    fn new(id: &'static str, title: &'static str, rows: Vec<CondorLabRow>) -> Self {
        Self { id, title, rows }
    }

    /// Returns the stable section identifier.
    #[must_use]
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Returns the human-readable section title.
    #[must_use]
    pub const fn title(&self) -> &'static str {
        self.title
    }

    /// Returns the rows in this section.
    #[must_use]
    pub fn rows(&self) -> &[CondorLabRow] {
        &self.rows
    }
}

/// One selectable catalog row: title, summary, metadata, and detail pane text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CondorLabRow {
    title: String,
    summary: String,
    metadata: Vec<(&'static str, String)>,
    detail: CondorLabDetail,
}

impl CondorLabRow {
    fn new(
        title: impl Into<String>,
        summary: impl Into<String>,
        metadata: Vec<(&'static str, String)>,
        detail: CondorLabDetail,
    ) -> Self {
        Self {
            title: title.into(),
            summary: summary.into(),
            metadata,
            detail,
        }
    }

    /// Returns the concise row title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the short row summary.
    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }

    /// Returns row metadata as stable label/value pairs.
    #[must_use]
    pub fn metadata(&self) -> &[(&'static str, String)] {
        &self.metadata
    }

    /// Returns detail text synchronized with this row.
    #[must_use]
    pub const fn detail(&self) -> &CondorLabDetail {
        &self.detail
    }
}

/// Multi-line detail text shown when a row is selected in the TUI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CondorLabDetail {
    text: String,
}

impl CondorLabDetail {
    fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    /// Returns the owned detail text as a string slice.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

fn solver_pick_section() -> CondorLabSection {
    let rows = SolverPortfolioCatalog::rows()
        .iter()
        .copied()
        .map(|recommendation| {
            let metadata = vec![
                ("use_case", recommendation.use_case().to_owned()),
                ("status", recommendation.status().to_owned()),
                ("entrypoint", recommendation.solver().to_owned()),
                (
                    "integration",
                    recommendation.integration_surface().to_owned(),
                ),
                ("next_step", recommendation.next_step().to_owned()),
            ];
            CondorLabRow::new(
                recommendation.use_case(),
                format!(
                    "{} via {} ({})",
                    recommendation.solver(),
                    recommendation.integration_surface(),
                    recommendation.status()
                ),
                metadata,
                CondorLabDetail::new(format!(
                    "Solver pick\nUse case: {}\nRecommended entrypoint: {}\nStatus: {}\nIntegration surface: {}\nRationale: {}\nNext step: {}",
                    recommendation.use_case(),
                    recommendation.solver(),
                    recommendation.status(),
                    recommendation.integration_surface(),
                    recommendation.rationale(),
                    recommendation.next_step()
                )),
            )
        })
        .collect();

    CondorLabSection::new("solver-picks", "Solver Picks", rows)
}

fn consumer_surface_section() -> CondorLabSection {
    let rows = ConsumerSurfaceIndex::catalog()
        .iter()
        .copied()
        .map(|entry| {
            let mut metadata = Vec::new();
            push_optional(&mut metadata, "command", entry.example_command());
            push_optional(&mut metadata, "entrypoint", entry.rust_entrypoint());
            metadata.extend([
                ("domain", entry.domain().slug().to_owned()),
                ("kind", entry.kind().slug().to_owned()),
                ("doc", entry.doc_path().to_owned()),
            ]);
            push_optional(&mut metadata, "evidence", entry.evidence_id());

            if entry.kind() == ConsumerSurfaceKind::Specialist {
                let name = entry.rust_entrypoint().expect("specialist entrypoint");
                let command = entry.example_command().expect("checkout example");
                let scope = match name {
                    "YenKShortest" => "Checkout only. Shared budget; no partial ranks.",
                    "TurnBudget" => "Checkout only. Label cap includes seed and goals.",
                    "BackupRoutes" => "Checkout only. Each fare ≤ cap. Retry NodeLimit with more nodes. Only Ok(None) rules out a pair.",
                    "DoorVisits" => "Checkout only. Small caps may favor fresh A*.",
                    "ShortestPathCount" => "Checkout only. Dijkstra gives one walk instead.",
                    "FareMenu" => "Checkout only. Free start. Byte/work limit ≠ no route. AboveCap means > cap. Only Exact(0) rules a fare out.",
                    "AllOptimalPaths" => "Checkout only. Default cap 64. Zero gives NoPath.",
                    "RouteClasses" => "Checkout only. (x,y) ranks from 0. Rebuild on edits.",
                    "TwoStepDetours" => "Checkout only. LRUD ranks from 0. Rebuild on edits.",
                    "MapfTargetAssignment" => "Checkout only. Cells and start-goal pairs ≤ 2^24.",
                    "BayDelays" => "Checkout only. ≤256 couriers, cells × (H+1) ≤ 131072.",
                    "DepartureWindows" => "Checkout only. H ≤ 2^20. Budget is not a miss.",
                    "shortcut_waypoints" => "Checkout only. ≤4096 stops, side ≤262143, cells <2³¹. Close calls may return Indeterminate.",
                    "reroute_after_closure" => "Checkout only. ≤64 couriers, H ≤256, cells×(H+1) ≤2²⁰. Search can grow exponentially. Refusal ≠ impossible.",
                    "RouteEdit" => "Checkout only. Limit ranks, edits and raw bookings. Only DifferentClass rules out an equal-toll edit.",
                    "TerrainSkeleton" => "Checkout only. Prefer A* for short gate trips, fragmented maps, visit counts or budgets. Path Lab: grid-terrain-skeleton.",
                    _ => "Checkout only. No budgets or visit counts.",
                };
                metadata.push(("packet", entry.packet_id().to_owned()));
                metadata.push(("scope", scope.to_owned()));
                metadata.push(("use", entry.rationale().to_owned()));
                // Long descriptions and commands need all nine lines at 80×24.
                let gap = match name {
                    "BackupRoutes" | "FareMenu" | "shortcut_waypoints" | "reroute_after_closure" | "RouteEdit" | "TerrainSkeleton" => "",
                    _ => "\n",
                };
                return CondorLabRow::new(
                    name,
                    "grid specialist",
                    metadata,
                    CondorLabDetail::new(format!(
                        "condor::{name}\n{scope}\n{gap}{}\n{gap}{command}",
                        entry.rationale()
                    )),
                );
            }

            let mut detail = String::from("Consumer surface");
            for (label, value) in &metadata {
                detail.push_str(&format!("\n{label}: {value}"));
            }
            detail.push_str(&format!("\n\n{}", entry.rationale()));
            CondorLabRow::new(
                entry.packet_id(),
                format!("{} {}", entry.domain().slug(), entry.kind().slug()),
                metadata,
                CondorLabDetail::new(detail),
            )
        })
        .collect();

    CondorLabSection::new("consumer-surfaces", "Consumer Surfaces", rows)
}

fn benchmark_coverage_section() -> CondorLabSection {
    let rows = BenchmarkScorecard::rows()
        .iter()
        .copied()
        .map(|row| {
            let mut metadata = vec![("status", row.coverage_status.label().to_owned())];
            push_optional(&mut metadata, "evidence", row.evidence_id);
            push_optional(&mut metadata, "capture_target", row.capture_target);
            push_optional(&mut metadata, "gap_note", row.gap_note);

            CondorLabRow::new(
                row.surface,
                row.coverage_status.label(),
                metadata,
                CondorLabDetail::new(benchmark_detail(row)),
            )
        })
        .collect();

    CondorLabSection::new("benchmark-coverage", "Benchmark Coverage", rows)
}

fn benchmark_progress_section() -> CondorLabSection {
    let rows = BenchmarkProgressTracker::rows()
        .iter()
        .map(|row| {
            let mut metadata = vec![
                ("status", row.status.label().to_owned()),
                ("domain", row.domain.to_owned()),
                ("evidence_kind", row.evidence_kind.label().to_owned()),
            ];
            push_optional(&mut metadata, "family", row.family);
            push_optional(&mut metadata, "evidence", row.evidence_id);
            push_optional(&mut metadata, "doc", row.doc_path);
            push_optional(&mut metadata, "capture_target", row.capture_target);
            push_optional(&mut metadata, "gap_note", row.gap_note);
            push_optional(&mut metadata, "provenance", row.atlas_provenance);

            CondorLabRow::new(
                row.row_id,
                format!("{} {}", row.domain, row.status.label()),
                metadata,
                CondorLabDetail::new(format!(
                    "Benchmark progress\nSurface: {}\nStatus: {}\nEvidence kind: {}\nEvidence ID: {}\nDocumentation: {}\nCapture target: {}\nStanding: {}\nGap note: {}\nRationale: {}",
                    row.tracked_surface,
                    row.status.label(),
                    row.evidence_kind.label(),
                    row.evidence_id.unwrap_or("No generated evidence"),
                    row.doc_path.unwrap_or("No documentation path"),
                    row.capture_target.unwrap_or("No capture target"),
                    row.standing_summary.unwrap_or("No standing summary"),
                    row.gap_note.unwrap_or("No gap note"),
                    row.rationale
                )),
            )
        })
        .collect();

    CondorLabSection::new("benchmark-progress", "Benchmark Progress", rows)
}

fn stability_section() -> CondorLabSection {
    let rows = StabilityMatrix::rows()
        .iter()
        .map(|row| {
            let mut metadata = vec![
                ("class", row.stability_class.label().to_owned()),
                ("entrypoint", row.entrypoint.to_owned()),
                ("evidence", row.evidence.join("; ")),
            ];
            push_optional(&mut metadata, "note", row.note);

            CondorLabRow::new(
                row.surface,
                row.stability_class.label(),
                metadata,
                CondorLabDetail::new(format!(
                    "Stability row\nClass: {}\nEntrypoint: {}\nEvidence: {}\nNote: {}",
                    row.stability_class.label(),
                    row.entrypoint,
                    row.evidence.join("; "),
                    row.note.unwrap_or("No additional note")
                )),
            )
        })
        .collect();

    CondorLabSection::new("stability", "Stability", rows)
}

fn atlas_family_section() -> CondorLabSection {
    let rows = CommunityBenchmarkAtlas::families()
        .iter()
        .copied()
        .map(|family| {
            let metadata = vec![
                ("family_id", family.family_id().to_owned()),
                ("source", family.source_name().to_owned()),
                ("source_url", family.source_url().to_owned()),
                ("citation", family.citation().to_owned()),
                ("mode", family.derivation_mode().slug().to_owned()),
                (
                    "problem_models",
                    family.supported_problem_models().join(", "),
                ),
                ("manifest", family.manifest_path().to_owned()),
                ("fixture_status", family.local_fixture_status().to_owned()),
                ("provenance", family.inspiration_note().to_owned()),
            ];

            CondorLabRow::new(
                family.display_name(),
                format!(
                    "{} from {}",
                    family.derivation_mode().slug(),
                    family.source_name()
                ),
                metadata,
                CondorLabDetail::new(format!(
                    "Atlas family\nFamily id: {}\nSource: {}\nMode: {}\nProvenance: {}\nFixture status: {}\nProblem models: {}\nManifest: {}\nRationale: {}",
                    family.family_id(),
                    family.source_name(),
                    family.derivation_mode().slug(),
                    family.inspiration_note(),
                    family.local_fixture_status(),
                    family.supported_problem_models().join(", "),
                    family.manifest_path(),
                    family.rationale()
                )),
            )
        })
        .collect();

    CondorLabSection::new("atlas-families", "Atlas Families", rows)
}

fn atlas_scenario_section() -> Result<CondorLabSection, Box<dyn Error>> {
    let rows = CommunityBenchmarkAtlas::scenario_index()?
        .into_iter()
        .map(|row| {
            let start = row.start();
            let goal = row.goal();
            let metadata = vec![
                ("family_id", row.family_id().to_owned()),
                ("benchmark_path", row.benchmark_path().to_owned()),
                ("manifest", row.manifest_path().to_owned()),
                ("local", row.local_availability().to_string()),
                ("grid", format!("{}x{}", row.width(), row.height())),
                ("movement", row.movement_model().to_owned()),
                ("cost", row.cost_model().to_owned()),
                ("start", format!("{},{}", start[0], start[1])),
                ("goal", format!("{},{}", goal[0], goal[1])),
                ("source", row.source_name().to_owned()),
                ("source_url", row.source_url().to_owned()),
                ("citation", row.citation().to_owned()),
                ("mode", row.derivation_mode().slug().to_owned()),
                ("provenance", row.inspiration_note().to_owned()),
            ];

            CondorLabRow::new(
                row.scenario_id().to_owned(),
                format!(
                    "{} {}x{} {}",
                    row.family_id(),
                    row.width(),
                    row.height(),
                    row.derivation_mode().slug()
                ),
                metadata,
                CondorLabDetail::new(format!(
                    "Atlas scenario\nFamily id: {}\nScenario: {}\nProvenance: {}\nBenchmark path: {}\nGrid: {}x{}\nMovement: {}\nCost: {}\nStart: {},{}\nGoal: {},{}\nLocal fixture: {}\nSource: {}\nMode: {}\nReason: {}",
                    row.family_id(),
                    row.scenario_id(),
                    row.inspiration_note(),
                    row.benchmark_path(),
                    row.width(),
                    row.height(),
                    row.movement_model(),
                    row.cost_model(),
                    start[0],
                    start[1],
                    goal[0],
                    goal[1],
                    row.local_availability(),
                    row.source_name(),
                    row.derivation_mode().slug(),
                    row.benchmark_reason()
                )),
            )
        })
        .collect();

    Ok(CondorLabSection::new(
        "atlas-scenarios",
        "Atlas Scenarios",
        rows,
    ))
}

fn benchmark_detail(row: BenchmarkScorecardRow) -> String {
    let evidence_id = row.evidence_id.unwrap_or("No generated evidence");
    let capture_target = row.capture_target.unwrap_or("No capture-only target");
    let gap_note = row.gap_note.unwrap_or("No coverage gap note");

    format!(
        "Benchmark coverage\nStatus: {}\nEvidence ID: {}\nCapture target: {}\nGap note: {}\nRationale: {}",
        row.coverage_status.label(),
        evidence_id,
        capture_target,
        gap_note,
        row.rationale
    )
}

fn push_optional(
    metadata: &mut Vec<(&'static str, String)>,
    label: &'static str,
    value: Option<&'static str>,
) {
    if let Some(value) = value {
        metadata.push((label, value.to_owned()));
    }
}
