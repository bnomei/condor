//! Discovery catalog for Condor's public-facing productization surfaces.
//!
//! Enumerates higher-level **consumer surfaces** (recommendation APIs, guides,
//! specialists, catalogs, catalog exports) layered on top of solver entrypoints. Each row
//! is a landed productization packet with doc path, optional Rust entrypoint,
//! example command, and logical evidence identifier.
//!
//! Distinct from [`crate::public_surface_audit`] (raw inventory of every public
//! type) and `condor::solver_portfolio` (which solver to pick). Condor Lab
//! browses this index under the `consumer-surfaces` section.
//!
//! # Examples
//!
//! ```
//! use condor_bench::consumer_surface_index::ConsumerSurfaceIndex;
//!
//! let entries = ConsumerSurfaceIndex::catalog();
//! assert!(entries.iter().any(|entry| entry.packet_id() == "solver-portfolio-api-v0"));
//! ```

/// Top-level domain for a consumer-facing discovery surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerSurfaceDomain {
    /// Grid workflows, including any-angle waypoint shortcuts.
    Grid,
    /// Solver-selection and recommendation surfaces.
    SolverPortfolio,
    /// Benchmark transparency and progress-tracking surfaces.
    Benchmarking,
    /// Replanning discovery or capture surfaces.
    Replanning,
}

impl ConsumerSurfaceDomain {
    /// Returns the stable slug used in exported discovery artifacts.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::SolverPortfolio => "solver-portfolio",
            Self::Benchmarking => "benchmarking",
            Self::Replanning => "replanning",
        }
    }
}

/// Kind of consumer-facing surface tracked in the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerSurfaceKind {
    /// A task-specific API outside the default solver picks.
    Specialist,
    /// A direct recommendation API surface.
    RecommendationApi,
    /// A narrative guide intended for human onboarding.
    IntegrationGuide,
    /// A reusable catalog surface.
    Catalog,
    /// A machine-readable export surface.
    CatalogExport,
}

impl ConsumerSurfaceKind {
    /// Returns the stable evidence label for this kind.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Specialist => "specialist",
            Self::RecommendationApi => "recommendation-api",
            Self::IntegrationGuide => "integration-guide",
            Self::Catalog => "catalog",
            Self::CatalogExport => "catalog-export",
        }
    }
}

/// One discovery row in the consumer-surface index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsumerSurfaceEntry {
    packet_id: &'static str,
    domain: ConsumerSurfaceDomain,
    kind: ConsumerSurfaceKind,
    doc_path: &'static str,
    rust_entrypoint: Option<&'static str>,
    example_command: Option<&'static str>,
    evidence_id: Option<&'static str>,
    rationale: &'static str,
}

impl ConsumerSurfaceEntry {
    /// Returns the packet that introduced this discovery surface.
    #[must_use]
    pub const fn packet_id(self) -> &'static str {
        self.packet_id
    }

    /// Returns the top-level domain for this surface.
    #[must_use]
    pub const fn domain(self) -> ConsumerSurfaceDomain {
        self.domain
    }

    /// Returns the kind of discovery surface.
    #[must_use]
    pub const fn kind(self) -> ConsumerSurfaceKind {
        self.kind
    }

    /// Returns the canonical human-readable doc path.
    #[must_use]
    pub const fn doc_path(self) -> &'static str {
        self.doc_path
    }

    /// Returns the primary Rust entrypoint, if the surface has one.
    #[must_use]
    pub const fn rust_entrypoint(self) -> Option<&'static str> {
        self.rust_entrypoint
    }

    /// Returns a runnable example command, if the surface ships one.
    #[must_use]
    pub const fn example_command(self) -> Option<&'static str> {
        self.example_command
    }

    /// Returns the logical generated-evidence identifier, if present.
    #[must_use]
    pub const fn evidence_id(self) -> Option<&'static str> {
        self.evidence_id
    }

    /// Returns the short public rationale for why this surface exists.
    #[must_use]
    pub const fn rationale(self) -> &'static str {
        self.rationale
    }
}

pub(crate) const ROUTE_PREVIEWS: &str =
    "cargo run --locked --no-default-features --features grid --example route_previews";
pub(crate) const ROUTE_PINS: &str =
    "cargo run --locked --no-default-features --features grid --example route_pins";
pub(crate) const TOLL_WINDOWS: &str =
    "cargo run --locked --no-default-features --features grid --example toll_windows";
pub(crate) const PATROL_ROUTES: &str =
    "cargo run --locked --no-default-features --features grid --example patrol_routes";
