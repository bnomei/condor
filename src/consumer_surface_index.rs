#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerSurfaceDomain {
    SolverPortfolio,
    Replanning,
}

impl ConsumerSurfaceDomain {
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::SolverPortfolio => "solver-portfolio",
            Self::Replanning => "replanning",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsumerSurfaceKind {
    RecommendationApi,
    IntegrationGuide,
    Catalog,
    CatalogExport,
}

impl ConsumerSurfaceKind {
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
    #[must_use]
    pub const fn packet_id(self) -> &'static str {
        self.packet_id
    }

    #[must_use]
    pub const fn domain(self) -> ConsumerSurfaceDomain {
        self.domain
    }

    #[must_use]
    pub const fn kind(self) -> ConsumerSurfaceKind {
        self.kind
    }

    #[must_use]
    pub const fn doc_path(self) -> &'static str {
        self.doc_path
    }

    #[must_use]
    pub const fn rust_entrypoint(self) -> Option<&'static str> {
        self.rust_entrypoint
    }

    #[must_use]
    pub const fn example_command(self) -> Option<&'static str> {
        self.example_command
    }

    #[must_use]
    pub const fn artifact_path(self) -> Option<&'static str> {
        self.artifact_path
    }

    #[must_use]
    pub const fn rationale(self) -> &'static str {
        self.rationale
    }
}

const CONSUMER_SURFACE_INDEX: [ConsumerSurfaceEntry; 5] = [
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
        example_command: Some("cargo run --example capture_solver_portfolio_catalog"),
        artifact_path: Some("artifacts/solver-portfolios/solver-portfolio-catalog-v0.json"),
        rationale: "Canonical machine-readable export surface for the landed solver portfolio catalog.",
    },
    ConsumerSurfaceEntry {
        packet_id: "interpolated-replanning-capture-catalog-v0",
        domain: ConsumerSurfaceDomain::Replanning,
        kind: ConsumerSurfaceKind::CatalogExport,
        doc_path: "docs/interpolated-replanning-capture-catalog-v0.md",
        rust_entrypoint: Some("InterpolatedReplanningCaptureCatalog::catalog"),
        example_command: Some(
            "cargo run --example capture_interpolated_replanning_capture_catalog",
        ),
        artifact_path: Some("artifacts/replanning/interpolated-replanning-capture-catalog-v0.json"),
        rationale: "Stable capture/report catalog over the landed fixed-goal, moving-goal, partial-path, and fallback interpolated replanning surfaces.",
    },
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConsumerSurfaceIndex;

impl ConsumerSurfaceIndex {
    #[must_use]
    pub const fn catalog() -> &'static [ConsumerSurfaceEntry] {
        &CONSUMER_SURFACE_INDEX
    }
}
