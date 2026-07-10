//! Convex-cell navmesh model, walkability queries, and dynamic availability.
//!
//! A [`Navmesh`] is the authoritative geometry graph. [`PreparedNavmesh`] snapshots
//! (see [`prepared`]) precompute adjacency for repeated search. [`DynamicNavmeshState`]
//! layers cell/portal enable flags on the base mesh; each update marks prepared data
//! stale until a caller rebuilds from a fresh [`DynamicNavmeshState::materialize`] snapshot.
//!
//! Submodules: [`adapter`] (Polyanya mesh conversion), [`corridor`] (portal chains),
//! [`funnel`] (string pulling), [`prepared`] (preprocess/query contracts).

use std::{
    borrow::Borrow,
    collections::{BTreeMap, BTreeSet, VecDeque},
    error::Error,
    fmt,
};

use serde::Deserialize;

pub mod adapter;
pub mod corridor;
pub mod funnel;
pub mod prepared;

pub use prepared::{
    PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder, StaticPreparedNavmesh,
    StaticPreparedNavmeshBuilder,
};

use crate::{
    ArtifactDataError, ArtifactLoadError, continuous::PolygonPath, polygonal::Point2,
    search::SearchOutcome,
};

/// Static navmesh cell or portal validation failure.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum NavmeshValidationError {
    #[error("navmesh cell id must not be empty")]
    EmptyCellId,
    #[error("navmesh cell '{cell_id}' needs at least three vertices (found {actual})")]
    TooFewCellVertices { cell_id: String, actual: usize },
    #[error("navmesh cell '{cell_id}' must have non-zero area")]
    DegenerateCell { cell_id: String },
    #[error("navmesh cell '{cell_id}' must be convex")]
    NonConvexCell { cell_id: String },
    #[error("duplicate navmesh cell id '{cell_id}'")]
    DuplicateCellId { cell_id: String },
    #[error("navmesh portal {portal_index} references missing cell {cell_index}")]
    MissingPortalCell {
        portal_index: usize,
        cell_index: usize,
    },
    #[error("navmesh portal {portal_index} must connect two different cells")]
    SelfPortal { portal_index: usize },
    #[error("navmesh portal {portal_index} endpoints must span a non-zero segment")]
    DegeneratePortal { portal_index: usize },
    #[error("navmesh portal {portal_index} is not on the boundary of cell '{cell_id}'")]
    PortalOutsideCellBoundary {
        portal_index: usize,
        cell_id: String,
    },
}

/// Failure while applying or materializing dynamic navmesh availability.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DynamicNavmeshError {
    #[error("dynamic navmesh base must contain at least one cell")]
    EmptyBase,
    #[error(transparent)]
    InvalidNavmesh(#[from] NavmeshValidationError),
    #[error("dynamic navmesh update references missing cell '{cell_id}'")]
    MissingCell { cell_id: String },
    #[error(
        "dynamic navmesh update references missing portal '{left_cell_id}'<->'{right_cell_id}'"
    )]
    MissingPortal {
        left_cell_id: String,
        right_cell_id: String,
    },
    #[error("failed to rebuild prepared navmesh: {source}")]
    PreparedRebuild {
        #[source]
        source: PreparedNavmeshBuildError,
    },
}

const MANIFEST: &str = include_str!("../../fixtures/navmesh_pack_v0.toml");
const DYNAMIC_UPDATE_MANIFEST: &str =
    include_str!("../../fixtures/dynamic_navmesh_update_pack_v0.toml");
const EPSILON: f64 = 1e-9;
const ENDPOINT_PROBE_PARAMETER: f64 = 1e-6;

/// One convex walkable polygon in a navmesh, keyed by stable `cell_id`.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshCell {
    cell_id: String,
    vertices: Vec<Point2>,
}

impl NavmeshCell {
    #[must_use]
    pub fn new(cell_id: impl Into<String>, vertices: Vec<Point2>) -> Self {
        Self {
            cell_id: cell_id.into(),
            vertices,
        }
    }

    #[must_use]
    pub fn cell_id(&self) -> &str {
        &self.cell_id
    }

    #[must_use]
    pub fn vertices(&self) -> &[Point2] {
        &self.vertices
    }

    ///
    /// # Errors
    ///
    /// Returns [`NavmeshValidationError`] when the cell id or polygon geometry
    /// violates the navmesh contract.
    pub fn validate(&self) -> Result<(), NavmeshValidationError> {
        if self.cell_id.trim().is_empty() {
            return Err(NavmeshValidationError::EmptyCellId);
        }

        if self.vertices.len() < 3 {
            return Err(NavmeshValidationError::TooFewCellVertices {
                cell_id: self.cell_id.clone(),
                actual: self.vertices.len(),
            });
        }

        if is_degenerate_polygon(&self.vertices) {
            return Err(NavmeshValidationError::DegenerateCell {
                cell_id: self.cell_id.clone(),
            });
        }

        if !is_convex_polygon(&self.vertices) {
            return Err(NavmeshValidationError::NonConvexCell {
                cell_id: self.cell_id.clone(),
            });
        }

        Ok(())
    }

    #[must_use]
    pub fn contains_point_inclusive(&self, point: Point2) -> bool {
        if polygon_edges(&self.vertices).any(|(start, end)| point_on_segment(point, start, end)) {
            return true;
        }

        let mut reference_sign = 0.0_f64;
        for (start, end) in polygon_edges(&self.vertices) {
            let sign = orientation(start, end, point);
            if sign.abs() <= EPSILON {
                continue;
            }

            if reference_sign.abs() <= EPSILON {
                reference_sign = sign;
                continue;
            }

            if sign.signum() != reference_sign.signum() {
                return false;
            }
        }

        true
    }

    #[must_use]
    pub fn has_boundary_segment(&self, start: Point2, end: Point2) -> bool {
        polygon_edges(&self.vertices).any(|(edge_start, edge_end)| {
            point_on_segment(start, edge_start, edge_end)
                && point_on_segment(end, edge_start, edge_end)
        })
    }
}

/// Directed adjacency segment between two cells; endpoints must lie on both boundaries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavmeshPortal {
    pub left_cell: usize,
    pub right_cell: usize,
    pub start: Point2,
    pub end: Point2,
}

/// Validated graph of convex cells and portal segments for connectivity and walkability.
#[derive(Debug, Clone, PartialEq)]
pub struct Navmesh {
    cells: Vec<NavmeshCell>,
    portals: Vec<NavmeshPortal>,
}

impl Navmesh {
    #[must_use]
    pub fn new(cells: Vec<NavmeshCell>, portals: Vec<NavmeshPortal>) -> Self {
        Self { cells, portals }
    }

    #[must_use]
    pub fn cells(&self) -> &[NavmeshCell] {
        &self.cells
    }

    #[must_use]
    pub fn portals(&self) -> &[NavmeshPortal] {
        &self.portals
    }

    ///
    /// # Errors
    ///
    /// Returns [`NavmeshValidationError`] when a cell is invalid, cell ids are
    /// duplicated, or a portal violates its endpoint contract.
    pub fn validate(&self) -> Result<(), NavmeshValidationError> {
        let mut cell_ids = BTreeMap::new();
        for (index, cell) in self.cells.iter().enumerate() {
            cell.validate()?;
            if cell_ids.insert(cell.cell_id(), index).is_some() {
                return Err(NavmeshValidationError::DuplicateCellId {
                    cell_id: cell.cell_id().to_owned(),
                });
            }
        }

        for (portal_index, portal) in self.portals.iter().enumerate() {
            if portal.left_cell >= self.cells.len() || portal.right_cell >= self.cells.len() {
                let cell_index = if portal.left_cell >= self.cells.len() {
                    portal.left_cell
                } else {
                    portal.right_cell
                };
                return Err(NavmeshValidationError::MissingPortalCell {
                    portal_index,
                    cell_index,
                });
            }
            if portal.left_cell == portal.right_cell {
                return Err(NavmeshValidationError::SelfPortal { portal_index });
            }
            if points_equal(portal.start, portal.end) {
                return Err(NavmeshValidationError::DegeneratePortal { portal_index });
            }

            let left = &self.cells[portal.left_cell];
            let right = &self.cells[portal.right_cell];
            if !left.has_boundary_segment(portal.start, portal.end) {
                return Err(NavmeshValidationError::PortalOutsideCellBoundary {
                    portal_index,
                    cell_id: left.cell_id().to_owned(),
                });
            }
            if !right.has_boundary_segment(portal.start, portal.end) {
                return Err(NavmeshValidationError::PortalOutsideCellBoundary {
                    portal_index,
                    cell_id: right.cell_id().to_owned(),
                });
            }
        }

        Ok(())
    }

