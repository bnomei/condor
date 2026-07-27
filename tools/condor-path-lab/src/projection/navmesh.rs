//! NavCell / NavPortal entity → navmesh projection.
//!
//! Projects enabled NavCell polygons and NavPortal links into a validated
//! [`Navmesh`](condor_navmesh::Navmesh) in level-pixel space. Disabled entities
//! are skipped; portal endpoints must reference same-level cells.

use std::collections::BTreeMap;

use condor_navmesh::{Navmesh, NavmeshCell, NavmeshPortal, Point2};

use crate::document::ActiveSurface;

use super::{ProjectionError, ProjectionIdentifiers, point_field_to_point2};

/// Session remaps for NavCell / NavPortal entity and field identifiers.
#[derive(Debug, Clone, Default)]
pub struct NavmeshProjectionConfig {
    /// Session remaps for NavCell / NavPortal entity and field names.
    pub identifiers: ProjectionIdentifiers,
}

/// Validated `condor_navmesh::Navmesh` built from same-level NavCell/NavPortal entities.
#[derive(Debug, Clone)]
pub struct NavmeshProjection {
    /// Validated mesh ready for navmesh pathfinders.
    pub navmesh: Navmesh,
    /// Count of enabled NavCell entities projected.
    pub cell_count: usize,
    /// Count of enabled NavPortal entities projected.
    pub portal_count: usize,
}

/// Projects enabled NavCell polygons and NavPortal links into a `Navmesh`.
///
/// Vertices and portal endpoints use level-pixel space via
/// [`point_field_to_point2`](super::point_field_to_point2). Disabled cells/portals
/// (optional Bool fields) are skipped. Portal `CellA`/`CellB` must reference
/// enabled same-level NavCells; the mesh is validated before return.
pub fn project_navmesh(
    surface: &ActiveSurface,
    config: &NavmeshProjectionConfig,
) -> Result<NavmeshProjection, ProjectionError> {
    let ids = &config.identifiers;
    let mut cells = Vec::new();
    let mut cell_index: BTreeMap<String, usize> = BTreeMap::new();

    for entity in &surface.entities {
        if entity.identifier != ids.nav_cell {
            continue;
        }
        if let Some(enabled) = bool_field(entity, &ids.nav_cell_enabled)
            && !enabled
        {
            continue;
        }
        let field = entity
            .fields
            .iter()
            .find(|f| f.identifier == ids.nav_cell_vertices)
            .ok_or_else(|| {
                ProjectionError::MissingData(format!(
                    "NavCell {} missing {}",
                    entity.iid, ids.nav_cell_vertices
                ))
            })?;
        let points = field
            .value
            .as_ref()
            .and_then(|v| v.as_array())
            .ok_or_else(|| {
                ProjectionError::Invalid(format!("NavCell {} Vertices must be array", entity.iid))
            })?;
        if points.len() < 3 {
            return Err(ProjectionError::Invalid(format!(
                "NavCell {} needs ≥3 vertices",
                entity.iid
            )));
        }
        let mut verts = Vec::with_capacity(points.len());
        for p in points {
            verts.push(point_field_to_point2(p, surface)?);
        }
        let idx = cells.len();
        cell_index.insert(entity.iid.clone(), idx);
        cells.push(NavmeshCell::new(entity.iid.clone(), verts));
    }

    if cells.is_empty() {
        return Err(ProjectionError::MissingData(
            "no enabled NavCell entities for navmesh projection".into(),
        ));
    }

    let mut portals = Vec::new();
    for entity in &surface.entities {
        if entity.identifier != ids.nav_portal {
            continue;
        }
        if let Some(enabled) = bool_field(entity, &ids.portal_enabled)
            && !enabled
        {
            continue;
        }
        let cell_a = entity_ref_iid(entity, &ids.portal_cell_a).ok_or_else(|| {
            ProjectionError::MissingData(format!("NavPortal {} missing CellA", entity.iid))
        })?;
        let cell_b = entity_ref_iid(entity, &ids.portal_cell_b).ok_or_else(|| {
            ProjectionError::MissingData(format!("NavPortal {} missing CellB", entity.iid))
        })?;
        let left_cell = *cell_index.get(&cell_a).ok_or_else(|| {
            ProjectionError::Invalid(format!(
                "NavPortal {} CellA is not a same-level NavCell",
                entity.iid
            ))
        })?;
        let right_cell = *cell_index.get(&cell_b).ok_or_else(|| {
            ProjectionError::Invalid(format!(
                "NavPortal {} CellB is not a same-level NavCell",
                entity.iid
            ))
        })?;
        let left = point_field(entity, &ids.portal_left, surface)?;
        let right = point_field(entity, &ids.portal_right, surface)?;
        portals.push(NavmeshPortal {
            left_cell,
            right_cell,
            start: left,
            end: right,
        });
    }

    let cell_count = cells.len();
    let portal_count = portals.len();
    let navmesh = Navmesh::new(cells, portals);
    navmesh.validate().map_err(|err| {
        ProjectionError::Invalid(format!("invalid NavCell/NavPortal geometry: {err}"))
    })?;
    let _ = Point2::new(0.0, 0.0);
    Ok(NavmeshProjection {
        navmesh,
        cell_count,
        portal_count,
    })
}

fn bool_field(entity: &crate::document::EntityView, name: &str) -> Option<bool> {
    entity
        .fields
        .iter()
        .find(|f| f.identifier == name)
        .and_then(|f| f.value.as_ref())
        .and_then(|v| v.as_bool())
}

fn entity_ref_iid(entity: &crate::document::EntityView, name: &str) -> Option<String> {
    let field = entity.fields.iter().find(|f| f.identifier == name)?;
    field
        .value
        .as_ref()?
        .get("entityIid")
        .and_then(|v| v.as_str())
        .map(str::to_string)
}

fn point_field(
    entity: &crate::document::EntityView,
    name: &str,
    surface: &ActiveSurface,
) -> Result<Point2, ProjectionError> {
    let field = entity
        .fields
        .iter()
        .find(|f| f.identifier == name)
        .ok_or_else(|| {
            ProjectionError::MissingData(format!(
                "entity {} missing point field {name}",
                entity.iid
            ))
        })?;
    let value = field.value.as_ref().ok_or_else(|| {
        ProjectionError::Invalid(format!("entity {} field {name} is null", entity.iid))
    })?;
    point_field_to_point2(value, surface)
}
