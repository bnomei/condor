use std::collections::{BTreeMap, BTreeSet};

use glam::Vec2;
use polyanya::{Mesh as ExternalMesh, Trimesh};

use crate::{
    Navmesh, NavmeshPathfinder, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2,
    PolygonPath,
};

const EPSILON: f64 = 1e-9;
const KEY_SCALE: f64 = 1_000_000_000.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Polyanya;

impl NavmeshPathfinder for Polyanya {
    fn name(&self) -> &'static str {
        "polyanya"
    }

    fn search(&self, navmesh: &Navmesh, query: NavmeshQuery) -> NavmeshSearchResult {
        match navmesh.query(query) {
            NavmeshQueryResult::InvalidStart
            | NavmeshQueryResult::InvalidGoal
            | NavmeshQueryResult::NoPath { .. } => return NavmeshSearchResult::not_found(0),
            NavmeshQueryResult::Connected { .. } => {}
        }

        if points_equal(query.start, query.goal) {
            return NavmeshSearchResult::found(PolygonPath::from_points(vec![query.start]), 1);
        }

        let mut mesh = match PolyanyaMeshAdapter::from_navmesh(navmesh)
            .and_then(PolyanyaMeshAdapter::into_external_mesh)
        {
            Ok(mesh) => mesh,
            Err(_) => return NavmeshSearchResult::not_found(0),
        };
        mesh.bake();

        let Some(path) = mesh.path(to_external_vec2(query.start), to_external_vec2(query.goal))
        else {
            return NavmeshSearchResult::not_found(0);
        };

        let visited_nodes = path.polygons().len();
        let mut adapted_points = Vec::with_capacity(path.path.len() + 1);
        adapted_points.push(query.start);
        adapted_points.extend(path.path.into_iter().map(from_external_vec2));
        let adapted_points = tauten_path(navmesh, query, adapted_points);

        if adapted_points.len() < 2 || !navmesh.path_is_walkable(&adapted_points) {
            return NavmeshSearchResult::not_found(visited_nodes);
        }

        NavmeshSearchResult::found(PolygonPath::from_points(adapted_points), visited_nodes)
    }
}

#[derive(Debug)]
struct PolyanyaMeshAdapter {
    vertices: Vec<Vec2>,
    triangles: Vec<[usize; 3]>,
}

impl PolyanyaMeshAdapter {
    fn from_navmesh(navmesh: &Navmesh) -> Result<Self, polyanya::MeshError> {
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        let mut shared_vertex_indices = BTreeMap::new();
        let shared_portal_endpoints = navmesh
            .portals()
            .iter()
            .flat_map(|portal| [point_key(portal.start), point_key(portal.end)])
            .collect::<BTreeSet<_>>();

        for (cell_index, cell) in navmesh.cells().iter().enumerate() {
            let ring = build_cell_boundary_ring(
                navmesh,
                cell_index,
                &normalized_ccw(cell.vertices()),
                &shared_portal_endpoints,
                &mut vertices,
                &mut shared_vertex_indices,
            );
            if ring.len() < 3 {
                continue;
            }

            let centroid_index = push_vertex(&mut vertices, polygon_centroid(cell.vertices()));
            triangles.extend(triangulate_convex_ring(&vertices, centroid_index, &ring));
        }

        Ok(Self {
            vertices,
            triangles,
        })
    }

    fn into_external_mesh(self) -> Result<ExternalMesh, polyanya::MeshError> {
        Trimesh {
            vertices: self.vertices,
            triangles: self.triangles,
        }
        .try_into()
    }
}

fn build_cell_boundary_ring(
    navmesh: &Navmesh,
    cell_index: usize,
    vertices: &[Point2],
    shared_portal_endpoints: &BTreeSet<PointKey>,
    global_vertices: &mut Vec<Vec2>,
    shared_vertex_indices: &mut BTreeMap<PointKey, usize>,
) -> Vec<usize> {
    let mut ring = Vec::new();
    let mut local_vertex_indices = BTreeMap::new();

    for (start, end) in polygon_edges(vertices) {
        let mut edge_points = vec![(0.0, start), (1.0, end)];
        for portal in navmesh.portals_from(cell_index) {
            for endpoint in [portal.start, portal.end] {
                if point_on_segment(endpoint, start, end) {
                    edge_points.push((segment_parameter(endpoint, start, end), endpoint));
                }
            }
        }

        edge_points.sort_by(|left, right| left.0.total_cmp(&right.0));
        edge_points.dedup_by(|left, right| points_equal(left.1, right.1));

        for (position, (_, point)) in edge_points.iter().enumerate() {
            if position + 1 == edge_points.len() {
                continue;
            }

            let key = point_key(*point);
            let index = if shared_portal_endpoints.contains(&key) {
                *shared_vertex_indices
                    .entry(key)
                    .or_insert_with(|| push_vertex(global_vertices, *point))
            } else {
                *local_vertex_indices
                    .entry(key)
                    .or_insert_with(|| push_vertex(global_vertices, *point))
            };
            if ring.last().copied() != Some(index) {
                ring.push(index);
            }
        }
    }

    if ring.first() == ring.last() {
        ring.pop();
    }

    ring
}