    #[must_use]
    pub fn locate_point(&self, point: Point2) -> Option<usize> {
        self.locate_cells(point).into_iter().next()
    }

    #[must_use]
    pub fn locate_cells(&self, point: Point2) -> Vec<usize> {
        self.cells
            .iter()
            .enumerate()
            .filter_map(|(index, cell)| cell.contains_point_inclusive(point).then_some(index))
            .collect()
    }

    #[must_use]
    pub fn neighbors(&self, cell_index: usize) -> Vec<usize> {
        self.portals
            .iter()
            .filter_map(|portal| {
                if portal.left_cell == cell_index {
                    Some(portal.right_cell)
                } else if portal.right_cell == cell_index {
                    Some(portal.left_cell)
                } else {
                    None
                }
            })
            .collect()
    }

    #[must_use]
    pub fn portals_from(&self, cell_index: usize) -> Vec<&NavmeshPortal> {
        self.portals
            .iter()
            .filter(|portal| portal.left_cell == cell_index || portal.right_cell == cell_index)
            .collect()
    }

    #[must_use]
    pub fn query(&self, query: NavmeshQuery) -> NavmeshQueryResult {
        // First located cell wins when start/goal overlap multiple polygons.
        let start_cells = self.locate_cells(query.start);
        let Some(&start_cell) = start_cells.first() else {
            return NavmeshQueryResult::InvalidStart;
        };
        let goal_cells = self.locate_cells(query.goal);
        let Some(&goal_cell) = goal_cells.first() else {
            return NavmeshQueryResult::InvalidGoal;
        };

        if let Some((start_cell, goal_cell)) = self.connected_cell_pair(&start_cells, &goal_cells) {
            NavmeshQueryResult::Connected {
                start_cell,
                goal_cell,
            }
        } else {
            NavmeshQueryResult::NoPath {
                start_cell,
                goal_cell,
            }
        }
    }

    fn connected_cell_pair(
        &self,
        start_cells: &[usize],
        goal_cells: &[usize],
    ) -> Option<(usize, usize)> {
        let goal_set: BTreeSet<usize> = goal_cells.iter().copied().collect();
        let mut seen = vec![false; self.cells.len()];
        let mut frontier = VecDeque::new();

        for &start_cell in start_cells {
            if start_cell >= seen.len() || seen[start_cell] {
                continue;
            }
            if goal_set.contains(&start_cell) {
                return Some((start_cell, start_cell));
            }
            seen[start_cell] = true;
            frontier.push_back((start_cell, start_cell));
        }

        while let Some((cell_index, source_start_cell)) = frontier.pop_front() {
            for neighbor in self.neighbors(cell_index) {
                if neighbor >= seen.len() || seen[neighbor] {
                    continue;
                }
                if goal_set.contains(&neighbor) {
                    return Some((source_start_cell, neighbor));
                }
                seen[neighbor] = true;
                frontier.push_back((neighbor, source_start_cell));
            }
        }

        None
    }

    #[must_use]
    pub fn is_walkable(&self, point: Point2) -> bool {
        !self.locate_cells(point).is_empty()
    }

    #[must_use]
    pub fn segment_is_walkable(&self, start: Point2, end: Point2) -> bool {
        if !self.is_walkable(start) || !self.is_walkable(end) {
            return false;
        }

        let mut parameters = vec![0.0, 1.0];
        for cell in &self.cells {
            for (edge_start, edge_end) in polygon_edges(cell.vertices()) {
                parameters.extend(segment_intersection_parameters(
                    start, end, edge_start, edge_end,
                ));
            }
        }

        sort_and_dedup_parameters(&mut parameters);

        for parameter in &parameters {
            let point = interpolate_segment(start, end, *parameter);
            if !self.is_walkable(point) {
                return false;
            }
        }

        let mut interval_cells = Vec::new();
        for interval in parameters.windows(2) {
            let start_parameter = interval[0];
            let end_parameter = interval[1];
            if end_parameter - start_parameter <= EPSILON {
                continue;
            }

            let midpoint = interpolate_segment(start, end, (start_parameter + end_parameter) / 2.0);
            let cells = self.locate_cells(midpoint);
            if cells.is_empty() {
                return false;
            }
            interval_cells.push(cells);
        }

        for (index, boundary_parameter) in parameters
            .iter()
            .copied()
            .enumerate()
            .skip(1)
            .take(interval_cells.len().saturating_sub(1))
        {
            let left_cells = &interval_cells[index - 1];
            let right_cells = &interval_cells[index];
            if shares_any_cell(left_cells, right_cells) {
                continue;
            }

            let boundary_point = interpolate_segment(start, end, boundary_parameter);
            if !self.portal_transition_allowed(left_cells, right_cells, boundary_point) {
                return false;
            }
        }

        true
    }

    #[must_use]
    pub fn path_is_walkable(&self, path: &[Point2]) -> bool {
        match path {
            [] => return false,
            [point] => return self.locate_point(*point).is_some(),
            _ => {}
        }

        for pair in path.windows(2) {
            if !self.segment_is_walkable(pair[0], pair[1]) {
                return false;
            }
        }

        for index in 1..(path.len() - 1) {
            let incoming_cells = self.endpoint_probe_cells(path[index - 1], path[index], true);
            let outgoing_cells = self.endpoint_probe_cells(path[index], path[index + 1], false);
            if shares_any_cell(&incoming_cells, &outgoing_cells) {
                continue;
            }

            if !self.portal_transition_allowed(&incoming_cells, &outgoing_cells, path[index]) {
                return false;
            }
        }

        true
    }

    fn endpoint_probe_cells(&self, start: Point2, end: Point2, near_end: bool) -> Vec<usize> {
        let parameter = if near_end {
            1.0 - ENDPOINT_PROBE_PARAMETER
        } else {
            ENDPOINT_PROBE_PARAMETER
        };
        self.locate_cells(interpolate_segment(start, end, parameter))
    }

    fn portal_transition_allowed(
        &self,
        left_cells: &[usize],
        right_cells: &[usize],
        boundary_point: Point2,
    ) -> bool {
        self.portals.iter().any(|portal| {
            let connects_left_to_right =
                left_cells.contains(&portal.left_cell) && right_cells.contains(&portal.right_cell);
            let connects_right_to_left =
                left_cells.contains(&portal.right_cell) && right_cells.contains(&portal.left_cell);

            (connects_left_to_right || connects_right_to_left)
                && point_on_segment(boundary_point, portal.start, portal.end)
        })
    }
}

/// Start/goal point pair for navmesh connectivity queries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavmeshQuery {
    pub start: Point2,
    pub goal: Point2,
}

impl NavmeshQuery {
    #[must_use]
    pub const fn new(start: Point2, goal: Point2) -> Self {
        Self { start, goal }
    }
}

/// Connectivity outcome for a start/goal pair on a navmesh (no geometric path).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavmeshQueryResult {
    Connected { start_cell: usize, goal_cell: usize },
    NoPath { start_cell: usize, goal_cell: usize },
    InvalidStart,
    InvalidGoal,
}

impl NavmeshQueryResult {
    #[must_use]
    pub fn is_connected(self) -> bool {
        matches!(self, Self::Connected { .. })
    }
}

/// Geometric navmesh route; same polyline shape as polygonal search paths.
pub type NavmeshPath = PolygonPath;

/// Work counters for a navmesh route search (typically expanded cells).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NavmeshSearchStats {
    pub visited_nodes: usize,
}

/// Request rejected before navmesh search: start or goal not in any cell.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NavmeshSearchError {
    InvalidStart { point: Point2 },
    InvalidGoal { point: Point2 },
}

impl fmt::Display for NavmeshSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid navmesh start: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid navmesh goal: {point:?}"),
        }
    }
}

impl Error for NavmeshSearchError {}

/// Navmesh route return type: validation error, or found/no-path with stats.
pub type NavmeshSearchResult =
    Result<SearchOutcome<NavmeshPath, NavmeshSearchStats>, NavmeshSearchError>;

pub(crate) const fn search_found(path: NavmeshPath, visited_nodes: usize) -> NavmeshSearchResult {
    Ok(SearchOutcome::found(
        path,
        NavmeshSearchStats { visited_nodes },
    ))
}

pub(crate) const fn search_not_found(visited_nodes: usize) -> NavmeshSearchResult {
    Ok(SearchOutcome::no_path(NavmeshSearchStats { visited_nodes }))
}

