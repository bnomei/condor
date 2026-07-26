//! Path Lab conversion registry — single policy owner for corpus export.
//!
//! Matches neutral IR source items by pack identity and factual geometry kind,
//! then returns primary family, optional recommended solver, projection,
//! execution/endpoints, packing, and consumer disposition.
//!
//! Does **not** change fixture geometry, source IDs, agents, or goals.
//! RecommendedSolver is stamped only here; unknown values fail export (G5),
//! while runtime Auto soft-warns (G4).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::contract::{
    CORPUS_SCHEMA_VERSION, EndpointSpace, ExecutionMode, HarnessKind, LevelContract, LevelMeta,
    PrimaryFamily, ProjectedGeometryKind,
};
use super::ir::{Geometry, ProducerCoverage, SourceIdentity, SourceItemRecord, SourceKind};

/// Bumped when conversion policy rows change in a breaking way.
pub const CONVERSION_REGISTRY_VERSION: u32 = 1;

/// Wave 1 frozen level total from public harness manifests (measured 2026-07-26).
///
/// Levels after packing: baseline 5 + community 4 + atlas 3 + weighted 6 +
/// story-grid 7 maps + story-weighted 2 maps + flow 4 maps = 31.
pub const WAVE1_EXPECTED_LEVELS: u32 = 31;

/// Wave 1 frozen case total: 5+4+3+6+152+32+12 = 214.
pub const WAVE1_EXPECTED_CASES: u32 = 214;

/// Closed set of stable disposition reason codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DispositionReasonCode {
    /// Coordinate cannot be represented in legal LDtk integer pixels under frozen precision.
    UnrepresentableCoordinates,
    /// Geometry or projection not representable in IR/contract v1.
    UnsupportedV1Projection,
    /// Source initial state is invalid for LDtk export (e.g. invalid MAPF starters).
    InvalidSourceInitialState,
    /// Oracle / expected plan / witness remains harness-only.
    HarnessOnlyOracle,
    /// Benchmark-only pack deliberately out of Path Lab product corpus.
    BenchmarkOnly,
    /// Explicit policy exclusion.
    OutOfScopePolicy,
    /// Producer marked harness-only without a more specific code.
    ProducerHarnessOnly,
}

impl DispositionReasonCode {
    /// SCREAMING_SNAKE_CASE wire / inventory label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnrepresentableCoordinates => "UNREPRESENTABLE_COORDINATES",
            Self::UnsupportedV1Projection => "UNSUPPORTED_V1_PROJECTION",
            Self::InvalidSourceInitialState => "INVALID_SOURCE_INITIAL_STATE",
            Self::HarnessOnlyOracle => "HARNESS_ONLY_ORACLE",
            Self::BenchmarkOnly => "BENCHMARK_ONLY",
            Self::OutOfScopePolicy => "OUT_OF_SCOPE_POLICY",
            Self::ProducerHarnessOnly => "PRODUCER_HARNESS_ONLY",
        }
    }

    /// All frozen reason codes (for schema / inventory tests).
    pub const ALL: [DispositionReasonCode; 7] = [
        Self::UnrepresentableCoordinates,
        Self::UnsupportedV1Projection,
        Self::InvalidSourceInitialState,
        Self::HarnessOnlyOracle,
        Self::BenchmarkOnly,
        Self::OutOfScopePolicy,
        Self::ProducerHarnessOnly,
    ];
}

/// Consumer disposition for one producer identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConsumerDisposition {
    Export,
    Deferred { reason_code: DispositionReasonCode },
    HarnessOnly { reason_code: DispositionReasonCode },
    OutOfScope { reason_code: DispositionReasonCode },
}

impl ConsumerDisposition {
    /// Reason code for non-export dispositions; `None` for [`Self::Export`].
    pub fn reason_code(&self) -> Option<DispositionReasonCode> {
        match self {
            Self::Export => None,
            Self::Deferred { reason_code }
            | Self::HarnessOnly { reason_code }
            | Self::OutOfScope { reason_code } => Some(*reason_code),
        }
    }

