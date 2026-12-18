//! Native Polyanya navmesh router re-exported from the navmesh owner crate.
//!
//! # Facade role
//!
//! - **Owner:** `condor-pathfinding-navmesh` (feature `polyanya` on that crate).
//! - **This module:** feature-gated (`polyanya`, which implies `navmesh` and
//!   `polygonal`) thin compatibility shim for [`Polyanya`].
//! - **Recommendation:** for [`crate::SolverUseCase::ExactNavmeshRouting`],
//!   call `Polyanya.search(&navmesh, query)` via [`crate::NavmeshPathfinder`].
//!   [`crate::TRAStarBuilder`] supports repeated queries on a prepared mesh
//!   but does not guarantee globally shortest paths.

pub use condor_navmesh::Polyanya;