impl SearchOutcome<NavmeshPath, NavmeshSearchStats> {
    #[must_use]
    pub const fn visited_nodes(&self) -> usize {
        self.stats().visited_nodes
    }

    #[must_use]
    pub fn cost(&self) -> Option<f64> {
        self.path().map(PolygonPath::cost)
    }
}

/// Canonical undirected portal identity for dynamic enable/disable updates.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DynamicNavmeshPortalKey {
    left_cell_id: String,
    right_cell_id: String,
}

impl DynamicNavmeshPortalKey {
    #[must_use]
    pub fn new(left_cell_id: impl Into<String>, right_cell_id: impl Into<String>) -> Self {
        let left_cell_id = left_cell_id.into();
        let right_cell_id = right_cell_id.into();
        if left_cell_id <= right_cell_id {
            Self {
                left_cell_id,
                right_cell_id,
            }
        } else {
            Self {
                left_cell_id: right_cell_id,
                right_cell_id: left_cell_id,
            }
        }
    }

    #[must_use]
    pub fn left_cell_id(&self) -> &str {
        &self.left_cell_id
    }

    #[must_use]
    pub fn right_cell_id(&self) -> &str {
        &self.right_cell_id
    }
}

/// Single availability mutation applied to a [`DynamicNavmeshState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DynamicNavmeshUpdate {
    SetCellEnabled {
        cell_id: String,
        enabled: bool,
    },
    SetPortalEnabled {
        left_cell_id: String,
        right_cell_id: String,
        enabled: bool,
    },
}

impl DynamicNavmeshUpdate {
    #[must_use]
    pub fn set_cell_enabled(cell_id: impl Into<String>, enabled: bool) -> Self {
        Self::SetCellEnabled {
            cell_id: cell_id.into(),
            enabled,
        }
    }

    #[must_use]
    pub fn set_portal_enabled(
        left_cell_id: impl Into<String>,
        right_cell_id: impl Into<String>,
        enabled: bool,
    ) -> Self {
        Self::SetPortalEnabled {
            left_cell_id: left_cell_id.into(),
            right_cell_id: right_cell_id.into(),
            enabled,
        }
    }
}

/// Mutable availability overlay on a validated base [`Navmesh`].
///
/// `apply_update` sets [`Self::prepared_stale`]; callers must rebuild prepared
/// search structures from [`Self::materialize`] after changes. Staleness clears
/// only when a prepared snapshot is rebuilt (for example via
/// [`DynamicPreparedNavmeshQuery::run`]).
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNavmeshState {
    base: Navmesh,
    disabled_cells: BTreeSet<String>,
    disabled_portals: BTreeSet<DynamicNavmeshPortalKey>,
    prepared_stale: bool,
}

impl DynamicNavmeshState {
    ///
    /// # Errors
    ///
    /// Returns [`DynamicNavmeshError`] when the base is empty or invalid.
    pub fn new(base: Navmesh) -> Result<Self, DynamicNavmeshError> {
        if base.cells().is_empty() {
            return Err(DynamicNavmeshError::EmptyBase);
        }
        base.validate()?;
        Ok(Self {
            base,
            disabled_cells: BTreeSet::new(),
            disabled_portals: BTreeSet::new(),
            prepared_stale: false,
        })
    }

    pub fn with_disabled_availability(
        base: Navmesh,
        disabled_cells: impl IntoIterator<Item = String>,
        disabled_portals: impl IntoIterator<Item = DynamicNavmeshPortalKey>,
    ) -> Result<Self, DynamicNavmeshError> {
        let mut state = Self::new(base)?;
        for cell_id in disabled_cells {
            state.ensure_cell_exists(&cell_id)?;
            state.disabled_cells.insert(cell_id);
        }
        for portal in disabled_portals {
            state.ensure_portal_exists(&portal)?;
            state.disabled_portals.insert(portal);
        }
        Ok(state)
    }

    #[must_use]
    pub fn base(&self) -> &Navmesh {
        &self.base
    }

    #[must_use]
    pub fn disabled_cells(&self) -> &BTreeSet<String> {
        &self.disabled_cells
    }

    #[must_use]
    pub fn disabled_portals(&self) -> &BTreeSet<DynamicNavmeshPortalKey> {
        &self.disabled_portals
    }

    #[must_use]
    pub fn prepared_stale(&self) -> bool {
        self.prepared_stale
    }

    fn mark_prepared_rebuilt(&mut self) {
        self.prepared_stale = false;
    }

    ///
    /// # Errors
    ///
    /// Returns [`DynamicNavmeshError`] when an update references an unknown cell
    /// or portal.
    pub fn apply_update(
        &mut self,
        update: &DynamicNavmeshUpdate,
    ) -> Result<(), DynamicNavmeshError> {
        match update {
            DynamicNavmeshUpdate::SetCellEnabled { cell_id, enabled } => {
                self.ensure_cell_exists(cell_id)?;
                if *enabled {
                    self.disabled_cells.remove(cell_id);
                } else {
                    self.disabled_cells.insert(cell_id.clone());
                }
            }
            DynamicNavmeshUpdate::SetPortalEnabled {
                left_cell_id,
                right_cell_id,
                enabled,
            } => {
                let portal = DynamicNavmeshPortalKey::new(left_cell_id, right_cell_id);
                self.ensure_portal_exists(&portal)?;
                if *enabled {
                    self.disabled_portals.remove(&portal);
                } else {
                    self.disabled_portals.insert(portal);
                }
            }
        }

        self.prepared_stale = true;
        Ok(())
    }

    ///
    /// # Errors
    ///
    /// Returns [`DynamicNavmeshError`] if the enabled subset does not form a
    /// valid navmesh.
    pub fn materialize(&self) -> Result<Navmesh, DynamicNavmeshError> {
        let mut source_to_materialized = BTreeMap::new();
        let mut cells = Vec::new();
        for (source_index, cell) in self.base.cells().iter().enumerate() {
            if self.disabled_cells.contains(cell.cell_id()) {
                continue;
            }

            let materialized_index = cells.len();
            source_to_materialized.insert(source_index, materialized_index);
            cells.push(cell.clone());
        }

        let portals = self
            .base
            .portals()
            .iter()
            .filter_map(|portal| {
                let left = &self.base.cells()[portal.left_cell];
                let right = &self.base.cells()[portal.right_cell];
                let portal_key = DynamicNavmeshPortalKey::new(left.cell_id(), right.cell_id());
                let left_cell = *source_to_materialized.get(&portal.left_cell)?;
                let right_cell = *source_to_materialized.get(&portal.right_cell)?;
                (!self.disabled_portals.contains(&portal_key)).then_some(NavmeshPortal {
                    left_cell,
                    right_cell,
                    start: portal.start,
                    end: portal.end,
                })
            })
            .collect::<Vec<_>>();

        let navmesh = Navmesh::new(cells, portals);
        navmesh.validate()?;
        Ok(navmesh)
    }

    fn ensure_cell_exists(&self, cell_id: &str) -> Result<(), DynamicNavmeshError> {
        if self
            .base
            .cells()
            .iter()
            .any(|cell| cell.cell_id() == cell_id)
        {
            Ok(())
        } else {
            Err(DynamicNavmeshError::MissingCell {
                cell_id: cell_id.to_owned(),
            })
        }
    }

    fn ensure_portal_exists(
        &self,
        portal: &DynamicNavmeshPortalKey,
    ) -> Result<(), DynamicNavmeshError> {
        if self.base.portals().iter().any(|candidate| {
            let left = &self.base.cells()[candidate.left_cell];
            let right = &self.base.cells()[candidate.right_cell];
            DynamicNavmeshPortalKey::new(left.cell_id(), right.cell_id()) == *portal
        }) {
            Ok(())
        } else {
            Err(DynamicNavmeshError::MissingPortal {
                left_cell_id: portal.left_cell_id().to_owned(),
                right_cell_id: portal.right_cell_id().to_owned(),
            })
        }
    }
}

/// How a dynamic prepared query restored a fresh prepared snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicPreparedNavmeshRebuildStatus {
    RebuiltFromMaterializedSnapshot,
}

impl DynamicPreparedNavmeshRebuildStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RebuiltFromMaterializedSnapshot => "rebuilt-from-materialized-snapshot",
        }
    }
}

