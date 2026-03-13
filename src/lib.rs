#![forbid(unsafe_code)]

pub mod algorithms;
pub mod benchmark_capture;
pub mod benchmark_scenario_pack;
pub mod continuous;
pub mod grid;
pub mod navmesh;
pub mod path;
pub mod point;
pub mod polyanya;
pub mod polygonal;
pub mod search;
pub mod shortest_path_map;
pub mod topological_fracture_search;
pub mod visibility_graph;

pub use algorithms::astar::AStar;
pub use algorithms::bfs::Bfs;
pub use algorithms::bidirectional_bfs::BidirectionalBfs;
pub use algorithms::dijkstra::Dijkstra;
pub use algorithms::jump_point_search::JumpPointSearch;
pub use algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
pub use continuous::{PolygonPath, PolygonPathfinder, PolygonSearchResult, PolygonSearchStats};
pub use grid::{Cell, Grid};
pub use navmesh::{
    Navmesh, NavmeshCell, NavmeshFixture, NavmeshFixtureOracle, NavmeshFixturePack, NavmeshPath,
    NavmeshPathfinder, NavmeshPortal, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult,
    NavmeshSearchStats, load_navmesh_fixture_pack,
};
pub use path::Path;
pub use point::Point;
pub use polyanya::Polyanya;
pub use polygonal::{
    NoPathProof, Point2, Polygon, PolygonScene, PolygonSceneFixture, PolygonSceneOracle,
    PolygonScenePack, PolygonSearchRequest, SeparationAxis, WorldBounds, load_polygon_scene_pack,
};
pub use search::{Pathfinder, SearchRequest, SearchResult, SearchStats};
pub use shortest_path_map::{
    ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuildError,
    PolygonShortestPathMapBuilder, PreparedContinuousShortestPathMap,
};
pub use topological_fracture_search::TopologicalFractureSearch;
pub use visibility_graph::VisibilityGraph;
