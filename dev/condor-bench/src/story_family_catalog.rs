//! Export-first catalog of pathfinding **story families** (corpus wave S0).
//!
//! Each row is a contract: candid thesis, primary/counter algorithms, size
//! class, query policy, CI placement, and fail-if gate. The catalog does **not**
//! run benchmarks; packs under `fixtures/` and capture/CI tooling own execution.
//! See `docs/story-family-contract.md`.
//!
//! Related: scenario materialization in [`condor_harness::benchmark_scenario_pack`],
//! coverage in [`crate::benchmark_scorecard`].

use serde::Serialize;

/// Size class for a story family (toy through scale).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StorySizeClass {
    /// Small smoke / legacy seed sizes.
    Toy,
    /// Default CI lab multi-query sizes.
    Lab,
    /// Opt-in stress sizes (`CONDOR_STORY_STRESS`).
    Stress,
    /// Larger scale probes (often capture-only).
    Scale,
}

impl StorySizeClass {
    /// Returns the stable export label for this size class.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Toy => "toy",
            Self::Lab => "lab",
            Self::Stress => "stress",
            Self::Scale => "scale",
        }
    }
}

/// How scenarios are sampled for the family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StoryQueryPolicy {
    /// One start/goal pair per scenario.
    Single,
    /// Multiple queries bucketed by difficulty on a shared map.
    MultiBucket,
    /// One fixed source with many goals (preprocess amortization).
    FixedSourceMultiGoal,
}

impl StoryQueryPolicy {
    /// Returns the stable export label for this query policy.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::MultiBucket => "multi-bucket",
            Self::FixedSourceMultiGoal => "fixed-source-multi-goal",
        }
    }
}

/// Provenance class for how the family entered the corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StoryProvenance {
    /// Authored entirely by Condor.
    CondorAuthored,
    /// Inspired by Moving AI Benchmarks properties.
    CondorInspiredMai,
    /// Inspired by Iron Harvest benchmark properties.
    CondorInspiredIh,
    /// Legacy single-query seed retained for continuity.
    LegacySeed,
}

impl StoryProvenance {
    /// Returns the stable export label for this provenance class.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CondorAuthored => "condor-authored",
            Self::CondorInspiredMai => "condor-inspired-mai",
            Self::CondorInspiredIh => "condor-inspired-ih",
            Self::LegacySeed => "legacy-seed",
        }
    }
}

/// CI placement for the family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StoryCiPolicy {
    /// Included in default `cargo test` / CI.
    Lab,
    /// Tests ignored unless `CONDOR_STORY_STRESS=1`.
    StressNightly,
}

impl StoryCiPolicy {
    /// Returns the stable export label for this CI policy.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Lab => "lab",
            Self::StressNightly => "stress-nightly",
        }
    }
}

/// Lifecycle of a story row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum StoryFamilyStatus {
    /// Existing pack referenced until multi-query upgrade.
    Seed,
    /// Active multi-query story family.
    Active,
    /// Gate failed or blocked.
    Blocked,
    /// Retired from active corpus claims.
    Retired,
}

impl StoryFamilyStatus {
    /// Returns the stable export label for this status.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Seed => "seed",
            Self::Active => "active",
            Self::Blocked => "blocked",
            Self::Retired => "retired",
        }
    }
}