    /// Snake-case inventory label for this disposition kind.
    pub fn as_label(&self) -> &'static str {
        match self {
            Self::Export => "export",
            Self::Deferred { .. } => "deferred",
            Self::HarnessOnly { .. } => "harness_only",
            Self::OutOfScope { .. } => "out_of_scope",
        }
    }
}

/// How source cases pack into LDtk levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackingRule {
    /// One source scenario/fixture/scene → one level, one case.
    UniqueLayoutOneCase,
    /// Many single-agent queries share a verified map_id → one level, many IndependentQueries cases.
    SharedMapIndependentCases,
    /// Flow-field style: one map level with separate complete SharedGoalBatch cases (n1/n10/n32).
    SharedMapSharedGoalCases,
    /// MAPF: one level, one JointMapf case with all agents.
    JointMapfOneCase,
    /// Trace initial state only: one level, one case; updates stay in harness.
    TraceInitialOnly,
}

/// Target family project folder for an exported level.
pub type TargetFamily = PrimaryFamily;

/// Frozen pack row measured from public harness loaders / embedded manifests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProducerPackSpec {
    /// Harness `pack_id` string.
    pub pack_id: &'static str,
    /// Human wave label.
    pub wave: &'static str,
    /// Default source kind for items in this pack.
    pub source_kind: SourceKind,
    /// Soft harness kind stamped into LevelMeta.
    pub harness_kind: HarnessKind,
    /// Primary Path Lab family for Export disposition.
    pub primary_family: PrimaryFamily,
    /// Optional recommended solver id (must exist in Path Lab registry at export).
    pub recommended_solver: Option<&'static str>,
    /// Projection for exported levels.
    pub projection_kind: ProjectedGeometryKind,
    /// Execution mode for exported levels.
    pub execution_mode: ExecutionMode,
    /// Endpoint space for exported levels.
    pub endpoint_space: EndpointSpace,
    /// Packing rule.
    pub packing: PackingRule,
    /// Number of producer source items (scenarios/fixtures/scenes/traces) in the pack.
    pub producer_item_count: u32,
    /// Expected LDtk levels after packing (Export path).
    pub expected_levels: u32,
    /// Expected execution cases after packing (Export path).
    pub expected_cases: u32,
    /// Producer items expected as HarnessOnly / OutOfScope (still inventoried).
    pub expected_non_export_items: u32,
}

/// Full freeze table for inventory reconciliation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackFreeze {
    /// Pack policy row under freeze.
    pub spec: ProducerPackSpec,
}

/// Conversion decision returned for one source item.
#[derive(Debug, Clone, PartialEq)]
pub struct ConversionDecision {
    /// Target family / corpus folder for Export.
    pub primary_family: PrimaryFamily,
    /// Optional recommended solver id from the pack row.
    pub recommended_solver: Option<&'static str>,
    /// Projection stamped into hard LevelContract.
    pub projection_kind: ProjectedGeometryKind,
    /// Execution mode stamped into hard LevelContract.
    pub execution_mode: ExecutionMode,
    /// Endpoint space stamped into hard LevelContract.
    pub endpoint_space: EndpointSpace,
    /// How cases pack into LDtk levels.
    pub packing: PackingRule,
    /// Consumer disposition for this identity.
    pub disposition: ConsumerDisposition,
    /// Soft harness kind for LevelMeta.
    pub harness_kind: HarnessKind,
    /// Registry version that produced this decision.
    pub registry_version: u32,
}

impl ConversionDecision {
    /// Build hard contract for an Export disposition.
    pub fn level_contract(&self) -> LevelContract {
        LevelContract {
            corpus_schema_version: CORPUS_SCHEMA_VERSION,
            projection_kind: self.projection_kind,
            execution_mode: self.execution_mode,
            endpoint_space: self.endpoint_space,
            source_units_per_pixel: None,
            source_origin_x: None,
            source_origin_y: None,
        }
    }

