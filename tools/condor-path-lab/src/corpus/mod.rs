//! Path Lab corpus conversion policy and IR freeze (Levels FTW).
//!
//! Ownership:
//! - **Harness** owns fixture bytes and emits ephemeral JSONL IR on stdout.
//! - **Path Lab** owns this conversion registry, the IR JSON Schema under
//!   `schemas/corpus-ir-v1.schema.json`, LDtk materialization (G5+), and the
//!   committed product trees under `corpus/` (G8).
//!
//! The IR is **export-only build-time handoff**. The Path Lab main binary and
//! TUI never open it. No Cargo dependency on `condor-harness` is authorized.
//!
//! G1 freezes schema framing, enums, reason codes, packing rules, and measured
//! producer inventory counts. Materialize/validate/examples land in G5.

mod contract;
mod ir;
mod materialize;
mod registry;
mod stream;

pub use contract::{
    CORPUS_SCHEMA_VERSION, EndpointSpace, ExecutionMode, HarnessKind, LevelContract, LevelMeta,
    PrimaryFamily, ProjectedGeometryKind,
};
pub use ir::{
    AgentRecord, CanonicalDigest, CaseRecord, CorpusEnd, CorpusHeader, Geometry, IR_SCHEMA_ID,
    IR_VERSION, IrRecord, Point2f, ProducerCoverage, ProducerCoverageRecord, RecordCounts,
    SourceIdentity, SourceItemRecord, SourceKind,
};
pub use materialize::{
    MaterializeError, StageResult, accept_family, corpus_root, stage_from_stream, staging_root,
    trees_equal,
};
pub use registry::{
    CONVERSION_REGISTRY_VERSION, ConsumerDisposition, ConversionDecision, DispositionReasonCode,
    InventoryRow, PackFreeze, PackingRule, ProducerPackSpec, RegistryError, TargetFamily,
    WAVE1_EXPECTED_CASES, WAVE1_EXPECTED_LEVELS,
};
pub use stream::{
    CoverageRow, ParsedStream, StreamError, parse_stream, write_synthetic_grid_stream,
};

use registry::ConversionRegistry;

/// Shared conversion registry instance (frozen G1 policy).
pub fn conversion_registry() -> &'static ConversionRegistry {
    ConversionRegistry::global()
}