/// Staleness and rebuild bookkeeping from one dynamic prepared query run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicPreparedNavmeshQueryMetadata {
    pub builder_name: &'static str,
    pub applied_update_count: usize,
    pub prepared_stale_before_updates: bool,
    pub prepared_stale_after_updates: bool,
    pub prepared_stale_after_rebuild: bool,
    pub materialized_cell_count: usize,
    pub materialized_portal_count: usize,
    pub rebuild_status: DynamicPreparedNavmeshRebuildStatus,
}

/// Materialized navmesh, rebuilt prepared map, and before/after query outcomes.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicPreparedNavmeshQueryResult<M> {
    pub materialized_navmesh: Navmesh,
    pub prepared_navmesh: M,
    pub raw_result: NavmeshQueryResult,
    pub rebuilt_prepared_result: NavmeshQueryResult,
    pub metadata: DynamicPreparedNavmeshQueryMetadata,
}

/// Applies dynamic updates, materializes, and rebuilds a prepared navmesh snapshot.
#[derive(Debug, Clone, Copy, Default)]
pub struct DynamicPreparedNavmeshQuery;

impl DynamicPreparedNavmeshQuery {
    pub fn run<B, U>(
        state: &mut DynamicNavmeshState,
        updates: impl IntoIterator<Item = U>,
        query: NavmeshQuery,
        builder: &B,
    ) -> Result<DynamicPreparedNavmeshQueryResult<B::Map>, DynamicNavmeshError>
    where
        B: PreparedNavmeshBuilder,
        U: Borrow<DynamicNavmeshUpdate>,
    {
        let prepared_stale_before_updates = state.prepared_stale();
        let mut applied_update_count = 0;
        for update in updates {
            state.apply_update(update.borrow())?;
            applied_update_count += 1;
        }
        let prepared_stale_after_updates = state.prepared_stale();

        let materialized_navmesh = state.materialize()?;
        let raw_result = materialized_navmesh.query(query);
        let prepared_navmesh = builder
            .preprocess(&materialized_navmesh)
            .map_err(|source| DynamicNavmeshError::PreparedRebuild { source })?;
        let rebuilt_prepared_result = prepared_navmesh.query(query);
        state.mark_prepared_rebuilt();

        let metadata = DynamicPreparedNavmeshQueryMetadata {
            builder_name: builder.name(),
            applied_update_count,
            prepared_stale_before_updates,
            prepared_stale_after_updates,
            prepared_stale_after_rebuild: state.prepared_stale(),
            materialized_cell_count: materialized_navmesh.cells().len(),
            materialized_portal_count: materialized_navmesh.portals().len(),
            rebuild_status: DynamicPreparedNavmeshRebuildStatus::RebuiltFromMaterializedSnapshot,
        };

        Ok(DynamicPreparedNavmeshQueryResult {
            materialized_navmesh,
            prepared_navmesh,
            raw_result,
            rebuilt_prepared_result,
            metadata,
        })
    }
}

/// Expected connectivity kind for dynamic navmesh fixture steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicNavmeshQueryOutcomeKind {
    Connected,
    NoPath,
    InvalidStart,
    InvalidGoal,
}

/// Fixture expectation for a dynamic navmesh connectivity query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicNavmeshQueryExpectation {
    pub kind: DynamicNavmeshQueryOutcomeKind,
    pub start_cell_id: Option<String>,
    pub goal_cell_id: Option<String>,
}

impl DynamicNavmeshQueryExpectation {
    #[must_use]
    pub fn invalid_start() -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::InvalidStart,
            start_cell_id: None,
            goal_cell_id: None,
        }
    }

    #[must_use]
    pub fn invalid_goal() -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::InvalidGoal,
            start_cell_id: None,
            goal_cell_id: None,
        }
    }

    #[must_use]
    pub fn connected(start_cell_id: impl Into<String>, goal_cell_id: impl Into<String>) -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::Connected,
            start_cell_id: Some(start_cell_id.into()),
            goal_cell_id: Some(goal_cell_id.into()),
        }
    }

    #[must_use]
    pub fn no_path(start_cell_id: impl Into<String>, goal_cell_id: impl Into<String>) -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::NoPath,
            start_cell_id: Some(start_cell_id.into()),
            goal_cell_id: Some(goal_cell_id.into()),
        }
    }

    #[must_use]
    pub fn from_result(navmesh: &Navmesh, result: NavmeshQueryResult) -> Self {
        match result {
            NavmeshQueryResult::Connected {
                start_cell,
                goal_cell,
            } => Self::connected(
                navmesh.cells()[start_cell].cell_id(),
                navmesh.cells()[goal_cell].cell_id(),
            ),
            NavmeshQueryResult::NoPath {
                start_cell,
                goal_cell,
            } => Self::no_path(
                navmesh.cells()[start_cell].cell_id(),
                navmesh.cells()[goal_cell].cell_id(),
            ),
            NavmeshQueryResult::InvalidStart => Self::invalid_start(),
            NavmeshQueryResult::InvalidGoal => Self::invalid_goal(),
        }
    }
}

/// One dynamic availability update plus expected raw and rebuilt query outcomes.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNavmeshUpdateStep {
    pub step_id: String,
    pub update: DynamicNavmeshUpdate,
    pub expected_raw_result: DynamicNavmeshQueryExpectation,
    pub expected_rebuilt_prepared_result: DynamicNavmeshQueryExpectation,
}

/// Dynamic navmesh scenario: base mesh, query, initial disables, and update steps.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNavmeshUpdateTrace {
    pub trace_id: String,
    pub family: String,
    pub navmesh: Navmesh,
    pub query: NavmeshQuery,
    pub initial_disabled_cells: Vec<String>,
    pub initial_disabled_portals: Vec<DynamicNavmeshPortalKey>,
    pub steps: Vec<DynamicNavmeshUpdateStep>,
}

impl DynamicNavmeshUpdateTrace {
    /// Builds the initial dynamic state with fixture-disabled cells and portals.
    ///
    /// # Errors
    ///
    /// Returns [`DynamicNavmeshError`] when the fixture's base navmesh or initial
    /// disabled availability is invalid.
    pub fn initial_state(&self) -> Result<DynamicNavmeshState, DynamicNavmeshError> {
        DynamicNavmeshState::with_disabled_availability(
            self.navmesh.clone(),
            self.initial_disabled_cells.clone(),
            self.initial_disabled_portals.clone(),
        )
    }
}

/// Pack of dynamic navmesh update traces for harness and correctness tests.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNavmeshUpdateTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<DynamicNavmeshUpdateTrace>,
}

/// Online navmesh route search over a validated [`Navmesh`] snapshot.
pub trait NavmeshPathfinder {
    fn name(&self) -> &'static str;

    fn search(&self, navmesh: &Navmesh, query: NavmeshQuery) -> NavmeshSearchResult;
}

/// Correctness oracle for a navmesh fixture (exact path witness or no-path).
#[derive(Debug, Clone, PartialEq)]
pub enum NavmeshFixtureOracle {
    ExactPath {
        expected_cost: f64,
        witness_path: Vec<Point2>,
    },
    NoPath,
}

/// Single exact-navmesh correctness fixture with query and oracle.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshFixture {
    pub fixture_id: String,
    pub family: String,
    pub navmesh: Navmesh,
    pub query: NavmeshQuery,
    pub oracle: NavmeshFixtureOracle,
}

/// Embedded pack of exact navmesh correctness fixtures.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshFixturePack {
    pub pack_id: String,
    pub format_version: u32,
    pub fixtures: Vec<NavmeshFixture>,
}

/// Named navmesh scenarios for benchmark capture (no oracle required).
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshBenchmarkPack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenarios: Vec<NavmeshBenchmarkScenario>,
}

/// One benchmark scenario: mesh, query, and reporting identity fields.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshBenchmarkScenario {
    pub benchmark_path: String,
    pub scenario_id: String,
    pub family: String,
    pub slice: String,
    pub benchmark_reason: String,
    pub navmesh: Navmesh,
    pub query: NavmeshQuery,
}

impl NavmeshBenchmarkScenario {
    #[must_use]
    pub fn benchmark_id(&self, algorithm: &str) -> String {
        format!("{algorithm}/{}", self.benchmark_path)
    }
}

/// Loads the embedded exact navmesh correctness fixture pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when decoding or materialization fails.
pub fn load_navmesh_fixture_pack() -> Result<NavmeshFixturePack, ArtifactLoadError> {
    load_navmesh_fixture_pack_from_str(MANIFEST).map_err(ArtifactLoadError::navmesh)
}

