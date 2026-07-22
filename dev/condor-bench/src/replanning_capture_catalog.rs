//! Catalog of the shipped interpolated replanning capture/report surfaces.
//!
//! Static transparency inventory over the **found / partial / fallback** capture
//! families for the interpolated replanning lane ([`crate::replanning`]). Each
//! row points at a CLI capture target, pack id, and tracked artifact path so
//! docs and the condor-lab TUI can browse coverage without parsing JSON.
//!
//! # Families × stages
//!
//! Each of fixed-goal, moving-goal, partial-path, and fallback has:
//!
//! - a **foundation** capture (lane-level pack)
//! - a **FieldDStar** capture (direct solver surface on the same pack)
//!
//! This module does not run captures or load fixtures; it only enumerates them.
//!
//! # Examples
//!
//! ```
//! use condor_bench::replanning_capture_catalog::{
//!     InterpolatedReplanningCaptureCatalog,
//!     InterpolatedReplanningCaptureFamily,
//! };
//!
//! let rows = InterpolatedReplanningCaptureCatalog::catalog();
//! assert!(rows
//!     .iter()
//!     .any(|row| row.family() == InterpolatedReplanningCaptureFamily::FixedGoal));
//! ```

/// Interpolated replanning trace family represented in the capture catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedReplanningCaptureFamily {
    /// Fixed-goal replanning captures.
    FixedGoal,
    /// Moving-goal replanning captures.
    MovingGoal,
    /// Partial-path replanning captures.
    PartialPath,
    /// Fallback replanning captures.
    Fallback,
}

impl InterpolatedReplanningCaptureFamily {
    /// Returns the stable slug used in exported capture artifacts.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::FixedGoal => "fixed-goal",
            Self::MovingGoal => "moving-goal",
            Self::PartialPath => "partial-path",
            Self::Fallback => "fallback",
        }
    }
}

/// Stage within an interpolated replanning capture family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedReplanningCaptureStage {
    /// Shared family foundation capture.
    Foundation,
    /// Direct `FieldDStar` capture on the same family.
    FieldDStar,
}

impl InterpolatedReplanningCaptureStage {
    /// Returns the stable artifact label for this stage.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Foundation => "foundation",
            Self::FieldDStar => "field-d-star",
        }
    }
}

/// One exported interpolated replanning capture surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterpolatedReplanningCaptureSurface {
    family: InterpolatedReplanningCaptureFamily,
    stage: InterpolatedReplanningCaptureStage,
    capture_target: &'static str,
    pack_id: &'static str,
    artifact_path: &'static str,
    rationale: &'static str,
}

impl InterpolatedReplanningCaptureSurface {
    /// Returns the capture family.
    #[must_use]
    pub const fn family(self) -> InterpolatedReplanningCaptureFamily {
        self.family
    }

    /// Returns the stage within the family.
    #[must_use]
    pub const fn stage(self) -> InterpolatedReplanningCaptureStage {
        self.stage
    }

    /// Returns the CLI capture target used to produce the artifact.
    #[must_use]
    pub const fn capture_target(self) -> &'static str {
        self.capture_target
    }

    /// Returns the canonical pack identifier behind this capture.
    #[must_use]
    pub const fn pack_id(self) -> &'static str {
        self.pack_id
    }

    /// Returns the tracked artifact path for this capture surface.
    #[must_use]
    pub const fn artifact_path(self) -> &'static str {
        self.artifact_path
    }

    /// Returns the short rationale for keeping this capture on record.
    #[must_use]
    pub const fn rationale(self) -> &'static str {
        self.rationale
    }
}

const INTERPOLATED_REPLANNING_CAPTURE_CATALOG: [InterpolatedReplanningCaptureSurface; 8] = [
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::FixedGoal,
        stage: InterpolatedReplanningCaptureStage::Foundation,
        capture_target: "interpolated-foundation",
        pack_id: "interpolated-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/interpolated-replanning-foundation-interpolated-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical fixed-goal foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::FixedGoal,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star",
        pack_id: "interpolated-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/field-d-star-interpolated-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical direct FieldDStar fixed-goal capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::MovingGoal,
        stage: InterpolatedReplanningCaptureStage::Foundation,
        capture_target: "moving-goal-foundation",
        pack_id: "interpolated-moving-goal-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/moving-goal-foundation-interpolated-moving-goal-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical mutable-goal foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::MovingGoal,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star-moving-goal",
        pack_id: "interpolated-moving-goal-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/field-d-star-moving-goal-interpolated-moving-goal-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical moving-goal FieldDStar capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::PartialPath,
        stage: InterpolatedReplanningCaptureStage::Foundation,
        capture_target: "partial-path-foundation",
        pack_id: "interpolated-partial-path-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/partial-path-foundation-interpolated-partial-path-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical partial-path foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::PartialPath,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star-partial-path",
        pack_id: "interpolated-partial-path-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/field-d-star-partial-path-interpolated-partial-path-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical partial-path FieldDStar capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::Fallback,
        stage: InterpolatedReplanningCaptureStage::Foundation,
        capture_target: "fallback-foundation",
        pack_id: "interpolated-fallback-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/fallback-foundation-interpolated-fallback-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical fallback foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::Fallback,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star-fallback",
        pack_id: "interpolated-fallback-replan-trace-pack-v0-alpha",
        artifact_path: "target/condor/benchmark-reports/field-d-star-fallback-interpolated-fallback-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical fallback FieldDStar capture on the landed interpolated replanning lane.",
    },
];

/// Static catalog over Condor's interpolated replanning capture surfaces.
///
/// # Examples
///
/// ```
/// use condor_bench::replanning_capture_catalog::{
///     InterpolatedReplanningCaptureCatalog,
///     InterpolatedReplanningCaptureStage,
/// };
///
/// let rows = InterpolatedReplanningCaptureCatalog::catalog();
/// assert!(rows
///     .iter()
///     .any(|row| row.stage() == InterpolatedReplanningCaptureStage::FieldDStar));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InterpolatedReplanningCaptureCatalog;

impl InterpolatedReplanningCaptureCatalog {
    /// Returns the static interpolated replanning capture catalog.
    #[must_use]
    pub const fn catalog() -> &'static [InterpolatedReplanningCaptureSurface] {
        &INTERPOLATED_REPLANNING_CAPTURE_CATALOG
    }
}