/// One story family contract row.
///
/// Fields are public for serde export and docs generation; treat them as
/// immutable catalog data rather than a mutable API.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct StoryFamilyRow {
    /// Stable story identifier.
    pub story_id: &'static str,
    /// Candid success thesis for the family.
    pub thesis: &'static str,
    /// Algorithms expected to demonstrate the thesis.
    pub primary_algos: &'static str,
    /// Algorithms or baselines used as counter-evidence.
    pub counter_algos: &'static str,
    /// Gate condition that falsifies the thesis.
    pub fail_if: &'static str,
    /// Size class for CI and capture expectations.
    pub size_class: StorySizeClass,
    /// How start/goal samples are drawn.
    pub query_policy: StoryQueryPolicy,
    /// Authorship / inspiration class.
    pub provenance: StoryProvenance,
    /// Metric(s) used for success (e.g. `visited_nodes`, `path_cost`).
    pub success_metric: &'static str,
    /// Fixture pack path that stages scenarios for this family.
    pub pack_path: &'static str,
    /// Default vs stress-nightly CI placement.
    pub ci_policy: StoryCiPolicy,
    /// Lifecycle status of the row.
    pub status: StoryFamilyStatus,
    /// Optional deep-dive doc path.
    pub doc_path: Option<&'static str>,
}

