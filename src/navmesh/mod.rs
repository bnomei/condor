//! Route through convex cells connected by portals.
//!
//! [`Navmesh::query`] checks connectivity. To obtain a path, use a
//! [`NavmeshPathfinder`] or a prepared solver such as [`crate::PreparedTRAStar`].
//! [`DynamicNavmeshState`] tracks availability separately from the base mesh.
//! Rebuild prepared maps when cells or portals change availability.

pub use condor_navmesh::navmesh::*;
