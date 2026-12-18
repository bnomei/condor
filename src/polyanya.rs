//! Native Polyanya navmesh router re-exported from the navmesh owner crate.
//!
//! # Facade role
//!
//! - **Owner:** `condor-pathfinding-navmesh` (feature `polyanya` on that crate).
//! - **This module:** feature-gated (`polyanya`, which implies `navmesh` and
//!   `polygonal`) re-exports of the online and prepared solvers.
//! - **Recommendation:** for [`crate::SolverUseCase::ExactNavmeshRouting`],
//!   call `Polyanya.search(&navmesh, query)` via [`crate::NavmeshPathfinder`].
//!   For repeated queries, use [`PolyanyaBuilder`] via [`crate::PreparedNavmeshBuilder`]
//!   and call [`PreparedPolyanya::search`] on the snapshot.

pub use condor_navmesh::{Polyanya, PolyanyaBuilder, PreparedPolyanya};