const STORY_FAMILY_ROWS: [StoryFamilyRow; 26] = [
    StoryFamilyRow {
        story_id: "grid-story-open-field-stress",
        thesis: "On open 128x128 fields (32 multi-query samples), A* expands less than BFS (stress-nightly opt-in).",
        primary_algos: "AStar",
        counter_algos: "Bfs",
        fail_if: "A* fails ≥50%/≥15% expansion reduction vs BFS on stress multi-query samples.",
        size_class: StorySizeClass::Stress,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "visited_nodes",
        pack_path: "fixtures/story_grid_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::StressNightly,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-grid-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-weighted-bands-lab",
        thesis: "Weighted vertical bands: Dijkstra/A* agree; cost exceeds hop-distance by ≥15% on ≥50% of multi-query samples.",
        primary_algos: "Dijkstra,AStar",
        counter_algos: "Bfs",
        fail_if: "Weighted cost fails ≥50%/≥15% relative excess vs manhattan hops, or Dijkstra/A* costs disagree.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost",
        pack_path: "fixtures/story_weighted_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-weighted-any-angle-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-weighted-traps-lab",
        thesis: "Expensive short corridors vs cheap detours: majority of multi-query samples have weighted cost > hop-distance.",
        primary_algos: "Dijkstra,AStar",
        counter_algos: "Bfs",
        fail_if: "Fewer than half of trap queries have weighted cost greater than manhattan hop-distance.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost",
        pack_path: "fixtures/story_weighted_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-weighted-any-angle-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-any-angle-open-lab",
        thesis: "Any-angle open 64x64 paths are ≥15% shorter than 4-way hop-count on ≥50% of multi-query samples; Anya and Theta* agree.",
        primary_algos: "Anya,ThetaStar",
        counter_algos: "AStar",
        fail_if: "Fails ≥50%/≥15% relative shortening vs hop-count, or Anya/Theta* costs disagree.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost",
        pack_path: "fixtures/any_angle_benchmark_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-weighted-any-angle-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-any-angle-walls-lab",
        thesis: "Wall multi-query lab: Anya/Theta* found with blocked structure; paths ≥15% shorter than hop-count on ≥50% of samples.",
        primary_algos: "Anya,ThetaStar",
        counter_algos: "AStar",
        fail_if: "Walls open/missing, solvers not found, or fails ≥50%/≥15% relative shortening vs hop-count.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost",
        pack_path: "fixtures/any_angle_benchmark_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-weighted-any-angle-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-comb-traps-lab",
        thesis: "Comb teeth raise A* expansion vs open field; A* still expands less than BFS on multi-query samples.",
        primary_algos: "AStar",
        counter_algos: "Bfs,open-field families",
        fail_if: "Median A* visits not ≥15% above open-field or A* fails ≥50%/≥15% vs BFS.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "visited_nodes",
        pack_path: "fixtures/story_grid_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-when-which-grid-algo-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-choke-lab",
        thesis: "Majority of choke queries cross the gap wall; A* expands less than BFS on the multi-query set.",
        primary_algos: "AStar",
        counter_algos: "Bfs",
        fail_if: "Fewer than half of queries cross the gap, or A* fails ≥50%/≥15% expansion reduction vs BFS.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost,visited_nodes",
        pack_path: "fixtures/story_grid_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-when-which-grid-algo-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-maze-lab",
        thesis: "Tight-door maze paths are longer than open-field median and often exceed manhattan×1.15.",
        primary_algos: "AStar,Bfs",
        counter_algos: "open-field optimizers",
        fail_if: "Median path cost not ≥15% above open-field or fewer than half of queries exceed manhattan×1.15.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost,visited_nodes",
        pack_path: "fixtures/story_grid_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-when-which-grid-algo-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-open-field-lab",
        thesis: "On open 4-way lab fields, A* expands less than BFS; JPS 4-way is not assumed to dominate A*.",
        primary_algos: "AStar",
        counter_algos: "Bfs,JumpPointSearch",
        fail_if: "A* fails to reduce expansions vs BFS on ≥50% of multi-query scenarios by ≥15%.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "visited_nodes",
        pack_path: "fixtures/story_grid_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-grid-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-rooms-doors-lab",
        thesis: "RSR is cost-correct vs A* on rooms and expands less than A* on ≥50% of multi-query samples (≥15% nodes).",
        primary_algos: "RectangularSymmetryReduction",
        counter_algos: "AStar,Bfs",
        fail_if: "RSR path costs disagree with A*, layout is open, or RSR fails expansion gate vs A*.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost,visited_nodes",
        pack_path: "fixtures/story_grid_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-grid-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-story-warehouse-lab",
        thesis: "Warehouse aisles are structured (not open); A* expands less than BFS on multi-query samples.",
        primary_algos: "AStar",
        counter_algos: "Bfs",
        fail_if: "Layout is open or A* fails ≥50%/≥15% expansion reduction vs BFS.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "visited_nodes",
        pack_path: "fixtures/story_grid_lab_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-grid-lab-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-synthetic-density-legacy",
        thesis: "Density-driven uniform grid baseline for A*/BFS portfolio ranking.",
        primary_algos: "AStar,Bfs,JumpPointSearch",
        counter_algos: "RectangularSymmetryReduction",
        fail_if: "All solvers visit nearly identical node counts on this single query.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "visited_nodes",
        pack_path: "fixtures/benchmark_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/map-corpus-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-synthetic-rooms-legacy",
        thesis: "Rooms-and-corridors structure for local-minima / door pressure.",
        primary_algos: "AStar,RectangularSymmetryReduction",
        counter_algos: "JumpPointSearch",
        fail_if: "Structure does not change expansion ranking vs open field.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "visited_nodes",
        pack_path: "fixtures/benchmark_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/map-corpus-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-structured-warehouse-legacy",
        thesis: "Warehouse aisles as long corridor pressure.",
        primary_algos: "AStar,Bfs",
        counter_algos: "open-field optimizers without structure",
        fail_if: "Indistinguishable from density-scatter ranking.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "visited_nodes",
        pack_path: "fixtures/benchmark_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/map-corpus-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-adversarial-comb-legacy",
        thesis: "Comb teeth stress heuristic expansion / dead ends.",
        primary_algos: "AStar",
        counter_algos: "Bfs",
        fail_if: "No expansion gap vs open field on the single query.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "visited_nodes",
        pack_path: "fixtures/benchmark_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/map-corpus-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-synthetic-choke-legacy",
        thesis: "Single gap wall bottleneck forces corridor commitment.",
        primary_algos: "AStar,Bfs,JumpPointSearch",
        counter_algos: "open-field optimizers without choke",
        fail_if: "Gap is not binding or all solvers expand identically.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "visited_nodes",
        pack_path: "fixtures/benchmark_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/map-corpus-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-community-mai-rts-legacy",
        thesis: "Condor-owned RTS-style low-linearity fronts inspired by Moving AI.",
        primary_algos: "AStar,JumpPointSearch",
        counter_algos: "Bfs",
        fail_if: "Claims official Moving AI parity (must not).",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::CondorInspiredMai,
        success_metric: "visited_nodes",
        pack_path: "fixtures/community_benchmark_derived_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/community-benchmark-atlas-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-community-ih-choke-legacy",
        thesis: "Choke/detour pressure inspired by Iron Harvest raster ideas.",
        primary_algos: "AStar",
        counter_algos: "Bfs",
        fail_if: "Claims official Iron Harvest asset parity (must not).",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::CondorInspiredIh,
        success_metric: "visited_nodes",
        pack_path: "fixtures/community_benchmark_derived_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/community-benchmark-atlas-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-weighted-legacy",
        thesis: "Weighted terrain requires cost-aware search (not hop-count BFS).",
        primary_algos: "Dijkstra,AStar",
        counter_algos: "Bfs",
        fail_if: "Only toy sizes forever without multi-query upgrade (S2).",
        size_class: StorySizeClass::Toy,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "path_cost",
        pack_path: "fixtures/weighted_benchmark_scenario_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/weighted-corpus-v0.md"),
    },
    StoryFamilyRow {
        story_id: "grid-any-angle-legacy",
        thesis: "Any-angle paths shorter than 4-way grid on open LOS.",
        primary_algos: "Anya,ThetaStar,LazyThetaStar",
        counter_algos: "AStar",
        fail_if: "Remains 10x10 only while claiming literature-scale gains.",
        size_class: StorySizeClass::Toy,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "path_cost",
        pack_path: "fixtures/any_angle_benchmark_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: None,
    },
    StoryFamilyRow {
        story_id: "poly-starter-legacy",
        thesis: "Exact continuous smoke for VisibilityGraph / TFS cost identity.",
        primary_algos: "VisibilityGraph,TopologicalFractureSearch",
        counter_algos: "grid raster AStar",
        fail_if: "Used as sole evidence for TFS performance claims.",
        size_class: StorySizeClass::Toy,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::LegacySeed,
        success_metric: "path_cost",
        pack_path: "fixtures/polygon_scene_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Seed,
        doc_path: Some("docs/continuous-competitor-portfolio-v0.md"),
    },
    StoryFamilyRow {
        story_id: "poly-macro-boulder-lab",
        thesis: "Few large obstacles and free space (TFS thesis sketch).",
        primary_algos: "TopologicalFractureSearch",
        counter_algos: "VisibilityGraph",
        fail_if: "No multi-query / larger scenes and still claims TFS win.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "visited_nodes,path_cost",
        pack_path: "fixtures/polygon_scene_stress_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-continuous-tfs-v0.md"),
    },
    StoryFamilyRow {
        story_id: "poly-pillar-forest-lab",
        thesis: "Dense small obstacles as anti-TFS honesty family.",
        primary_algos: "VisibilityGraph",
        counter_algos: "TopologicalFractureSearch",
        fail_if: "Omitted while claiming TFS always better.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "visited_nodes,path_cost",
        pack_path: "fixtures/polygon_scene_stress_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-continuous-tfs-v0.md"),
    },
    StoryFamilyRow {
        story_id: "poly-u-trap-lab",
        thesis: "Concave U local-minimum pressure for continuous search.",
        primary_algos: "TopologicalFractureSearch,VisibilityGraph",
        counter_algos: "naive rubber-band without fracture",
        fail_if: "Path costs disagree between exact solvers.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::MultiBucket,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost",
        pack_path: "fixtures/polygon_scene_stress_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-continuous-tfs-v0.md"),
    },
    StoryFamilyRow {
        story_id: "poly-slalom-lab",
        thesis: "Ordered multi-obstacle detours with exact VG/TFS cost identity.",
        primary_algos: "VisibilityGraph,TopologicalFractureSearch",
        counter_algos: "grid raster AStar",
        fail_if: "Exact solvers disagree on path cost.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::Single,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost",
        pack_path: "fixtures/polygon_scene_stress_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-continuous-tfs-v0.md"),
    },
    StoryFamilyRow {
        story_id: "poly-repeated-query-lab",
        thesis: "Shared geometry multi-goal continuous scenes for SPM storytelling.",
        primary_algos: "ContinuousShortestPathMap,VisibilityGraph",
        counter_algos: "one-shot only workflows",
        fail_if: "Only a single goal remains on the shared map.",
        size_class: StorySizeClass::Lab,
        query_policy: StoryQueryPolicy::FixedSourceMultiGoal,
        provenance: StoryProvenance::CondorAuthored,
        success_metric: "path_cost",
        pack_path: "fixtures/polygon_scene_stress_pack_v0.toml",
        ci_policy: StoryCiPolicy::Lab,
        status: StoryFamilyStatus::Active,
        doc_path: Some("docs/story-continuous-tfs-v0.md"),
    },
];