/// Loads the embedded navmesh benchmark scenario pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when decoding or materialization fails.
pub fn load_navmesh_benchmark_pack() -> Result<NavmeshBenchmarkPack, ArtifactLoadError> {
    load_navmesh_benchmark_pack_from_str(include_str!(
        "../../fixtures/navmesh_benchmark_pack_v0.toml"
    ))
    .map_err(ArtifactLoadError::navmesh)
}

/// Loads the practical/productization navmesh fixture pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when decoding or materialization fails.
pub fn load_practical_navmesh_fixture_pack() -> Result<NavmeshFixturePack, ArtifactLoadError> {
    load_navmesh_fixture_pack_from_str(include_str!(
        "../../fixtures/practical_navmesh_pack_v0.toml"
    ))
    .map_err(ArtifactLoadError::navmesh)
}

/// Loads the embedded dynamic navmesh update trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when decoding or materialization fails.
pub fn load_dynamic_navmesh_update_trace_pack()
-> Result<DynamicNavmeshUpdateTracePack, ArtifactLoadError> {
    load_dynamic_navmesh_update_trace_pack_from_str(DYNAMIC_UPDATE_MANIFEST)
        .map_err(ArtifactLoadError::navmesh)
}

fn load_navmesh_fixture_pack_from_str(
    manifest: &str,
) -> Result<NavmeshFixturePack, ArtifactDataError> {
    let pack: NavmeshFixturePackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::UnsupportedVersion,
            format!("navmesh fixture-pack version {}", pack.format_version),
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::EmptyIdentifier,
            "navmesh fixture-pack id",
        ));
    }

    let fixtures = pack
        .fixtures
        .into_iter()
        .map(build_fixture)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NavmeshFixturePack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        fixtures,
    })
}

fn load_navmesh_benchmark_pack_from_str(
    manifest: &str,
) -> Result<NavmeshBenchmarkPack, ArtifactDataError> {
    let pack: NavmeshBenchmarkPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::UnsupportedVersion,
            format!("navmesh benchmark-pack version {}", pack.format_version),
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::EmptyIdentifier,
            "navmesh benchmark-pack id",
        ));
    }

    let scenarios = pack
        .scenarios
        .into_iter()
        .map(build_benchmark_scenario)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NavmeshBenchmarkPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenarios,
    })
}

#[derive(Debug, Deserialize)]
struct NavmeshFixturePackManifest {
    pack_id: String,
    format_version: u32,
    fixtures: Vec<NavmeshFixtureSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshBenchmarkPackManifest {
    pack_id: String,
    format_version: u32,
    scenarios: Vec<NavmeshBenchmarkScenarioSpec>,
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshUpdateTracePackManifest {
    pack_id: String,
    format_version: u32,
    traces: Vec<DynamicNavmeshUpdateTraceSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshFixtureSpec {
    fixture_id: String,
    family: String,
    start: [f64; 2],
    goal: [f64; 2],
    oracle_kind: String,
    expected_cost: Option<f64>,
    witness_path: Option<Vec<[f64; 2]>>,
    cells: Vec<NavmeshCellSpec>,
    #[serde(default)]
    portals: Vec<NavmeshPortalSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshBenchmarkScenarioSpec {
    scenario_id: String,
    family: String,
    slice: String,
    benchmark_reason: String,
    start: [f64; 2],
    goal: [f64; 2],
    cells: Vec<NavmeshCellSpec>,
    #[serde(default)]
    portals: Vec<NavmeshPortalSpec>,
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshUpdateTraceSpec {
    trace_id: String,
    family: String,
    start: [f64; 2],
    goal: [f64; 2],
    #[serde(default)]
    initial_disabled_cells: Vec<String>,
    #[serde(default)]
    initial_disabled_portals: Vec<DynamicNavmeshPortalSpec>,
    cells: Vec<NavmeshCellSpec>,
    #[serde(default)]
    portals: Vec<NavmeshPortalSpec>,
    steps: Vec<DynamicNavmeshUpdateStepSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshCellSpec {
    cell_id: String,
    vertices: Vec<[f64; 2]>,
}

#[derive(Debug, Deserialize)]
struct NavmeshPortalSpec {
    left: String,
    right: String,
    segment: [[f64; 2]; 2],
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshPortalSpec {
    left: String,
    right: String,
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshUpdateStepSpec {
    step_id: String,
    update: DynamicNavmeshUpdateSpec,
    expected_raw: DynamicNavmeshExpectedResultSpec,
    expected_rebuilt_prepared: DynamicNavmeshExpectedResultSpec,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum DynamicNavmeshUpdateSpec {
    SetCellEnabled {
        cell_id: String,
        enabled: bool,
    },
    SetPortalEnabled {
        left: String,
        right: String,
        enabled: bool,
    },
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshExpectedResultSpec {
    kind: String,
    start_cell: Option<String>,
    goal_cell: Option<String>,
}

fn build_fixture(spec: NavmeshFixtureSpec) -> Result<NavmeshFixture, ArtifactDataError> {
    let (navmesh, query) = build_navmesh_and_query(
        &spec.fixture_id,
        spec.start,
        spec.goal,
        spec.cells,
        spec.portals,
    )?;

    let actual = navmesh.query(query);
    let oracle = build_oracle(
        &navmesh,
        query,
        actual,
        &spec.fixture_id,
        spec.oracle_kind,
        spec.expected_cost,
        spec.witness_path,
    )?;

    Ok(NavmeshFixture {
        fixture_id: spec.fixture_id,
        family: spec.family,
        navmesh,
        query,
        oracle,
    })
}

fn build_benchmark_scenario(
    spec: NavmeshBenchmarkScenarioSpec,
) -> Result<NavmeshBenchmarkScenario, ArtifactDataError> {
    let (navmesh, query) = build_navmesh_and_query(
        &spec.scenario_id,
        spec.start,
        spec.goal,
        spec.cells,
        spec.portals,
    )?;

    if !navmesh.query(query).is_connected() {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InconsistentData,
            format!(
                "navmesh benchmark scenario '{}' must be connected",
                spec.scenario_id
            ),
        ));
    }

    Ok(NavmeshBenchmarkScenario {
        benchmark_path: format!("{}/{}/{}", spec.slice, spec.family, spec.scenario_id),
        scenario_id: spec.scenario_id,
        family: spec.family,
        slice: spec.slice,
        benchmark_reason: spec.benchmark_reason,
        navmesh,
        query,
    })
}

fn load_dynamic_navmesh_update_trace_pack_from_str(
    manifest: &str,
) -> Result<DynamicNavmeshUpdateTracePack, ArtifactDataError> {
    let pack: DynamicNavmeshUpdateTracePackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::UnsupportedVersion,
            format!(
                "dynamic navmesh update trace-pack version {}",
                pack.format_version
            ),
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::EmptyIdentifier,
            "dynamic navmesh update trace-pack id",
        ));
    }

    let traces = pack
        .traces
        .into_iter()
        .map(build_dynamic_update_trace)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(DynamicNavmeshUpdateTracePack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        traces,
    })
}

fn build_dynamic_update_trace(
    spec: DynamicNavmeshUpdateTraceSpec,
) -> Result<DynamicNavmeshUpdateTrace, ArtifactDataError> {
    let (navmesh, query) = build_navmesh_and_query(
        &spec.trace_id,
        spec.start,
        spec.goal,
        spec.cells,
        spec.portals,
    )?;
    let initial_disabled_portals = spec
        .initial_disabled_portals
        .into_iter()
        .map(|portal| DynamicNavmeshPortalKey::new(portal.left, portal.right))
        .collect::<Vec<_>>();
    let steps = spec
        .steps
        .into_iter()
        .map(build_dynamic_update_step)
        .collect::<Result<Vec<_>, _>>()?;

    let trace = DynamicNavmeshUpdateTrace {
        trace_id: spec.trace_id,
        family: spec.family,
        navmesh,
        query,
        initial_disabled_cells: spec.initial_disabled_cells,
        initial_disabled_portals,
        steps,
    };
    validate_dynamic_update_trace(&trace)?;
    Ok(trace)
}

fn build_dynamic_update_step(
    spec: DynamicNavmeshUpdateStepSpec,
) -> Result<DynamicNavmeshUpdateStep, ArtifactDataError> {
    Ok(DynamicNavmeshUpdateStep {
        step_id: spec.step_id,
        update: match spec.update {
            DynamicNavmeshUpdateSpec::SetCellEnabled { cell_id, enabled } => {
                DynamicNavmeshUpdate::set_cell_enabled(cell_id, enabled)
            }
            DynamicNavmeshUpdateSpec::SetPortalEnabled {
                left,
                right,
                enabled,
            } => DynamicNavmeshUpdate::set_portal_enabled(left, right, enabled),
        },
        expected_raw_result: build_dynamic_expected_result(spec.expected_raw)?,
        expected_rebuilt_prepared_result: build_dynamic_expected_result(
            spec.expected_rebuilt_prepared,
        )?,
    })
}

fn build_dynamic_expected_result(
    spec: DynamicNavmeshExpectedResultSpec,
) -> Result<DynamicNavmeshQueryExpectation, ArtifactDataError> {
    match spec.kind.as_str() {
        "connected" => Ok(DynamicNavmeshQueryExpectation::connected(
            spec.start_cell.ok_or_else(|| {
                ArtifactDataError::contract(
                    crate::ArtifactContractKind::MissingRequiredField,
                    "connected expectation requires a start cell",
                )
            })?,
            spec.goal_cell.ok_or_else(|| {
                ArtifactDataError::contract(
                    crate::ArtifactContractKind::MissingRequiredField,
                    "connected expectation requires a goal cell",
                )
            })?,
        )),
        "no-path" => Ok(DynamicNavmeshQueryExpectation::no_path(
            spec.start_cell.ok_or_else(|| {
                ArtifactDataError::contract(
                    crate::ArtifactContractKind::MissingRequiredField,
                    "no-path expectation requires a start cell",
                )
            })?,
            spec.goal_cell.ok_or_else(|| {
                ArtifactDataError::contract(
                    crate::ArtifactContractKind::MissingRequiredField,
                    "no-path expectation requires a goal cell",
                )
            })?,
        )),
        "invalid-start" => Ok(DynamicNavmeshQueryExpectation::invalid_start()),
        "invalid-goal" => Ok(DynamicNavmeshQueryExpectation::invalid_goal()),
        other => Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InvalidValue,
            format!("unsupported dynamic navmesh expectation kind '{other}'"),
        )),
    }
}

fn validate_dynamic_update_trace(
    trace: &DynamicNavmeshUpdateTrace,
) -> Result<(), ArtifactDataError> {
    let mut state = trace.initial_state()?;
    for step in &trace.steps {
        state.apply_update(&step.update)?;
        let navmesh = state.materialize()?;
        let raw = DynamicNavmeshQueryExpectation::from_result(&navmesh, navmesh.query(trace.query));
        if raw != step.expected_raw_result {
            return Err(ArtifactDataError::contract(
                crate::ArtifactContractKind::InconsistentData,
                format!(
                    "dynamic navmesh trace '{}' step '{}' raw expectation mismatch: expected {:?}, got {:?}",
                    trace.trace_id, step.step_id, step.expected_raw_result, raw
                ),
            ));
        }
        let prepared = StaticPreparedNavmeshBuilder.preprocess(&navmesh).map_err(|error| {
            ArtifactDataError::contract(
                crate::ArtifactContractKind::InconsistentData,
                format!(
                    "dynamic navmesh trace '{}' step '{}' rebuilt-prepared preprocess failed: {error}",
                    trace.trace_id, step.step_id
                ),
            )
        })?;
        let rebuilt = DynamicNavmeshQueryExpectation::from_result(
            prepared.navmesh(),
            prepared.query(trace.query),
        );
        if rebuilt != step.expected_rebuilt_prepared_result {
            return Err(ArtifactDataError::contract(
                crate::ArtifactContractKind::InconsistentData,
                format!(
                    "dynamic navmesh trace '{}' step '{}' rebuilt-prepared expectation mismatch: expected {:?}, got {:?}",
                    trace.trace_id, step.step_id, step.expected_rebuilt_prepared_result, rebuilt
                ),
            ));
        }
    }
    Ok(())
}

fn build_navmesh_and_query(
    id: &str,
    start: [f64; 2],
    goal: [f64; 2],
    cells_spec: Vec<NavmeshCellSpec>,
    portals_spec: Vec<NavmeshPortalSpec>,
) -> Result<(Navmesh, NavmeshQuery), ArtifactDataError> {
    if id.trim().is_empty() {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::EmptyIdentifier,
            "navmesh id",
        ));
    }