pub(crate) const DOOR_CUTS: &str =
    "cargo run --locked --no-default-features --features grid --example door_cuts";
pub(crate) const TURN_BUDGET: &str =
    "cargo run --locked --no-default-features --features grid --example turn_budget";
pub(crate) const BACKUP_ROUTES: &str =
    "cargo run --locked --no-default-features --features grid --example backup_routes -- ferry";
pub(crate) const CANONICAL_ASTAR_FIELD: &str =
    "cargo run --locked --no-default-features --features grid --example canonical_astar_field";
pub(crate) const LOAD_SPLIT: &str =
    "cargo run --locked --no-default-features --features grid --example load_split";
pub(crate) const REPAIRABLE_ASTAR_FIELD: &str =
    "cargo run --locked --no-default-features --features grid --example repairable_astar_field";
pub(crate) const DOOR_VISITS: &str =
    "cargo run --locked --no-default-features --features grid --example door_visits";
pub(crate) const COUNT_ESCAPES: &str =
    "cargo run --locked --no-default-features --features grid --example count_escapes";
pub(crate) const EXACT_FARES: &str =
    "cargo run --locked --no-default-features --features grid --example exact_fares";
pub(crate) const COURIER_WALKS: &str =
    "cargo run --locked --no-default-features --features grid --example courier_walks";
pub(crate) const ROUTE_CLASSES: &str =
    "cargo run --locked --no-default-features --features grid --example route_classes";
pub(crate) const TWO_STEP_DETOURS: &str =
    "cargo run --locked --no-default-features --features grid --example two_step_detours";
pub(crate) const MAPF_TARGET_ASSIGNMENT: &str =
    "cargo run --locked --no-default-features --features grid --example mapf_target_assignment";
pub(crate) const BAY_DELAYS: &str =
    "cargo run --locked --no-default-features --features grid --example bay_delays";
pub(crate) const DEPARTURE_WINDOWS: &str =
    "cargo run --locked --no-default-features --features grid --example departure_windows";
pub(crate) const SHORTCUT_WAYPOINTS: &str =
    "cargo run --locked --no-default-features --features grid --example shortcut_waypoints";
pub(crate) const REROUTE_AFTER_CLOSURE: &str =
    "cargo run --locked --no-default-features --features grid --example reroute_after_closure";
pub(crate) const ROUTE_CLEARANCE: &str =
    "cargo run --locked --no-default-features --features grid --example route_clearance";
pub(crate) const TERRAIN_SKELETON: &str =
    "cargo run --locked --no-default-features --features grid --example terrain_skeleton";

const fn specialist(
    packet_id: &'static str,
    entrypoint: &'static str,
    command: &'static str,
    rationale: &'static str,
) -> ConsumerSurfaceEntry {
    ConsumerSurfaceEntry {
        packet_id,
        domain: ConsumerSurfaceDomain::Grid,
        kind: ConsumerSurfaceKind::Specialist,
        doc_path: "README.md",
        rust_entrypoint: Some(entrypoint),
        example_command: Some(command),
        evidence_id: None,
        rationale,
    }
}

