//! Optional LDtk level fields for Path Lab scenarios.
//!
//! [`LevelContract`] declares solver requirements. [`LevelMeta`] describes
//! provenance and preferences without restricting solver compatibility.

mod contract;

pub use contract::{
    CORPUS_SCHEMA_VERSION, EndpointSpace, ExecutionMode, HarnessKind, LevelContract, LevelMeta,
    PrimaryFamily, ProjectedGeometryKind,
};