    /// Build soft LevelMeta for inspectors (never a hard compatibility input).
    pub fn level_meta(&self, pack_id: impl Into<String>, notes: Option<String>) -> LevelMeta {
        LevelMeta {
            pack_id: pack_id.into(),
            harness_kind: self.harness_kind,
            primary_family: self.primary_family,
            recommended_solver: self.recommended_solver.map(str::to_string),
            notes,
        }
    }
}

/// One target-inventory row (staging only; never committed beside family trees).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryRow {
    /// Producer identity for this row.
    pub source_identity: SourceIdentity,
    /// Producer coverage as streamed.
    pub producer_coverage: ProducerCoverage,
    /// Consumer disposition after registry decision.
    pub consumer_disposition: ConsumerDisposition,
    /// Target family when disposition is Export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_family: Option<PrimaryFamily>,
    /// Materialized LDtk level id when Export succeeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level_id: Option<String>,
    /// Materialized case ids when Export succeeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_ids: Option<Vec<String>>,
    /// Non-export reason code when applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<DispositionReasonCode>,
    /// Registry version that produced this row.
    pub registry_version: u32,
}

/// Registry policy errors (typed; not shared with harness errors).
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RegistryError {
    #[error("unknown pack_id `{0}` in conversion registry")]
    UnknownPack(String),
    #[error("unknown recommended solver `{0}` (export invariant)")]
    UnknownRecommendedSolver(String),
    #[error(
        "inventory reconciliation failed: producer coverage and consumer disposition are not 1:1 ({0})"
    )]
    InventoryMismatch(String),
    #[error("duplicate inventory identity: {pack_id}/{kind}/{stable_id}")]
    DuplicateIdentity {
        pack_id: String,
        kind: String,
        stable_id: String,
    },
    #[error(
        "wave 1 frozen totals mismatch: levels {levels} (expected {WAVE1_EXPECTED_LEVELS}), cases {cases} (expected {WAVE1_EXPECTED_CASES})"
    )]
    Wave1TotalsMismatch { levels: u32, cases: u32 },
}

/// Frozen conversion registry.
#[derive(Debug)]
pub struct ConversionRegistry {
    packs: BTreeMap<&'static str, ProducerPackSpec>,
    /// MAPF fixture ids that stay harness-only / out of LDtk export.
    mapf_non_export: BTreeSet<&'static str>,
    /// Known solver ids for recommendation validation (subset of Path Lab registry).
    known_solvers: BTreeSet<&'static str>,
}

