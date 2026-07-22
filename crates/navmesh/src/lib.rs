//! Navmesh-domain runtime implementation.
//!
//! The crate owns the static and prepared mesh substrate plus channel search,
//! TA*, TRA*, and optional Polyanya routing. The facade only re-exports these
//! types for compatibility.

#![forbid(unsafe_code)]

pub mod algorithms;
pub mod navmesh;
#[cfg(feature = "polyanya")]
pub mod polyanya;

pub use algorithms::{channel_search::ChannelSearch, ta_star::TAStar, tra_star::*};
pub use condor_core::{Point2, SearchOutcome, SearchPathCost, SearchVisitStats};
pub use condor_geometry::{
    continuous::{
        PolygonPath, PolygonPathBuildError, PolygonPathfinder, PolygonSearchError,
        PolygonSearchResult, PolygonSearchStats,
    },
    polygonal::{
        Polygon, PolygonEndpoint, PolygonScene, PolygonSearchRequest, PolygonValidationError,
        WorldBounds,
    },
};
pub use navmesh::{
    DynamicNavmeshError, DynamicNavmeshPortalKey, DynamicNavmeshState, DynamicNavmeshUpdate,
    DynamicPreparedNavmeshQuery, DynamicPreparedNavmeshQueryMetadata,
    DynamicPreparedNavmeshQueryResult, DynamicPreparedNavmeshRebuildStatus, Navmesh, NavmeshCell,
    NavmeshPath, NavmeshPathfinder, NavmeshPortal, NavmeshQuery, NavmeshQueryResult,
    NavmeshSearchError, NavmeshSearchResult, NavmeshSearchStats, NavmeshValidationError,
    PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder, StaticPreparedNavmesh,
    StaticPreparedNavmeshBuilder,
};
/// Compatibility namespace for callers that previously reached polygonal
/// primitives through the facade while exercising navmesh contracts.
pub mod polygonal {
    pub use condor_geometry::polygonal::*;
}

#[cfg(feature = "polyanya")]
pub use polyanya::Polyanya;
