#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedReplanningCaptureFamily {
    FixedGoal,
    MovingGoal,
    PartialPath,
    Fallback,
}

impl InterpolatedReplanningCaptureFamily {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedReplanningCaptureStage {
    Foundation,
    FieldDStar,
}

impl InterpolatedReplanningCaptureStage {
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Foundation => "foundation",
            Self::FieldDStar => "field-d-star",
        }
    }
}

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
    #[must_use]
    pub const fn family(self) -> InterpolatedReplanningCaptureFamily {
        self.family
    }

    #[must_use]
    pub const fn stage(self) -> InterpolatedReplanningCaptureStage {
        self.stage
    }

    #[must_use]
    pub const fn capture_target(self) -> &'static str {
        self.capture_target
    }

    #[must_use]
    pub const fn pack_id(self) -> &'static str {
        self.pack_id
    }

    #[must_use]
    pub const fn artifact_path(self) -> &'static str {
        self.artifact_path
    }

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
        artifact_path: "artifacts/benchmark-reports/interpolated-replanning-foundation-interpolated-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical fixed-goal foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::FixedGoal,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star",
        pack_id: "interpolated-replan-trace-pack-v0-alpha",
        artifact_path: "artifacts/benchmark-reports/field-d-star-interpolated-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical direct FieldDStar fixed-goal capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::MovingGoal,
        stage: InterpolatedReplanningCaptureStage::Foundation,
        capture_target: "moving-goal-foundation",
        pack_id: "interpolated-moving-goal-replan-trace-pack-v0-alpha",
        artifact_path: "artifacts/benchmark-reports/moving-goal-foundation-interpolated-moving-goal-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical mutable-goal foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::MovingGoal,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star-moving-goal",
        pack_id: "interpolated-moving-goal-replan-trace-pack-v0-alpha",
        artifact_path: "artifacts/benchmark-reports/field-d-star-moving-goal-interpolated-moving-goal-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical moving-goal FieldDStar capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::PartialPath,
        stage: InterpolatedReplanningCaptureStage::Foundation,
        capture_target: "partial-path-foundation",
        pack_id: "interpolated-partial-path-replan-trace-pack-v0-alpha",
        artifact_path: "artifacts/benchmark-reports/partial-path-foundation-interpolated-partial-path-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical partial-path foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::PartialPath,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star-partial-path",
        pack_id: "interpolated-partial-path-replan-trace-pack-v0-alpha",
        artifact_path: "artifacts/benchmark-reports/field-d-star-partial-path-interpolated-partial-path-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical partial-path FieldDStar capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::Fallback,
        stage: InterpolatedReplanningCaptureStage::Foundation,
        capture_target: "fallback-foundation",
        pack_id: "interpolated-fallback-replan-trace-pack-v0-alpha",
        artifact_path: "artifacts/benchmark-reports/fallback-foundation-interpolated-fallback-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical fallback foundation capture on the landed interpolated replanning lane.",
    },
    InterpolatedReplanningCaptureSurface {
        family: InterpolatedReplanningCaptureFamily::Fallback,
        stage: InterpolatedReplanningCaptureStage::FieldDStar,
        capture_target: "field-d-star-fallback",
        pack_id: "interpolated-fallback-replan-trace-pack-v0-alpha",
        artifact_path: "artifacts/benchmark-reports/field-d-star-fallback-interpolated-fallback-replan-trace-pack-v0-alpha.json",
        rationale: "Canonical fallback FieldDStar capture on the landed interpolated replanning lane.",
    },
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InterpolatedReplanningCaptureCatalog;

impl InterpolatedReplanningCaptureCatalog {
    #[must_use]
    pub const fn catalog() -> &'static [InterpolatedReplanningCaptureSurface] {
        &INTERPOLATED_REPLANNING_CAPTURE_CATALOG
    }
}
