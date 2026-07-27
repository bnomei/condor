//! Level contract types stamped into committed LDtk corpus levels.
//!
//! Durable product input lives under `corpus/` as LDtk projects. Path Lab loads
//! those documents directly; there is no build-time IR export pipeline.
//!
//! Soft metadata is never a hard compatibility input.

mod contract;

pub use contract::{
    CORPUS_SCHEMA_VERSION, EndpointSpace, ExecutionMode, HarnessKind, LevelContract, LevelMeta,
    PrimaryFamily, ProjectedGeometryKind,
};
