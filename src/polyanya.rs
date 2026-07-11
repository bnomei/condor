//! Polyanya-backed [`NavmeshPathfinder`](crate::NavmeshPathfinder) over validated navmeshes.
//!
//! [`Polyanya`] adapts Condor's convex-cell [`Navmesh`] into the
//! external Polyanya mesh representation, runs the library path query, then
//! maps the triangle corridor back to Condor cells and string-pulls for a
//! walkable free-space polyline.
//!
//! Pipeline:
//!
//! 1. Connectivity precheck via [`Navmesh::query`]
//! 2. [`PolyanyaMeshAdapter`] conversion + bake
//! 3. External path → cell corridor
//! 4. [`pull_string`](crate::navmesh::funnel::pull_string) funnel
//! 5. Final [`Navmesh::path_is_walkable`] check
//!
//! This is a [`NavmeshPathfinder`](crate::NavmeshPathfinder) adapter, not a grid pathfinder and not a
//! prepared preprocess/query builder (use prepared navmesh surfaces for that).

use glam::Vec2;

use crate::{
    Navmesh, NavmeshPathfinder, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2,
    PolygonPath,
    navmesh::adapter::{PolyanyaMeshAdapter, points_equal, to_external_vec2},
};

/// [`NavmeshPathfinder`](crate::NavmeshPathfinder) that routes through Polyanya then Condor string-pulling.
///
/// **Role**: exact-style continuous path on a static navmesh cell graph.
/// **Cost**: Euclidean polyline length after funneling.
///
/// Mesh-adaptation failures are returned as
/// [`NavmeshSearchError::PolyanyaMeshAdapter`](crate::navmesh::NavmeshSearchError::PolyanyaMeshAdapter),
/// preserving the underlying [`PolyanyaMeshAdapterError`](crate::navmesh::adapter::PolyanyaMeshAdapterError).
/// Invalid start/goal (outside walkable cells) use the standard navmesh search
/// errors. Failed external path, corridor build, or post-funnel walkability
/// yields no-path with whatever expansion count was observed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Polyanya;

impl NavmeshPathfinder for Polyanya {
    fn name(&self) -> &'static str {
        "polyanya"
    }

    /// Route `query` on `navmesh` through Polyanya + funnel validation.
    ///
    /// See the type-level docs for pipeline stages and error mapping.
    fn search(&self, navmesh: &Navmesh, query: NavmeshQuery) -> NavmeshSearchResult {
        match navmesh.query(query) {
            NavmeshQueryResult::InvalidStart => {
                return Err(crate::NavmeshSearchError::InvalidStart { point: query.start });
            }
            NavmeshQueryResult::InvalidGoal => {
                return Err(crate::NavmeshSearchError::InvalidGoal { point: query.goal });
            }
            NavmeshQueryResult::NoPath { .. } => return crate::navmesh::search_not_found(0),
            NavmeshQueryResult::Connected { .. } => {}
        }

        if points_equal(query.start, query.goal) {
            return crate::navmesh::search_found(
                PolygonPath::from_points(vec![query.start])
                    .expect("polygon path contains at least one point"),
                1,
            );
        }

        let adapter = PolyanyaMeshAdapter::from_navmesh(navmesh)?;
        let triangle_to_cell = adapter.triangle_to_cell().to_vec();
        let mut mesh = adapter.into_external_mesh()?;
        mesh.bake();

        let Some(path) = mesh.path(to_external_vec2(query.start), to_external_vec2(query.goal))
        else {
            return crate::navmesh::search_not_found(0);
        };

        let visited_nodes = path.polygons().len();

        let mut cell_indices: Vec<usize> = path
            .polygons()
            .iter()
            .map(|&(_, triangle_idx)| triangle_to_cell[triangle_idx as usize])
            .collect();
        cell_indices.dedup();

        let Some(corridor) = crate::navmesh::corridor::NavmeshCorridor::from_cells(
            navmesh,
            query.start,
            query.goal,
            &cell_indices,
        ) else {
            return crate::navmesh::search_not_found(visited_nodes);
        };

        let initial_points = path.path.into_iter().map(from_external_vec2).collect();
        let adapted_points =
            crate::navmesh::funnel::pull_string(navmesh, &corridor, initial_points);

        if adapted_points.len() < 2 || !navmesh.path_is_walkable(&adapted_points) {
            return crate::navmesh::search_not_found(visited_nodes);
        }

        crate::navmesh::search_found(
            PolygonPath::from_points(adapted_points)
                .expect("polygon path contains at least one point"),
            visited_nodes,
        )
    }
}

fn from_external_vec2(point: Vec2) -> Point2 {
    Point2::new(f64::from(point.x), f64::from(point.y))
}

#[cfg(test)]
mod tests {
    use super::Polyanya;
    use crate::{
        NavmeshPathfinder,
        navmesh::{NavmeshFixtureOracle, load_navmesh_fixture_pack},
    };

    #[test]
    fn bend_fixture_stays_exact_and_walkable() {
        let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
        let fixture = pack
            .fixtures
            .iter()
            .find(|fixture| fixture.fixture_id == "starter-l-bend-corner")
            .expect("fixture should exist");

        let result = Polyanya.search(&fixture.navmesh, fixture.query);
        let path = result
            .as_ref()
            .expect("valid navmesh search request")
            .path()
            .expect("polyanya should return a path for the bend fixture");

        assert!(
            fixture.navmesh.path_is_walkable(path.points()),
            "polyanya path should stay inside the navmesh"
        );

        match &fixture.oracle {
            NavmeshFixtureOracle::ExactPath { expected_cost, .. } => {
                let actual_cost = result
                    .as_ref()
                    .expect("valid navmesh search request")
                    .cost()
                    .expect("polyanya should report a path cost");
                assert!(
                    (actual_cost - expected_cost).abs() <= 1e-9,
                    "polyanya should preserve exact bend cost"
                );
            }
            NavmeshFixtureOracle::NoPath => panic!("fixture should be exact"),
        }
    }
}
