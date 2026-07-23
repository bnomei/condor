//! Final pre-release summary over the landed public-readiness packet set.
//!
//! **Release readiness** snapshot: which public-readiness gates have landed
//! (surface audit, API curation, quickstart, scorecard, stability matrix) and
//! which remain a **manual checklist** before declaring a release.
//!
//! Does not automate publishing, version bumps, or crates.io upload. Each gate
//! points at a doc path, optional artifact, and validation command so humans
//! and capture tooling can re-prove the gate exists.
//!
//! # Examples
//!
//! ```
//! use condor_bench::release_readiness::{ReleaseGateStatus, ReleaseReadiness};
//!
//! let gates = ReleaseReadiness::gates();
//! assert!(gates
//!     .iter()
//!     .any(|gate| gate.status == ReleaseGateStatus::ManualChecklist));
//! ```

use serde::Serialize;

/// Status for a gate in the release-readiness snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ReleaseGateStatus {
    /// The underlying public-readiness packet has landed.
    Complete,
    /// The packet exists, but the final release action is still manual.
    ManualChecklist,
}

impl ReleaseGateStatus {
    /// Returns the stable export label for this gate status.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            ReleaseGateStatus::Complete => "complete",
            ReleaseGateStatus::ManualChecklist => "manual-checklist",
        }
    }
}

/// One gate in the public release-readiness snapshot.
#[derive(Debug, Clone, Serialize)]
pub struct ReleaseReadinessGate {
    /// Human-readable gate name.
    pub gate: &'static str,
    /// Current status of the gate.
    pub status: ReleaseGateStatus,
    /// Canonical documentation path for this gate.
    pub doc_path: &'static str,
    /// Logical generated-evidence identifier, if the gate exports one.
    pub evidence_id: Option<&'static str>,
    /// Validation command that proves the gate exists.
    pub validation: &'static str,
    /// Optional note clarifying what the gate represents.
    pub note: Option<&'static str>,
}

const RELEASE_READINESS_GATES: [ReleaseReadinessGate; 6] = [
    ReleaseReadinessGate {
        gate: "Public surface audit",
        status: ReleaseGateStatus::Complete,
        doc_path: "README.md",
        evidence_id: Some("catalog:public-surface-audit-v0"),
        validation: "cargo run -p condor-bench --example capture_public_surface_audit",
        note: Some("Inventory proof of every external-facing crate, doc, and artifact."),
    },
    ReleaseReadinessGate {
        gate: "Public API curation",
        status: ReleaseGateStatus::Complete,
        doc_path: "README.md",
        evidence_id: None,
        validation: "just test-condor-bench-product-surface",
        note: Some(
            "Curated entrypoint map plus README guidance keeps the split API shape explicit.",
        ),
    },
    ReleaseReadinessGate {
        gate: "Consumer example suite",
        status: ReleaseGateStatus::Complete,
        doc_path: "README.md",
        evidence_id: None,
        validation: "cargo run --example solver_selection",
        note: Some(
            "Nine focused caller-owned flows cover solver selection, grids, polygons, and navmeshes.",
        ),
    },
    ReleaseReadinessGate {
        gate: "Benchmark scorecard",
        status: ReleaseGateStatus::Complete,
        doc_path: "README.md",
        evidence_id: Some("catalog:benchmark-scorecard-v0"),
        validation: "cargo run -p condor-bench --example capture_benchmark_scorecard",
        note: Some("Scorecard tracks covered surfaces, capture-only lanes, and explicit gaps."),
    },
    ReleaseReadinessGate {
        gate: "Stability matrix",
        status: ReleaseGateStatus::Complete,
        doc_path: "README.md",
        evidence_id: Some("catalog:stability-matrix-v0"),
        validation: "cargo run -p condor-bench --example capture_stability_matrix",
        note: Some("Readable readiness matrix that keeps watch-only lanes transparent."),
    },
    ReleaseReadinessGate {
        gate: "Release readiness checklist",
        status: ReleaseGateStatus::ManualChecklist,
        doc_path: "CONTRIBUTING.md",
        evidence_id: Some("catalog:release-readiness-v0"),
        validation: "cargo run -p condor-bench --example capture_release_readiness",
        note: Some("Manual pre-release checklist describes the steps before declaring a release."),
    },
];

/// Static release-readiness snapshot over the public-readiness branch.
///
/// # Examples
///
/// ```
/// use condor_bench::release_readiness::ReleaseReadiness;
///
/// let checklist_gate = ReleaseReadiness::gates()
///     .iter()
///     .find(|gate| gate.gate == "Release readiness checklist")
///     .expect("checklist gate");
///
/// assert!(checklist_gate.evidence_id.is_some());
/// ```
pub struct ReleaseReadiness;

impl ReleaseReadiness {
    /// Returns the static release-readiness gates.
    #[must_use]
    pub const fn gates() -> &'static [ReleaseReadinessGate] {
        &RELEASE_READINESS_GATES
    }
}
