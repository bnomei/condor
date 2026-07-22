//! Discovery catalog for Condor's public-facing productization surfaces.
//!
//! Enumerates higher-level **consumer surfaces** (recommendation APIs, guides,
//! catalogs, catalog exports) layered on top of solver entrypoints. Each row
//! is a landed productization packet with doc path, optional Rust entrypoint,
//! example command, and artifact path.
//!
//! Distinct from [`crate::public_surface_audit`] (raw inventory of every public
//! type) and [`crate::solver_portfolio`] (which solver to pick). Condor Lab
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
            Self::SolverPortfolio => "solver-portfolio",
            Self::Benchmarking => "benchmarking",
            Self::Replanning => "replanning",
        }
    }
}

/// Kind of consumer-facing surface tracked in the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerSurfaceKind {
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
    /// Returns the stable artifact label for this kind.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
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
    artifact_path: Option<&'static str>,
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

    /// Returns the machine-readable artifact path, if present.
    #[must_use]
    pub const fn artifact_path(self) -> Option<&'static str> {
        self.artifact_path
    }

    /// Returns the short public rationale for why this surface exists.
    #[must_use]
    pub const fn rationale(self) -> &'static str {
        self.rationale
    }
}

const CONSUMER_SURFACE_INDEX: [ConsumerSurfaceEntry; 6] = [
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-api-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::RecommendationApi,
        doc_path: "README.md",
        rust_entrypoint: Some("SolverPortfolio::recommend"),
        example_command: Some("cargo run --example solver_portfolio_api"),
        artifact_path: None,
        rationale: "Thin recommendation facade over the repo's current best-current picks.",
    },
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-integration-guide-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::IntegrationGuide,
        doc_path: "docs/solver-portfolio-integration-guide-v0.md",
        rust_entrypoint: None,
        example_command: Some("cargo run --example solver_portfolio_integration_guide"),
        artifact_path: None,
        rationale: "Canonical guide for applying solver portfolio recommendations to Condor's split public APIs.",
    },
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-catalog-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::Catalog,
        doc_path: "docs/solver-portfolio-integration-guide-v0.md",
        rust_entrypoint: Some("SolverPortfolio::catalog"),
        example_command: Some("cargo run --example solver_portfolio_catalog"),
        artifact_path: None,
        rationale: "Reusable shared catalog surface for the landed SolverPortfolio recommendation matrix.",
    },
    ConsumerSurfaceEntry {
        packet_id: "solver-portfolio-catalog-export-v0",
        domain: ConsumerSurfaceDomain::SolverPortfolio,
        kind: ConsumerSurfaceKind::CatalogExport,
        doc_path: "docs/solver-portfolio-catalog-export-v0.md",
        rust_entrypoint: None,
        example_command: Some("cargo run -p condor-bench --example capture_solver_portfolio_catalog"),
        artifact_path: Some("target/condor/solver-portfolios/solver-portfolio-catalog-v0.json"),
        rationale: "Canonical machine-readable export surface for the landed solver portfolio catalog.",
    },
    ConsumerSurfaceEntry {
        packet_id: "interpolated-replanning-capture-catalog-v0",
        domain: ConsumerSurfaceDomain::Replanning,
        kind: ConsumerSurfaceKind::CatalogExport,
        doc_path: "docs/interpolated-replanning-capture-catalog-v0.md",
        rust_entrypoint: Some(
            "condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog",
        ),
        example_command: Some(
            "cargo run -p condor-bench --example capture_interpolated_replanning_capture_catalog",
        ),
        artifact_path: Some("target/condor/replanning/interpolated-replanning-capture-catalog-v0.json"),
        rationale: "Stable capture/report catalog over the landed fixed-goal, moving-goal, partial-path, and fallback interpolated replanning surfaces.",
    },
    ConsumerSurfaceEntry {
        packet_id: "benchmark-progress-tracker-v0",
        domain: ConsumerSurfaceDomain::Benchmarking,
        kind: ConsumerSurfaceKind::CatalogExport,
        doc_path: "docs/benchmark-progress-tracker-v0.md",
        rust_entrypoint: Some(
            "condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::rows",
        ),
        example_command: Some(
            "cargo run -p condor-bench --example capture_benchmark_progress_tracker",
        ),
        artifact_path: Some("target/condor/catalogs/benchmark-progress-tracker-v0.json"),
        rationale: "Static export-first benchmark progress tracker with stable row ids, status labels, and evidence pointers.",
    },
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