    let cells = cells_spec
        .into_iter()
        .map(|cell| {
            NavmeshCell::new(
                cell.cell_id,
                cell.vertices
                    .into_iter()
                    .map(|vertex| Point2::new(vertex[0], vertex[1]))
                    .collect(),
            )
        })
        .collect::<Vec<_>>();

    let cell_index_by_id = cells
        .iter()
        .enumerate()
        .map(|(index, cell)| (cell.cell_id().to_owned(), index))
        .collect::<BTreeMap<_, _>>();

    let portals = portals_spec
        .into_iter()
        .map(|portal| {
            let left_cell = *cell_index_by_id.get(portal.left.as_str()).ok_or_else(|| {
                ArtifactDataError::contract(
                    crate::ArtifactContractKind::InvalidReference,
                    format!(
                        "navmesh portal references missing left cell '{}'",
                        portal.left
                    ),
                )
            })?;
            let right_cell = *cell_index_by_id.get(portal.right.as_str()).ok_or_else(|| {
                ArtifactDataError::contract(
                    crate::ArtifactContractKind::InvalidReference,
                    format!(
                        "navmesh portal references missing right cell '{}'",
                        portal.right
                    ),
                )
            })?;

            Ok(NavmeshPortal {
                left_cell,
                right_cell,
                start: Point2::new(portal.segment[0][0], portal.segment[0][1]),
                end: Point2::new(portal.segment[1][0], portal.segment[1][1]),
            })
        })
        .collect::<Result<Vec<_>, ArtifactDataError>>()?;

    let navmesh = Navmesh::new(cells, portals);
    navmesh.validate()?;

    let query = NavmeshQuery::new(
        Point2::new(start[0], start[1]),
        Point2::new(goal[0], goal[1]),
    );
    Ok((navmesh, query))
}

fn build_oracle(
    navmesh: &Navmesh,
    query: NavmeshQuery,
    actual: NavmeshQueryResult,
    fixture_id: &str,
    oracle_kind: String,
    expected_cost: Option<f64>,
    witness_path: Option<Vec<[f64; 2]>>,
) -> Result<NavmeshFixtureOracle, ArtifactDataError> {
    match oracle_kind.as_str() {
        "exact-path-cost" => {
            let witness_path = witness_path
                .ok_or_else(|| {
                    ArtifactDataError::contract(
                        crate::ArtifactContractKind::MissingRequiredField,
                        format!(
                            "navmesh fixture '{fixture_id}' exact oracle requires a witness path"
                        ),
                    )
                })?
                .into_iter()
                .map(|point| Point2::new(point[0], point[1]))
                .collect::<Vec<_>>();
            let expected_cost = expected_cost.ok_or_else(|| {
                ArtifactDataError::contract(
                    crate::ArtifactContractKind::MissingRequiredField,
                    format!(
                        "navmesh fixture '{fixture_id}' exact oracle requires an expected cost"
                    ),
                )
            })?;

            match actual {
                NavmeshQueryResult::Connected { .. } => {}
                NavmeshQueryResult::NoPath { .. } => {
                    return Err(ArtifactDataError::contract(
                        crate::ArtifactContractKind::InconsistentData,
                        format!(
                            "navmesh fixture '{fixture_id}' exact oracle expects connectivity but the cells are disconnected"
                        ),
                    ));
                }
                NavmeshQueryResult::InvalidStart => {
                    return Err(ArtifactDataError::contract(
                        crate::ArtifactContractKind::OutOfBounds,
                        format!(
                            "navmesh fixture '{fixture_id}' start lies outside navmesh coverage"
                        ),
                    ));
                }
                NavmeshQueryResult::InvalidGoal => {
                    return Err(ArtifactDataError::contract(
                        crate::ArtifactContractKind::OutOfBounds,
                        format!(
                            "navmesh fixture '{fixture_id}' goal lies outside navmesh coverage"
                        ),
                    ));
                }
            }

            validate_exact_path_oracle(navmesh, query, expected_cost, &witness_path, fixture_id)?;
            Ok(NavmeshFixtureOracle::ExactPath {
                expected_cost,
                witness_path,
            })
        }
        "no-path" => {
            if expected_cost.is_some() || witness_path.is_some() {
                return Err(ArtifactDataError::contract(
                    crate::ArtifactContractKind::InconsistentData,
                    format!(
                        "navmesh fixture '{fixture_id}' no-path oracle must not provide reachable-path metadata"
                    ),
                ));
            }

            match actual {
                NavmeshQueryResult::NoPath { .. } => Ok(NavmeshFixtureOracle::NoPath),
                NavmeshQueryResult::Connected { .. } => Err(ArtifactDataError::contract(
                    crate::ArtifactContractKind::InconsistentData,
                    format!(
                        "navmesh fixture '{fixture_id}' no-path oracle disagrees with connected navmesh cells"
                    ),
                )),
                NavmeshQueryResult::InvalidStart => Err(ArtifactDataError::contract(
                    crate::ArtifactContractKind::OutOfBounds,
                    format!("navmesh fixture '{fixture_id}' start lies outside navmesh coverage"),
                )),
                NavmeshQueryResult::InvalidGoal => Err(ArtifactDataError::contract(
                    crate::ArtifactContractKind::OutOfBounds,
                    format!("navmesh fixture '{fixture_id}' goal lies outside navmesh coverage"),
                )),
            }
        }
        other => Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InvalidValue,
            format!(
                "navmesh fixture '{}' uses unsupported oracle kind '{}'",
                fixture_id, other
            ),
        )),
    }
}

