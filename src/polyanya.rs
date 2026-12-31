//! Exact shortest paths through the portals of a static navmesh.
//!
//! For one route, validate the mesh with [`crate::Navmesh::validate`],
//! then call `Polyanya.search(&mesh, query)` with
//! [`crate::NavmeshPathfinder`] in scope. For repeated routes, use
//! [`PolyanyaBuilder`] with [`crate::PreparedNavmeshBuilder`] to index the
//! mesh once. Call [`PreparedPolyanya::search`] with either endpoint varying.
//! Rebuild the snapshot when geometry or portal availability changes.

pub use condor_navmesh::{Polyanya, PolyanyaBuilder, PreparedPolyanya};