fn triangulate_convex_ring(
    vertices: &[Vec2],
    centroid_index: usize,
    ring: &[usize],
) -> Vec<[usize; 3]> {
    let mut triangles = Vec::with_capacity(ring.len());
    for (left, right) in ring
        .iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
        .take(ring.len())
    {
        let area = triangle_area(vertices[centroid_index], vertices[left], vertices[right]);
        if area.abs() <= EPSILON {
            continue;
        }

        if area > 0.0 {
            triangles.push([centroid_index, left, right]);
        } else {
            triangles.push([centroid_index, right, left]);
        }
    }
    triangles
}

fn tauten_path(navmesh: &Navmesh, query: NavmeshQuery, points: Vec<Point2>) -> Vec<Point2> {
    let mut deduped = Vec::with_capacity(points.len() + 1);
    deduped.push(query.start);
    for point in points {
        if deduped
            .last()
            .is_some_and(|last| points_equal(*last, point))
        {
            continue;
        }
        deduped.push(point);
    }
    if deduped
        .last()
        .is_none_or(|last| !points_equal(*last, query.goal))
    {
        deduped.push(query.goal);
    }

    let mut taut = Vec::with_capacity(deduped.len());
    for point in deduped {
        while taut.len() >= 2 && navmesh.segment_is_walkable(taut[taut.len() - 2], point) {
            taut.pop();
        }
        taut.push(point);
    }
    taut
}

fn normalized_ccw(vertices: &[Point2]) -> Vec<Point2> {
    if signed_area(vertices) >= 0.0 {
        vertices.to_vec()
    } else {
        let mut reversed = vertices.to_vec();
        reversed.reverse();
        reversed
    }
}

fn polygon_centroid(vertices: &[Point2]) -> Point2 {
    let (x_sum, y_sum) = vertices.iter().fold((0.0, 0.0), |(x_sum, y_sum), vertex| {
        (x_sum + vertex.x, y_sum + vertex.y)
    });
    let count = vertices.len() as f64;
    Point2::new(x_sum / count, y_sum / count)
}

fn polygon_edges(vertices: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    vertices
        .iter()
        .copied()
        .zip(vertices.iter().copied().cycle().skip(1))
        .take(vertices.len())
}

fn push_vertex(vertices: &mut Vec<Vec2>, point: Point2) -> usize {
    let index = vertices.len();
    vertices.push(to_external_vec2(point));
    index
}

fn segment_parameter(point: Point2, start: Point2, end: Point2) -> f64 {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    if dx.abs() >= dy.abs() && dx.abs() > EPSILON {
        ((point.x - start.x) / dx).clamp(0.0, 1.0)
    } else if dy.abs() > EPSILON {
        ((point.y - start.y) / dy).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn signed_area(vertices: &[Point2]) -> f64 {
    polygon_edges(vertices)
        .map(|(left, right)| (left.x * right.y) - (right.x * left.y))
        .sum::<f64>()
        / 2.0
}

fn triangle_area(a: Vec2, b: Vec2, c: Vec2) -> f64 {
    f64::from(((b.x - a.x) * (c.y - a.y)) - ((b.y - a.y) * (c.x - a.x)))
}

fn point_on_segment(point: Point2, start: Point2, end: Point2) -> bool {
    let cross =
        ((point.y - start.y) * (end.x - start.x)) - ((point.x - start.x) * (end.y - start.y));
    if cross.abs() > EPSILON {
        return false;
    }

    let dot = ((point.x - start.x) * (end.x - start.x)) + ((point.y - start.y) * (end.y - start.y));
    if dot < -EPSILON {
        return false;
    }

    let length_sq =
        ((end.x - start.x) * (end.x - start.x)) + ((end.y - start.y) * (end.y - start.y));
    dot <= length_sq + EPSILON
}

fn points_equal(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

fn point_key(point: Point2) -> PointKey {
    PointKey {
        x: (point.x * KEY_SCALE).round() as i64,
        y: (point.y * KEY_SCALE).round() as i64,
    }
}

fn to_external_vec2(point: Point2) -> Vec2 {
    Vec2::new(point.x as f32, point.y as f32)
}

fn from_external_vec2(point: Vec2) -> Point2 {
    Point2::new(f64::from(point.x), f64::from(point.y))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct PointKey {
    x: i64,
    y: i64,
}

#[cfg(test)]
mod tests {
    use super::Polyanya;
    use crate::{NavmeshFixtureOracle, NavmeshPathfinder, load_navmesh_fixture_pack};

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
            .path
            .as_ref()
            .expect("polyanya should return a path for the bend fixture");

        assert!(
            fixture.navmesh.path_is_walkable(path.points()),
            "polyanya path should stay inside the navmesh"
        );

        match &fixture.oracle {
            NavmeshFixtureOracle::ExactPath { expected_cost, .. } => {
                let actual_cost = result
                    .stats
                    .path_cost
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