fn validate_exact_path_oracle(
    navmesh: &Navmesh,
    query: NavmeshQuery,
    expected_cost: f64,
    witness_path: &[Point2],
    fixture_id: &str,
) -> Result<(), ArtifactDataError> {
    if witness_path.len() < 2 {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InvalidValue,
            format!(
                "navmesh fixture '{fixture_id}' exact oracle requires a witness path with at least two points"
            ),
        ));
    }

    if witness_path.first() != Some(&query.start) {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InconsistentData,
            format!("navmesh fixture '{fixture_id}' witness path must start at the query start"),
        ));
    }

    if witness_path.last() != Some(&query.goal) {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InconsistentData,
            format!("navmesh fixture '{fixture_id}' witness path must end at the query goal"),
        ));
    }

    if !navmesh.path_is_walkable(witness_path) {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InconsistentData,
            format!(
                "navmesh fixture '{fixture_id}' witness path must stay inside navmesh coverage"
            ),
        ));
    }

    let actual_cost = polyline_length(witness_path);
    if (actual_cost - expected_cost).abs() > EPSILON {
        return Err(ArtifactDataError::contract(
            crate::ArtifactContractKind::InconsistentData,
            format!(
                "navmesh fixture '{fixture_id}' witness path cost must match expected cost: expected {expected_cost}, got {actual_cost}"
            ),
        ));
    }

    Ok(())
}

fn polygon_edges(vertices: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    vertices
        .iter()
        .copied()
        .zip(vertices.iter().copied().cycle().skip(1))
        .take(vertices.len())
}

fn sort_and_dedup_parameters(parameters: &mut Vec<f64>) {
    parameters.sort_by(f64::total_cmp);
    parameters.dedup_by(|left, right| (*left - *right).abs() <= EPSILON);
}

fn interpolate_segment(start: Point2, end: Point2, parameter: f64) -> Point2 {
    Point2::new(
        start.x + ((end.x - start.x) * parameter),
        start.y + ((end.y - start.y) * parameter),
    )
}