impl ConversionRegistry {
    /// Process-wide frozen registry instance.
    pub fn global() -> &'static Self {
        static REG: OnceLock<ConversionRegistry> = OnceLock::new();
        REG.get_or_init(Self::frozen)
    }

    /// Construct the G1-frozen registry (packs, MAPF exclusions, solver allow-list).
    pub fn frozen() -> Self {
        let mut packs = BTreeMap::new();
        for spec in ALL_PACK_SPECS {
            packs.insert(spec.pack_id, *spec);
        }

        let mapf_non_export =
            BTreeSet::from(["starter-invalid-move", "starter-invalid-start-goal"]);

        // Frozen recommendation targets must exist in Path Lab's descriptor registry.
        let known_solvers = BTreeSet::from([
            "grid-astar",
            "grid-dijkstra",
            "grid-bfs",
            "grid-flow-field",
            "any-angle-theta-star",
            "any-angle-anya",
            "grid-mapf-starter",
            "polygon-visibility-graph",
            "navmesh-polyanya",
            "navmesh-tra-star",
            "grid-d-star-lite",
        ]);

        Self {
            packs,
            mapf_non_export,
            known_solvers,
        }
    }

    /// Iterate all frozen pack policy rows.
    pub fn packs(&self) -> impl Iterator<Item = &ProducerPackSpec> {
        self.packs.values()
    }

    /// Lookup a pack row by id without erroring.
    pub fn pack(&self, pack_id: &str) -> Option<&ProducerPackSpec> {
        self.packs.get(pack_id)
    }

    /// Lookup a pack row or [`RegistryError::UnknownPack`].
    pub fn get_pack(&self, pack_id: &str) -> Result<&ProducerPackSpec, RegistryError> {
        self.packs
            .get(pack_id)
            .ok_or_else(|| RegistryError::UnknownPack(pack_id.to_string()))
    }

    /// Wave 1 pack specs only.
    pub fn wave1_packs(&self) -> impl Iterator<Item = &ProducerPackSpec> {
        self.packs.values().filter(|p| p.wave == "wave1")
    }

    /// Validate frozen Wave 1 totals against table rows.
    pub fn assert_wave1_totals(&self) -> Result<(), RegistryError> {
        let (levels, cases) = self.wave1_packs().fold((0u32, 0u32), |(l, c), p| {
            (l + p.expected_levels, c + p.expected_cases)
        });
        if levels != WAVE1_EXPECTED_LEVELS || cases != WAVE1_EXPECTED_CASES {
            return Err(RegistryError::Wave1TotalsMismatch { levels, cases });
        }
        Ok(())
    }

    /// True if a recommended solver id is known to the frozen allow-list.
    pub fn is_known_solver(&self, id: &str) -> bool {
        self.known_solvers.contains(id)
    }

    /// Convert one neutral source item into a consumer decision.
    ///
    /// Does not inspect producer coverage; the pipeline reconciles coverage
    /// with disposition separately.
    pub fn decide(&self, item: &SourceItemRecord) -> Result<ConversionDecision, RegistryError> {
        let pack = self.get_pack(&item.pack_id)?;

        // MAPF invalid starters: harness-only.
        if pack.primary_family == PrimaryFamily::Mapf
            && self.mapf_non_export.contains(item.layout_id.as_str())
        {
            return Ok(ConversionDecision {
                primary_family: pack.primary_family,
                recommended_solver: None,
                projection_kind: pack.projection_kind,
                execution_mode: pack.execution_mode,
                endpoint_space: pack.endpoint_space,
                packing: pack.packing,
                disposition: ConsumerDisposition::HarnessOnly {
                    reason_code: DispositionReasonCode::InvalidSourceInitialState,
                },
                harness_kind: pack.harness_kind,
                registry_version: CONVERSION_REGISTRY_VERSION,
            });
        }

        // Geometry kind must agree with pack projection for Export.
        if let Some(reason) = geometry_projection_mismatch(&item.geometry, pack.projection_kind) {
            return Ok(ConversionDecision {
                primary_family: pack.primary_family,
                recommended_solver: pack.recommended_solver,
                projection_kind: pack.projection_kind,
                execution_mode: pack.execution_mode,
                endpoint_space: pack.endpoint_space,
                packing: pack.packing,
                disposition: ConsumerDisposition::Deferred {
                    reason_code: reason,
                },
                harness_kind: pack.harness_kind,
                registry_version: CONVERSION_REGISTRY_VERSION,
            });
        }

        if let Some(solver) = pack.recommended_solver
            && !self.is_known_solver(solver)
        {
            return Err(RegistryError::UnknownRecommendedSolver(solver.to_string()));
        }

        Ok(ConversionDecision {
            primary_family: pack.primary_family,
            recommended_solver: pack.recommended_solver,
            projection_kind: pack.projection_kind,
            execution_mode: pack.execution_mode,
            endpoint_space: pack.endpoint_space,
            packing: pack.packing,
            disposition: ConsumerDisposition::Export,
            harness_kind: pack.harness_kind,
            registry_version: CONVERSION_REGISTRY_VERSION,
        })
    }

    /// Build an inventory row from producer coverage + conversion decision.
    pub fn inventory_row(
        &self,
        identity: SourceIdentity,
        producer_coverage: ProducerCoverage,
        decision: &ConversionDecision,
        level_id: Option<String>,
        case_ids: Option<Vec<String>>,
    ) -> InventoryRow {
        let (target_family, level_id, case_ids) = match decision.disposition {
            ConsumerDisposition::Export => (Some(decision.primary_family), level_id, case_ids),
            _ => (None, None, None),
        };
        InventoryRow {
            source_identity: identity,
            producer_coverage,
            consumer_disposition: decision.disposition.clone(),
            target_family,
            level_id,
            case_ids,
            reason_code: decision.disposition.reason_code(),
            registry_version: CONVERSION_REGISTRY_VERSION,
        }
    }

    /// Reconcile producer coverage identities with inventory rows (1:1).
    pub fn reconcile_inventory(
        &self,
        producer_identities: &[SourceIdentity],
        inventory: &[InventoryRow],
    ) -> Result<(), RegistryError> {
        let prod: BTreeSet<&SourceIdentity> = producer_identities.iter().collect();
        let mut inv: BTreeSet<&SourceIdentity> = BTreeSet::new();
        for row in inventory {
            if !inv.insert(&row.source_identity) {
                return Err(RegistryError::DuplicateIdentity {
                    pack_id: row.source_identity.pack_id.clone(),
                    kind: row.source_identity.source_kind.as_str().to_string(),
                    stable_id: row.source_identity.stable_id.clone(),
                });
            }
        }
        if prod != inv {
            let missing_in_inv: Vec<_> = prod.difference(&inv).collect();
            let missing_in_prod: Vec<_> = inv.difference(&prod).collect();
            return Err(RegistryError::InventoryMismatch(format!(
                "missing_in_inventory={missing_in_inv:?} missing_in_producer={missing_in_prod:?}"
            )));
        }
        Ok(())
    }
}

