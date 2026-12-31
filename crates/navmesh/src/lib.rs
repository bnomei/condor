//! Connectivity and continuous routes through convex cells joined by portals.
//!
//! [`Navmesh::query`] checks cell connectivity without constructing a path.
//! For a route, [`ChannelSearch`] shortens a chain of portal midpoints and
//! [`TAStar`] also tries portal endpoints. Both start from a minimum-hop
//! corridor, which need not yield the shortest Euclidean path. [`TRAStarBuilder`]
//! prepares the mesh for repeated queries with the same local refinement.
//! The `polyanya` feature adds online and prepared portal-interval search.
//!
//! Call [`Navmesh::validate`] before using a [`NavmeshPathfinder`]. Prepared
//! builders validate and copy the mesh. After changing availability, use
//! [`DynamicNavmeshState::materialize`] and rebuild any indexes needed for the
//! new snapshot. Earlier maps and paths still refer to the old snapshot.
//!
//! # Example: prepare once
//!
//! ```
//! use condor_navmesh::{
//!     Navmesh, NavmeshCell, Point2, PreparedNavmesh, PreparedNavmeshBuilder, TRAStarBuilder,
//! };
//!
//! let navmesh = Navmesh::new(
//!     vec![NavmeshCell::new(
//!         "cell-0",
//!         vec![
//!             Point2::new(0.0, 0.0),
//!             Point2::new(2.0, 0.0),
//!             Point2::new(0.0, 2.0),
//!         ],
//!     )],
//!     vec![],
//! );
//! let prepared = TRAStarBuilder
//!     .preprocess(&navmesh)
//!     .expect("the single convex cell is valid");
//! assert_eq!(prepared.name(), "tra-star");
//! ```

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
/// Compatibility namespace for the geometry crate's polygonal scene types.
pub mod polygonal {
    pub use condor_geometry::polygonal::*;
}

#[cfg(feature = "polyanya")]
pub use polyanya::{Polyanya, PolyanyaBuilder, PreparedPolyanya};