fn segment_intersection_parameters(
    a_start: Point2,
    a_end: Point2,
    b_start: Point2,
    b_end: Point2,
) -> Vec<f64> {
    let mut parameters = Vec::with_capacity(2);
    for point in [a_start, a_end, b_start, b_end] {
        if point_on_segment(point, a_start, a_end) && point_on_segment(point, b_start, b_end) {
            parameters.push(segment_parameter(point, a_start, a_end));
        }
    }

    if !parameters.is_empty() {
        sort_and_dedup_parameters(&mut parameters);
        return parameters;
    }

    if let Some(parameter) = proper_intersection_parameter(a_start, a_end, b_start, b_end) {
        parameters.push(parameter);
    }

    parameters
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

fn proper_intersection_parameter(
    a_start: Point2,
    a_end: Point2,
    b_start: Point2,
    b_end: Point2,
) -> Option<f64> {
    let o1 = orientation(a_start, a_end, b_start);
    let o2 = orientation(a_start, a_end, b_end);
    let o3 = orientation(b_start, b_end, a_start);
    let o4 = orientation(b_start, b_end, a_end);

    let properly_crosses = (o1 > EPSILON && o2 < -EPSILON || o1 < -EPSILON && o2 > EPSILON)
        && (o3 > EPSILON && o4 < -EPSILON || o3 < -EPSILON && o4 > EPSILON);
    if !properly_crosses {
        return None;
    }

    let a_dx = a_end.x - a_start.x;
    let a_dy = a_end.y - a_start.y;
    let b_dx = b_end.x - b_start.x;
    let b_dy = b_end.y - b_start.y;
    let denominator = cross(a_dx, a_dy, b_dx, b_dy);
    if denominator.abs() <= EPSILON {
        return None;
    }

    let offset_x = b_start.x - a_start.x;
    let offset_y = b_start.y - a_start.y;
    Some((cross(offset_x, offset_y, b_dx, b_dy) / denominator).clamp(0.0, 1.0))
}

fn point_on_segment(point: Point2, start: Point2, end: Point2) -> bool {
    orientation(start, end, point).abs() <= EPSILON
        && point.x >= start.x.min(end.x) - EPSILON
        && point.x <= start.x.max(end.x) + EPSILON
        && point.y >= start.y.min(end.y) - EPSILON
        && point.y <= start.y.max(end.y) + EPSILON
}

fn orientation(start: Point2, end: Point2, point: Point2) -> f64 {
    ((end.x - start.x) * (point.y - start.y)) - ((end.y - start.y) * (point.x - start.x))
}

fn cross(left_x: f64, left_y: f64, right_x: f64, right_y: f64) -> f64 {
    (left_x * right_y) - (left_y * right_x)
}

fn is_degenerate_polygon(vertices: &[Point2]) -> bool {
    signed_area(vertices).abs() <= EPSILON
}

fn signed_area(vertices: &[Point2]) -> f64 {
    polygon_edges(vertices)
        .map(|(left, right)| (left.x * right.y) - (right.x * left.y))
        .sum::<f64>()
        / 2.0
}

fn is_convex_polygon(vertices: &[Point2]) -> bool {
    let mut reference_sign = 0.0_f64;
    for index in 0..vertices.len() {
        let a = vertices[index];
        let b = vertices[(index + 1) % vertices.len()];
        let c = vertices[(index + 2) % vertices.len()];
        let turn = orientation(a, b, c);
        if turn.abs() <= EPSILON {
            continue;
        }

        if reference_sign.abs() <= EPSILON {
            reference_sign = turn;
            continue;
        }

        if turn.signum() != reference_sign.signum() {
            return false;
        }
    }

    true
}

fn points_equal(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

fn shares_any_cell(left: &[usize], right: &[usize]) -> bool {
    left.iter().any(|cell| right.contains(cell))
}

fn polyline_length(path: &[Point2]) -> f64 {
    path.windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::{
        Navmesh, NavmeshCell, NavmeshFixtureOracle, NavmeshPortal, NavmeshQuery,
        NavmeshQueryResult, load_navmesh_fixture_pack_from_str,
    };
    use crate::polygonal::Point2;

    #[test]
    fn rejects_non_convex_cells() {
        let navmesh = Navmesh::new(
            vec![NavmeshCell::new(
                "bad",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(3.0, 0.0),
                    Point2::new(1.5, 1.0),
                    Point2::new(3.0, 3.0),
                    Point2::new(0.0, 3.0),
                ],
            )],
            Vec::new(),
        );

        let error = navmesh.validate().expect_err("non-convex cell should fail");
        assert!(error.to_string().contains("must be convex"));
    }

    #[test]
    fn rejects_portals_that_do_not_lie_on_both_cell_boundaries() {
        let navmesh = Navmesh::new(
            vec![
                NavmeshCell::new(
                    "left",
                    vec![
                        Point2::new(0.0, 0.0),
                        Point2::new(5.0, 0.0),
                        Point2::new(5.0, 4.0),
                        Point2::new(0.0, 4.0),
                    ],
                ),
                NavmeshCell::new(
                    "right",
                    vec![
                        Point2::new(5.0, 0.0),
                        Point2::new(10.0, 0.0),
                        Point2::new(10.0, 4.0),
                        Point2::new(5.0, 4.0),
                    ],
                ),
            ],
            vec![NavmeshPortal {
                left_cell: 0,
                right_cell: 1,
                start: Point2::new(5.0, 1.0),
                end: Point2::new(6.0, 3.0),
            }],
        );

        let error = navmesh.validate().expect_err("invalid portal should fail");
        assert_eq!(
            error,
            crate::navmesh::NavmeshValidationError::PortalOutsideCellBoundary {
                portal_index: 0,
                cell_id: "left".to_owned(),
            }
        );
    }

    #[test]
    fn one_point_paths_are_walkable_when_the_point_is_on_the_navmesh() {
        let navmesh = Navmesh::new(
            vec![NavmeshCell::new(
                "cell",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 4.0),
                    Point2::new(0.0, 4.0),
                ],
            )],
            Vec::new(),
        );

        assert!(!navmesh.path_is_walkable(&[]));
        assert!(navmesh.path_is_walkable(&[Point2::new(2.0, 2.0)]));
        assert!(!navmesh.path_is_walkable(&[Point2::new(8.0, 8.0)]));
    }

    #[test]
    fn navmesh_query_reports_invalid_and_no_path_states() {
        let navmesh = Navmesh::new(
            vec![
                NavmeshCell::new(
                    "left",
                    vec![
                        Point2::new(0.0, 0.0),
                        Point2::new(4.0, 0.0),
                        Point2::new(4.0, 4.0),
                        Point2::new(0.0, 4.0),
                    ],
                ),
                NavmeshCell::new(
                    "right",
                    vec![
                        Point2::new(6.0, 0.0),
                        Point2::new(10.0, 0.0),
                        Point2::new(10.0, 4.0),
                        Point2::new(6.0, 4.0),
                    ],
                ),
            ],
            Vec::new(),
        );

        assert_eq!(
            navmesh.query(NavmeshQuery::new(
                Point2::new(-1.0, 0.0),
                Point2::new(1.0, 1.0)
            )),
            NavmeshQueryResult::InvalidStart
        );
        assert_eq!(
            navmesh.query(NavmeshQuery::new(
                Point2::new(1.0, 1.0),
                Point2::new(12.0, 1.0)
            )),
            NavmeshQueryResult::InvalidGoal
        );
        assert_eq!(
            navmesh.query(NavmeshQuery::new(
                Point2::new(1.0, 1.0),
                Point2::new(8.0, 1.0)
            )),
            NavmeshQueryResult::NoPath {
                start_cell: 0,
                goal_cell: 1,
            }
        );
    }

    #[test]
    fn loads_expected_starter_navmesh_fixture_pack() {
        let manifest = r#"
pack_id = "navmesh-pack-v0-alpha"
format_version = 1

[[fixtures]]
fixture_id = "starter-connected"
family = "starter"
start = [1.0, 1.0]
goal = [9.0, 1.0]
oracle_kind = "exact-path-cost"
expected_cost = 8.0
witness_path = [[1.0, 1.0], [9.0, 1.0]]

[[fixtures.cells]]
cell_id = "left"
vertices = [[0.0, 0.0], [5.0, 0.0], [5.0, 4.0], [0.0, 4.0]]

[[fixtures.cells]]
cell_id = "right"
vertices = [[5.0, 0.0], [10.0, 0.0], [10.0, 4.0], [5.0, 4.0]]

[[fixtures.portals]]
left = "left"
right = "right"
segment = [[5.0, 1.0], [5.0, 3.0]]
"#;

        let pack = load_navmesh_fixture_pack_from_str(manifest)
            .expect("starter navmesh fixture pack should load");

        assert_eq!(pack.pack_id, "navmesh-pack-v0-alpha");
        assert_eq!(pack.fixtures.len(), 1);
        assert_eq!(pack.fixtures[0].navmesh.cells().len(), 2);
        assert_eq!(pack.fixtures[0].navmesh.portals().len(), 1);
        match &pack.fixtures[0].oracle {
            NavmeshFixtureOracle::ExactPath {
                expected_cost,
                witness_path,
            } => {
                assert!((*expected_cost - 8.0).abs() <= 1e-9);
                assert_eq!(
                    witness_path.as_slice(),
                    &[Point2::new(1.0, 1.0), Point2::new(9.0, 1.0)]
                );
            }
            NavmeshFixtureOracle::NoPath => panic!("fixture should be exact-path"),
        }
    }

    #[test]
    fn rejects_fixture_metadata_that_disagrees_with_connectivity() {
        let manifest = r#"
pack_id = "navmesh-pack-v0-alpha"
format_version = 1

[[fixtures]]
fixture_id = "starter-connected"
family = "starter"
start = [1.0, 1.0]
goal = [9.0, 1.0]
oracle_kind = "no-path"

[[fixtures.cells]]
cell_id = "left"
vertices = [[0.0, 0.0], [5.0, 0.0], [5.0, 4.0], [0.0, 4.0]]

[[fixtures.cells]]
cell_id = "right"
vertices = [[5.0, 0.0], [10.0, 0.0], [10.0, 4.0], [5.0, 4.0]]

[[fixtures.portals]]
left = "left"
right = "right"
segment = [[5.0, 1.0], [5.0, 3.0]]
"#;

        let error = load_navmesh_fixture_pack_from_str(manifest)
            .expect_err("mismatched expectation should fail");
        assert!(
            error
                .to_string()
                .contains("no-path oracle disagrees with connected navmesh cells")
        );
    }

    #[test]
    fn rejects_invalid_exact_oracle_witness_paths() {
        let manifest = r#"
pack_id = "navmesh-pack-v0-alpha"
format_version = 1

[[fixtures]]
fixture_id = "starter-l-bend"
family = "starter"
start = [1.0, 1.0]
goal = [5.0, 7.0]
oracle_kind = "exact-path-cost"
expected_cost = 7.21110255092798
witness_path = [[1.0, 1.0], [5.0, 7.0]]

[[fixtures.cells]]
cell_id = "left"
vertices = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]]

[[fixtures.cells]]
cell_id = "bridge"
vertices = [[4.0, 0.0], [8.0, 0.0], [8.0, 4.0], [4.0, 4.0]]

[[fixtures.cells]]
cell_id = "upper"
vertices = [[4.0, 4.0], [8.0, 4.0], [8.0, 8.0], [4.0, 8.0]]

[[fixtures.portals]]
left = "left"
right = "bridge"
segment = [[4.0, 0.5], [4.0, 3.5]]

[[fixtures.portals]]
left = "bridge"
right = "upper"
segment = [[4.5, 4.0], [7.5, 4.0]]
"#;

        let error = load_navmesh_fixture_pack_from_str(manifest)
            .expect_err("invalid exact witness should fail");
        assert!(
            error
                .to_string()
                .contains("witness path must stay inside navmesh coverage")
        );
    }

    #[test]
    fn path_walkability_requires_portal_consistent_waypoint_transitions() {
        let navmesh = Navmesh::new(
            vec![
                NavmeshCell::new(
                    "left",
                    vec![
                        Point2::new(0.0, 0.0),
                        Point2::new(4.0, 0.0),
                        Point2::new(4.0, 4.0),
                        Point2::new(0.0, 4.0),
                    ],
                ),
                NavmeshCell::new(
                    "bridge",
                    vec![
                        Point2::new(4.0, 0.0),
                        Point2::new(8.0, 0.0),
                        Point2::new(8.0, 4.0),
                        Point2::new(4.0, 4.0),
                    ],
                ),
                NavmeshCell::new(
                    "upper",
                    vec![
                        Point2::new(4.0, 4.0),
                        Point2::new(8.0, 4.0),
                        Point2::new(8.0, 8.0),
                        Point2::new(4.0, 8.0),
                    ],
                ),
            ],
            vec![
                NavmeshPortal {
                    left_cell: 0,
                    right_cell: 1,
                    start: Point2::new(4.0, 0.5),
                    end: Point2::new(4.0, 3.5),
                },
                NavmeshPortal {
                    left_cell: 1,
                    right_cell: 2,
                    start: Point2::new(4.5, 4.0),
                    end: Point2::new(7.5, 4.0),
                },
            ],
        );

        assert!(
            !navmesh.path_is_walkable(&[
                Point2::new(1.0, 1.0),
                Point2::new(4.0, 4.0),
                Point2::new(5.0, 7.0),
            ]),
            "corner turn should fail without a declared left-to-upper portal transition"
        );
        assert!(
            navmesh.path_is_walkable(&[
                Point2::new(1.0, 1.0),
                Point2::new(4.0, 3.5),
                Point2::new(4.5, 4.0),
                Point2::new(5.0, 7.0),
            ]),
            "portal-endpoint waypoint chain should stay walkable"
        );
    }
}