fn geometry_projection_mismatch(
    geometry: &Geometry,
    expected: ProjectedGeometryKind,
) -> Option<DispositionReasonCode> {
    let got = match geometry {
        Geometry::Grid { .. } => ProjectedGeometryKind::Grid,
        Geometry::Polygon { .. } => ProjectedGeometryKind::Polygon,
        Geometry::Navmesh { .. } => ProjectedGeometryKind::Navmesh,
    };
    if got != expected {
        Some(DispositionReasonCode::UnsupportedV1Projection)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Frozen pack table (measured from harness fixtures / public loaders 2026-07-26)
// ---------------------------------------------------------------------------

const ALL_PACK_SPECS: &[ProducerPackSpec] = &[
    // Wave 1 — grid / weighted / story / flow
    ProducerPackSpec {
        pack_id: "scenario-pack-v0-alpha",
        wave: "wave1",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::Grid,
        recommended_solver: Some("grid-astar"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 5,
        expected_levels: 5,
        expected_cases: 5,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "community-benchmark-derived-scenario-pack-v0-alpha",
        wave: "wave1",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::Grid,
        recommended_solver: Some("grid-astar"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 4,
        expected_levels: 4,
        expected_cases: 4,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "moving-ai-atlas-v0-alpha",
        wave: "wave1",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::Grid,
        recommended_solver: Some("grid-astar"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 3,
        expected_levels: 3,
        expected_cases: 3,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "weighted-benchmark-pack-v0-alpha",
        wave: "wave1",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::Grid,
        recommended_solver: Some("grid-dijkstra"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 6,
        expected_levels: 6,
        expected_cases: 6,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "story-grid-lab-pack-v0-alpha",
        wave: "wave1",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::Grid,
        recommended_solver: Some("grid-astar"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::SharedMapIndependentCases,
        producer_item_count: 152,
        expected_levels: 7,
        expected_cases: 152,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "story-weighted-lab-pack-v0-alpha",
        wave: "wave1",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::Grid,
        recommended_solver: Some("grid-dijkstra"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::SharedMapIndependentCases,
        producer_item_count: 32,
        expected_levels: 2,
        expected_cases: 32,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "flow-field-story-pack-v0-alpha",
        wave: "wave1",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::Grid,
        recommended_solver: Some("grid-flow-field"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::SharedGoalBatch,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::SharedMapSharedGoalCases,
        producer_item_count: 12,
        expected_levels: 4,
        expected_cases: 12,
        expected_non_export_items: 0,
    },
    // Wave 2 — polygon / navmesh static
    ProducerPackSpec {
        pack_id: "polygon-scene-pack-v0-alpha",
        wave: "wave2",
        source_kind: SourceKind::Scene,
        harness_kind: HarnessKind::Scene,
        primary_family: PrimaryFamily::Polygon,
        recommended_solver: Some("polygon-visibility-graph"),
        projection_kind: ProjectedGeometryKind::Polygon,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::SourceUnits,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 6,
        expected_levels: 6,
        expected_cases: 6,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "polygon-scene-stress-pack-v0-alpha",
        wave: "wave2",
        source_kind: SourceKind::Scene,
        harness_kind: HarnessKind::Scene,
        primary_family: PrimaryFamily::Polygon,
        recommended_solver: Some("polygon-visibility-graph"),
        projection_kind: ProjectedGeometryKind::Polygon,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::SourceUnits,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 17,
        expected_levels: 17,
        expected_cases: 17,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "navmesh-pack-v0-alpha",
        wave: "wave2",
        source_kind: SourceKind::Fixture,
        harness_kind: HarnessKind::Fixture,
        primary_family: PrimaryFamily::Navmesh,
        recommended_solver: Some("navmesh-polyanya"),
        projection_kind: ProjectedGeometryKind::Navmesh,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::SourceUnits,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 3,
        expected_levels: 3,
        expected_cases: 3,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "practical-navmesh-pack-v0-alpha",
        wave: "wave2",
        source_kind: SourceKind::Fixture,
        harness_kind: HarnessKind::Fixture,
        primary_family: PrimaryFamily::Navmesh,
        recommended_solver: Some("navmesh-polyanya"),
        projection_kind: ProjectedGeometryKind::Navmesh,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::SourceUnits,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 2,
        expected_levels: 2,
        expected_cases: 2,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        // Discriminator: every row accounted; export only representable (G7a may defer).
        pack_id: "navmesh-exact-discriminator-pack-v1-alpha",
        wave: "wave2",
        source_kind: SourceKind::Fixture,
        harness_kind: HarnessKind::Fixture,
        primary_family: PrimaryFamily::Navmesh,
        recommended_solver: Some("navmesh-polyanya"),
        projection_kind: ProjectedGeometryKind::Navmesh,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::SourceUnits,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 30,
        // Frozen export level/case floors are not claimed here; G7a measures representable set.
        // All 30 must appear in inventory; expected_levels tracks max Export candidates.
        expected_levels: 30,
        expected_cases: 30,
        expected_non_export_items: 0,
    },
    // Wave 3 — any-angle
    ProducerPackSpec {
        pack_id: "any-angle-correctness-corpus",
        wave: "wave3",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::AnyAngle,
        recommended_solver: Some("any-angle-theta-star"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::GridContinuous,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 10,
        expected_levels: 10,
        expected_cases: 10,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "any-angle-hand-authored-benchmark",
        wave: "wave3",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::AnyAngle,
        recommended_solver: Some("any-angle-anya"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::GridContinuous,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 26,
        expected_levels: 26,
        expected_cases: 26,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "any-angle-promotion-corpus",
        wave: "wave3",
        source_kind: SourceKind::Scenario,
        harness_kind: HarnessKind::Scenario,
        primary_family: PrimaryFamily::AnyAngle,
        recommended_solver: Some("any-angle-theta-star"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::GridContinuous,
        packing: PackingRule::UniqueLayoutOneCase,
        producer_item_count: 20,
        expected_levels: 20,
        expected_cases: 20,
        expected_non_export_items: 0,
    },
    // Wave 4 — MAPF + initial-state traces
    ProducerPackSpec {
        pack_id: "mapf-fixture-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::Fixture,
        harness_kind: HarnessKind::Fixture,
        primary_family: PrimaryFamily::Mapf,
        recommended_solver: Some("grid-mapf-starter"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::JointMapf,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::JointMapfOneCase,
        producer_item_count: 6,
        expected_levels: 4,
        expected_cases: 4,
        expected_non_export_items: 2,
    },
    ProducerPackSpec {
        pack_id: "replan-trace-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::TraceInitial,
        harness_kind: HarnessKind::TraceInitial,
        primary_family: PrimaryFamily::Replanning,
        recommended_solver: Some("grid-d-star-lite"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::TraceInitialOnly,
        producer_item_count: 1,
        expected_levels: 1,
        expected_cases: 1,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "replan-story-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::TraceInitial,
        harness_kind: HarnessKind::TraceInitial,
        primary_family: PrimaryFamily::Replanning,
        recommended_solver: Some("grid-d-star-lite"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::TraceInitialOnly,
        producer_item_count: 14,
        expected_levels: 14,
        expected_cases: 14,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "interpolated-replan-trace-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::TraceInitial,
        harness_kind: HarnessKind::TraceInitial,
        primary_family: PrimaryFamily::Replanning,
        recommended_solver: Some("grid-d-star-lite"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::TraceInitialOnly,
        producer_item_count: 5,
        expected_levels: 5,
        expected_cases: 5,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "interpolated-moving-goal-replan-trace-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::TraceInitial,
        harness_kind: HarnessKind::TraceInitial,
        primary_family: PrimaryFamily::Replanning,
        recommended_solver: Some("grid-d-star-lite"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::TraceInitialOnly,
        producer_item_count: 2,
        expected_levels: 2,
        expected_cases: 2,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "interpolated-partial-path-replan-trace-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::TraceInitial,
        harness_kind: HarnessKind::TraceInitial,
        primary_family: PrimaryFamily::Replanning,
        recommended_solver: Some("grid-d-star-lite"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::TraceInitialOnly,
        producer_item_count: 2,
        expected_levels: 2,
        expected_cases: 2,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "interpolated-fallback-replan-trace-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::TraceInitial,
        harness_kind: HarnessKind::TraceInitial,
        primary_family: PrimaryFamily::Replanning,
        recommended_solver: Some("grid-d-star-lite"),
        projection_kind: ProjectedGeometryKind::Grid,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::Cell,
        packing: PackingRule::TraceInitialOnly,
        producer_item_count: 2,
        expected_levels: 2,
        expected_cases: 2,
        expected_non_export_items: 0,
    },
    ProducerPackSpec {
        pack_id: "dynamic-navmesh-update-pack-v0-alpha",
        wave: "wave4",
        source_kind: SourceKind::TraceInitial,
        harness_kind: HarnessKind::TraceInitial,
        primary_family: PrimaryFamily::Navmesh,
        recommended_solver: Some("navmesh-tra-star"),
        projection_kind: ProjectedGeometryKind::Navmesh,
        execution_mode: ExecutionMode::IndependentQueries,
        endpoint_space: EndpointSpace::SourceUnits,
        packing: PackingRule::TraceInitialOnly,
        producer_item_count: 6,
        expected_levels: 6,
        expected_cases: 6,
        expected_non_export_items: 0,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::ir::{AgentRecord, CaseRecord, Point2f};

    fn grid_item(pack_id: &str, layout_id: &str) -> SourceItemRecord {
        SourceItemRecord {
            pack_id: pack_id.into(),
            source_kind: SourceKind::Scenario,
            layout_id: layout_id.into(),
            geometry: Geometry::Grid {
                width: 2,
                height: 1,
                cells: vec![0, 0],
                cost_model: None,
            },
            cases: vec![CaseRecord {
                case_id: layout_id.into(),
                agents: vec![AgentRecord {
                    agent_id: "a0".into(),
                    start: Point2f { x: 0.0, y: 0.0 },
                    goal: Point2f { x: 1.0, y: 0.0 },
                }],
            }],
        }
    }

    #[test]
    fn wave1_totals_match_freeze_constants() {
        let reg = ConversionRegistry::frozen();
        reg.assert_wave1_totals().unwrap();
    }

    #[test]
    fn all_reason_codes_are_stable_strings() {
        for code in DispositionReasonCode::ALL {
            assert!(!code.as_str().is_empty());
            assert!(
                code.as_str()
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "bad reason code {}",
                code.as_str()
            );
        }
    }

    #[test]
    fn recommended_solvers_are_known() {
        let reg = ConversionRegistry::frozen();
        for pack in reg.packs() {
            if let Some(s) = pack.recommended_solver {
                assert!(
                    reg.is_known_solver(s),
                    "pack {} recommends unknown solver {s}",
                    pack.pack_id
                );
            }
        }
    }

    #[test]
    fn mapf_invalid_starters_are_harness_only() {
        let reg = ConversionRegistry::frozen();
        let item = SourceItemRecord {
            pack_id: "mapf-fixture-pack-v0-alpha".into(),
            source_kind: SourceKind::Fixture,
            layout_id: "starter-invalid-move".into(),
            geometry: Geometry::Grid {
                width: 2,
                height: 1,
                cells: vec![0, 0],
                cost_model: None,
            },
            cases: vec![CaseRecord {
                case_id: "starter-invalid-move".into(),
                agents: vec![AgentRecord {
                    agent_id: "a0".into(),
                    start: Point2f { x: 0.0, y: 0.0 },
                    goal: Point2f { x: 1.0, y: 0.0 },
                }],
            }],
        };
        let decision = reg.decide(&item).unwrap();
        assert!(matches!(
            decision.disposition,
            ConsumerDisposition::HarnessOnly {
                reason_code: DispositionReasonCode::InvalidSourceInitialState
            }
        ));
    }

    #[test]
    fn export_decision_for_baseline_scenario() {
        let reg = ConversionRegistry::frozen();
        let item = grid_item("scenario-pack-v0-alpha", "s0");
        let decision = reg.decide(&item).unwrap();
        assert_eq!(decision.disposition, ConsumerDisposition::Export);
        assert_eq!(decision.primary_family, PrimaryFamily::Grid);
        assert_eq!(decision.projection_kind, ProjectedGeometryKind::Grid);
        assert_eq!(decision.execution_mode, ExecutionMode::IndependentQueries);
        assert_eq!(decision.endpoint_space, EndpointSpace::Cell);
    }

    #[test]
    fn inventory_reconciles_one_to_one() {
        let reg = ConversionRegistry::frozen();
        let item = grid_item("scenario-pack-v0-alpha", "s0");
        let decision = reg.decide(&item).unwrap();
        let identity = item.identity();
        let row = reg.inventory_row(
            identity.clone(),
            ProducerCoverage::Included,
            &decision,
            Some("s0".into()),
            Some(vec!["s0".into()]),
        );
        reg.reconcile_inventory(&[identity], &[row]).unwrap();
    }

    #[test]
    fn inventory_mismatch_is_detected() {
        let reg = ConversionRegistry::frozen();
        let a = SourceIdentity {
            pack_id: "p".into(),
            source_kind: SourceKind::Scenario,
            stable_id: "a".into(),
        };
        let b = SourceIdentity {
            pack_id: "p".into(),
            source_kind: SourceKind::Scenario,
            stable_id: "b".into(),
        };
        let row = InventoryRow {
            source_identity: a.clone(),
            producer_coverage: ProducerCoverage::Included,
            consumer_disposition: ConsumerDisposition::Export,
            target_family: Some(PrimaryFamily::Grid),
            level_id: Some("a".into()),
            case_ids: Some(vec!["a".into()]),
            reason_code: None,
            registry_version: CONVERSION_REGISTRY_VERSION,
        };
        let err = reg.reconcile_inventory(&[a, b], &[row]).unwrap_err();
        assert!(matches!(err, RegistryError::InventoryMismatch(_)));
    }

    #[test]
    fn pack_count_is_complete_for_declared_waves() {
        let reg = ConversionRegistry::frozen();
        let n = reg.packs().count();
        assert!(n >= 20, "expected full wave pack freeze, got {n}");
        // Every pack_id unique
        let mut ids = BTreeSet::new();
        for p in reg.packs() {
            assert!(ids.insert(p.pack_id), "duplicate pack_id {}", p.pack_id);
        }
    }

    #[test]
    fn mapf_export_vs_non_export_counts() {
        let reg = ConversionRegistry::frozen();
        let mapf = reg.get_pack("mapf-fixture-pack-v0-alpha").unwrap();
        assert_eq!(mapf.producer_item_count, 6);
        assert_eq!(mapf.expected_levels, 4);
        assert_eq!(mapf.expected_non_export_items, 2);
        assert_eq!(
            mapf.expected_levels + mapf.expected_non_export_items,
            mapf.producer_item_count
        );
    }
}