/// Static story family catalog facade.
///
/// Rows are compile-time constants. [`Self::export`] flattens enum fields to
/// string labels for JSON capture without reading the filesystem.
///
/// # Examples
///
/// ```
/// use condor_bench::story_family_catalog::StoryFamilyCatalog;
///
/// assert!(!StoryFamilyCatalog::rows().is_empty());
/// ```
pub struct StoryFamilyCatalog;

impl StoryFamilyCatalog {
    /// Returns static story family rows in declaration order.
    #[must_use]
    pub const fn rows() -> &'static [StoryFamilyRow] {
        &STORY_FAMILY_ROWS
    }

    /// Returns a JSON-friendly export envelope with string labels for enums.
    #[must_use]
    pub fn export() -> StoryFamilyExport {
        StoryFamilyExport {
            schema_version: "story-family-catalog-v0",
            generated_by: "condor_bench::story_family_catalog::StoryFamilyCatalog::export",
            rows: Self::rows()
                .iter()
                .map(StoryFamilyExportRow::from)
                .collect(),
        }
    }
}

/// Versioned machine-readable catalog export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoryFamilyExport {
    /// Stable schema version for the export envelope.
    pub schema_version: &'static str,
    /// Producer string for audit trails.
    pub generated_by: &'static str,
    /// Flattened rows in declaration order.
    pub rows: Vec<StoryFamilyExportRow>,
}