const CONSUMER_SURFACE_INDEX: [ConsumerSurfaceEntry; 30] = [
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-api-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::RecommendationApi,
        doc_path: "README.md",
        rust_entrypoint: Some("SolverPortfolio::recommend"),
        example_command: Some("cargo run --example solver_selection"),
        evidence_id: None,
        rationale: "Thin recommendation facade over the repo's current best-current picks.",
    },
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-integration-guide-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::IntegrationGuide,
        doc_path: "README.md",
        rust_entrypoint: None,
        example_command: Some("cargo run --example solver_selection"),
        evidence_id: None,
        rationale: "Canonical guide for applying solver portfolio recommendations to Condor's split public APIs.",
    },
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-catalog-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::Catalog,
        doc_path: "README.md",
        rust_entrypoint: Some("SolverPortfolio::catalog"),
        example_command: Some(
            "cargo run -p condor-bench --example inspect_solver_portfolio_catalog",
        ),
        evidence_id: None,
        rationale: "Reusable shared catalog surface for the landed SolverPortfolio recommendation matrix.",
    },
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-catalog-export-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::CatalogExport,
        doc_path: "README.md",
        rust_entrypoint: None,
        example_command: Some(
            "cargo run -p condor-bench --example capture_solver_portfolio_catalog",
        ),
        evidence_id: Some("solver-portfolio-catalog:solver-portfolio-catalog-v0"),
        rationale: "Canonical machine-readable export surface for the landed solver portfolio catalog.",
    },
    ConsumerSurfaceEntry {
        packet_id: "interpolated-replanning-capture-catalog-v0",
        domain: ConsumerSurfaceDomain::Replanning,
        kind: ConsumerSurfaceKind::CatalogExport,
        doc_path: "README.md",
        rust_entrypoint: Some(
            "condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog",
        ),
        example_command: Some(
            "cargo run -p condor-bench --example capture_interpolated_replanning_catalog",
        ),
        evidence_id: Some("replanning-catalog:interpolated-replanning-capture-catalog-v0"),
        rationale: "Stable capture/report catalog over the landed fixed-goal, moving-goal, partial-path, and fallback interpolated replanning surfaces.",
    },
    ConsumerSurfaceEntry {
        packet_id: "benchmark-progress-tracker-v0",
        domain: ConsumerSurfaceDomain::Benchmarking,
        kind: ConsumerSurfaceKind::CatalogExport,
        doc_path: "README.md",
        rust_entrypoint: Some(
            "condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::rows",
        ),
        example_command: Some(
            "cargo run -p condor-bench --example capture_benchmark_progress_tracker",
        ),
        evidence_id: Some("catalog:benchmark-progress-tracker-v0"),
        rationale: "Static export-first benchmark progress tracker with stable row ids, status labels, and evidence pointers.",
    },
    specialist(
        "door-atlas-v0",
        "DoorAtlas",
        ROUTE_PREVIEWS,
        "Door Atlas: try closed or priced gates for one trip. Set every gate in order. Matches A* ties; no route if disconnected or over usize::MAX.",
    ),
    specialist(
        "edit-band-v0",
        "EditBand",
        ROUTE_PREVIEWS,
        "Edit Band: try independent road strokes on one trip. Last absolute write wins. Returns any cheapest route at its full u128 price.",
    ),
    specialist(
        "route-pins-v0",
        "RoutePins",
        ROUTE_PINS,
        "Route Pins: keep sides of blocked posts from drawn walks at the cheapest price only. Track post generations. Choices can conflict.",
    ),
    specialist(
        "toll-windows-v0",
        "TollWindows",
        TOLL_WINDOWS,
        "Toll Windows: try one positive toll for one goal. The inclusive range protects all A* routes. Recheck pins. Outside, replan the flagged start.",
    ),
    specialist(
        "yen-k-shortest-v0",
        "YenKShortest",
        PATROL_ROUTES,
        "Yen: rank up to k loopless routes by cost. Routes can overlap. First matches Dijkstra. Costs above usize::MAX are skipped.",
    ),
    specialist(
        "door-cuts-v0",
        "DoorCuts",
        DOOR_CUTS,
        "Door Pairs: find minimal singles and pairs that cut all cheapest routes. Only pairs count toward the limit. Retry on PairLimit; no partial list.",
    ),
    specialist(
        "turn-budget-v0",
        "TurnBudget",
        TURN_BUDGET,
        "Fewest bends within a usize wallet, then lowest fare. Reuse one trip across wallets. Rebuild after edits. Retry LabelLimit with a higher cap.",
    ),
    specialist(
        "backup-routes-v0",
        "BackupRoutes",
        BACKUP_ROUTES,
        "Minimize the sum for one door loss. Share only unlisted cells. Ferry: 13 + 26 uncapped. Use find_capped at 24 per route: 18 + 24 = 42. Compare: just bench-grid-lab specialists -- --test",
    ),
    specialist(
        "canonical-astar-field-v0",
        "CanonicalAStarField",
        CANONICAL_ASTAR_FIELD,
        "Many starts, one goal on a weighted grid. Match uncapped A* steps and prices, including ties. Rebuild the snapshot after edits or a goal change.",
    ),
    specialist(
        "load-split-v0",
        "LoadSplit",
        LOAD_SPLIT,
        "One depot, cheapest routes. Minimize peak orders per watched tile. The cut proves the peak. No partial batch or collision avoidance.",
    ),
    specialist(
        "repairable-astar-field-v0",
        "RepairableAStarField",
        REPAIRABLE_ASTAR_FIELD,
        "Many starts, one fixed goal. Apply ordered edits to match uncapped A* walks and prices, even on ties. Widespread changes can force a rebuild.",
    ),
    specialist(
        "door-visits-v0",
        "DoorVisits",
        DOOR_VISITS,
        "One trip, 1-8 ordered gates. Get total expansions, a cell by one-based rank and capped A* results. No quote? Run A* on the edited grid with the same cap.",
    ),
    specialist(
        "shortest-path-count-v0",
        "ShortestPathCount",
        COUNT_ESCAPES,
        "How many cheapest walks? Count corner swaps separately. Get cost and count, no paths. At u64::MAX the count is a lower bound.",
    ),
    specialist(
        "fare-menu-v0",
        "FareMenu",
        EXACT_FARES,
        "Which exact fares can I pay without revisiting a tile? Count cheapest to +8. Four-way NW→SE: 112/212/231→112/212/331. Fare 8: 1→0 routes. Check: just bench-grid-lab specialists -- --test",
    ),
    specialist(
        "all-optimal-paths-v0",
        "AllOptimalPaths",
        COURIER_WALKS,
        "Which cheapest walks can I play? List up to max_paths. At the cap, check ShortestPathCount on the same trip. Yen may include dearer walks.",
    ),
    specialist(
        "route-classes-v0",
        "RouteClasses",
        ROUTE_CLASSES,
        "Many starts, one goal. Group cheapest walks by equal-toll corner swaps. Counts saturate at u64::MAX. Use Yen for a mix of prices.",
    ),
    specialist(
        "two-step-detours-v0",
        "TwoStepDetours",
        TWO_STEP_DETOURS,
        "One unit-cost trip. Pick or identify simple walks exactly two moves longer than shortest. Caps limit ranks. Use Yen for a mix of prices.",
    ),
    specialist(
        "mapf-target-assignment-v0",
        "MapfTargetAssignment",
        MAPF_TARGET_ASSIGNMENT,
        "Which interchangeable bays minimize total hops? The named two-cell swap fails. Allow either bay: zero hops. Get indices and a bound, no paths or prices.",
    ),
    specialist(
        "bay-delays-v0",
        "BayDelays",
        BAY_DELAYS,
        "Which interchangeable bays need one extra tick? Delay the fewest final occupants at minimum moves. Joint plan: [east, center] due [1,1] delays east.",
    ),
    specialist(
        "departure-windows-v0",
        "DepartureWindows",
        DEPARTURE_WINDOWS,
        "When can I spawn in fixed traffic and park through H? Spawn → arrival: 0→7, 1 misses, 2→3. Rebuild on edits. Compare: just bench-grid-lab specialists -- --test",
    ),
    specialist(
        "shortcut-waypoints-v0",
        "shortcut_waypoints",
        SHORTCUT_WAYPOINTS,
        "Which waypoints can I skip in order? 3×3, center blocked: RRDRDD keeps [0,3,6] (4.472) over greedy [0,4,6] (5.162). Open: [0,6]. Recheck after edits. Compare: just bench-grid-lab specialists -- --test",
    ),
    specialist(
        "reroute-after-closure-v0",
        "reroute_after_closure",
        REROUTE_AFTER_CLOSURE,
        "Which couriers need new orders? Change the fewest. 0123/4567, H=2: close 4. One hit forces three changes: 045 211 322 → 015 221 332. Close 7 instead: none. Joint check: just bench-grid-lab specialists -- --test",
    ),
    specialist(
        "route-clearance-v0",
        "RouteEdit",
        ROUTE_CLEARANCE,
        "Which tickets must pause during a route edit? Market 3×3: DDRR → RRDD. Both walks are clear of bookings. Pause 10, 20, 30 for any shortest script (4 swaps). Check: just bench-grid-lab specialists -- --test",
    ),
    specialist(
        "terrain-skeleton-v0",
        "TerrainSkeleton",
        TERRAIN_SKELETON,
        "Reuse one view for repeated rows or columns. Match unlimited A* paths and ties even with weights. Rebuild after edits.",
    ),
];

/// Static discovery index over Condor's consumer-facing surfaces.
///
/// # Examples
///
/// ```
/// use condor_bench::consumer_surface_index::{ConsumerSurfaceIndex, ConsumerSurfaceKind};
///
/// let entries = ConsumerSurfaceIndex::catalog();
/// assert!(entries
///     .iter()
///     .any(|entry| entry.kind() == ConsumerSurfaceKind::CatalogExport));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConsumerSurfaceIndex;

impl ConsumerSurfaceIndex {
    /// Returns the static discovery catalog.
    #[must_use]
    pub const fn catalog() -> &'static [ConsumerSurfaceEntry] {
        &CONSUMER_SURFACE_INDEX
    }
}