/// One export row with stable string labels (enums already labeled).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoryFamilyExportRow {
    /// Stable story identifier.
    pub story_id: &'static str,
    /// Candid success thesis.
    pub thesis: &'static str,
    /// Primary algorithm focus.
    pub primary_algos: &'static str,
    /// Counter / baseline algorithms.
    pub counter_algos: &'static str,
    /// Falsification gate.
    pub fail_if: &'static str,
    /// Labeled size class.
    pub size_class: &'static str,
    /// Labeled query policy.
    pub query_policy: &'static str,
    /// Labeled provenance.
    pub provenance: &'static str,
    /// Success metric label(s).
    pub success_metric: &'static str,
    /// Fixture pack path.
    pub pack_path: &'static str,
    /// Labeled CI policy.
    pub ci_policy: &'static str,
    /// Labeled lifecycle status.
    pub status: &'static str,
    /// Optional deep-dive doc path.
    pub doc_path: Option<&'static str>,
}

impl From<&StoryFamilyRow> for StoryFamilyExportRow {
    fn from(row: &StoryFamilyRow) -> Self {
        Self {
            story_id: row.story_id,
            thesis: row.thesis,
            primary_algos: row.primary_algos,
            counter_algos: row.counter_algos,
            fail_if: row.fail_if,
            size_class: row.size_class.label(),
            query_policy: row.query_policy.label(),
            provenance: row.provenance.label(),
            success_metric: row.success_metric,
            pack_path: row.pack_path,
            ci_policy: row.ci_policy.label(),
            status: row.status.label(),
            doc_path: row.doc_path,
        }
    }
}
