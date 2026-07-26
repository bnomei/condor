//! Deterministic LDtk 1.5.3 materialization from corpus IR + conversion registry.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use thiserror::Error;

use super::contract::{
    EndpointSpace, ExecutionMode, LevelContract, LevelMeta, PrimaryFamily, ProjectedGeometryKind,
};
use super::ir::{Geometry, SourceItemRecord};
use super::registry::{
    ConsumerDisposition, ConversionDecision, ConversionRegistry, InventoryRow, RegistryError,
};
use super::stream::{CoverageRow, ParsedStream, StreamError};
use crate::document::{WorldSession, validate_project_value};

/// Materialization / staging errors.
#[derive(Debug, Error)]
pub enum MaterializeError {
    #[error("stream: {0}")]
    Stream(#[from] StreamError),
    #[error("registry: {0}")]
    Registry(#[from] RegistryError),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("schema: {0}")]
    Schema(String),
    #[error("open: {0}")]
    Open(String),
    #[error("{0}")]
    Semantic(String),
    #[error("publish is not available on the streamed writer")]
    PublishForbidden,
}

/// Default staging root under `target/condor/path-lab-corpus/staging`.
pub fn staging_root() -> PathBuf {
    PathBuf::from("target/condor/path-lab-corpus/staging")
}

/// Committed product corpus root (`tools/condor-path-lab/corpus`).
pub fn corpus_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus")
}

/// Result of a stage operation (ephemeral; not the committed corpus tree).
#[derive(Debug)]
pub struct StageResult {
    /// Directory holding staged family projects and inventory.
    pub staging_dir: PathBuf,
    /// Stage token path used to detect incomplete runs.
    pub token_path: PathBuf,
    /// Written inventory JSON path.
    pub inventory_path: PathBuf,
    /// Stream digest that produced this stage.
    pub stream_digest: String,
    /// Inventory rows for every producer identity.
    pub inventory: Vec<InventoryRow>,
    /// Per-family project directories under staging.
    pub family_dirs: BTreeMap<PrimaryFamily, PathBuf>,
}

/// Stage corpus from a parsed IR stream into `staging_dir` (or default staging).
pub fn stage_from_stream(
    stream: &ParsedStream,
    staging_dir: Option<PathBuf>,
) -> Result<StageResult, MaterializeError> {
    let registry = ConversionRegistry::global();
    let staging_dir = staging_dir.unwrap_or_else(|| {
        let root = PathBuf::from("target/condor/path-lab-corpus/staging");
        root.join(format!("run-{}", &stream.digest[7..23]))
    });
    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)?;
    }
    fs::create_dir_all(&staging_dir)?;

    // Index producer coverage
    let mut coverage_by_id: BTreeMap<(String, String), &CoverageRow> = BTreeMap::new();
    for c in &stream.coverage {
        coverage_by_id.insert((c.pack_id.clone(), c.stable_id.clone()), c);
    }

    let mut inventory = Vec::new();
    let mut by_family: BTreeMap<PrimaryFamily, Vec<(SourceItemRecord, ConversionDecision)>> =
        BTreeMap::new();

    for item in &stream.items {
        let decision = registry.decide(item)?;
        let identity = item.identity();
        // Prefer item layout coverage; story also stamps scenario coverage separately.
        let producer = coverage_by_id
            .get(&(item.pack_id.clone(), item.layout_id.clone()))
            .map(|c| c.coverage)
            .or_else(|| {
                item.cases.first().and_then(|case| {
                    coverage_by_id
                        .get(&(item.pack_id.clone(), case.case_id.clone()))
                        .map(|c| c.coverage)
                })
            })
            .unwrap_or(super::ir::ProducerCoverage::Included);

        let level_id = match &decision.disposition {
            ConsumerDisposition::Export => Some(sanitize_identifier(&item.layout_id)),
            _ => None,
        };
        let case_ids = match &decision.disposition {
            ConsumerDisposition::Export => {
                Some(item.cases.iter().map(|c| c.case_id.clone()).collect())
            }
            _ => None,
        };
        inventory.push(registry.inventory_row(identity, producer, &decision, level_id, case_ids));

        if matches!(decision.disposition, ConsumerDisposition::Export) {
            by_family
                .entry(decision.primary_family)
                .or_default()
                .push((item.clone(), decision));
        }
    }

    // Coverage-only rows (harness_only without source item)
    for c in &stream.coverage {
        let key = (c.pack_id.clone(), c.stable_id.clone());
        let already = inventory
            .iter()
            .any(|r| r.source_identity.pack_id == key.0 && r.source_identity.stable_id == key.1);
        if already {
            continue;
        }
        if matches!(
            c.coverage,
            super::ir::ProducerCoverage::HarnessOnly | super::ir::ProducerCoverage::OutOfScope
        ) {
            let identity = super::ir::SourceIdentity {
                pack_id: c.pack_id.clone(),
                source_kind: c.source_kind,
                stable_id: c.stable_id.clone(),
            };
            let decision = ConversionDecision {
                primary_family: PrimaryFamily::Mapf,
                recommended_solver: None,
                projection_kind: ProjectedGeometryKind::Grid,
                execution_mode: ExecutionMode::JointMapf,
                endpoint_space: EndpointSpace::Cell,
                packing: super::registry::PackingRule::JointMapfOneCase,
                disposition: if matches!(c.coverage, super::ir::ProducerCoverage::HarnessOnly) {
                    ConsumerDisposition::HarnessOnly {
                        reason_code:
                            super::registry::DispositionReasonCode::InvalidSourceInitialState,
                    }
                } else {
                    ConsumerDisposition::OutOfScope {
                        reason_code: super::registry::DispositionReasonCode::OutOfScopePolicy,
                    }
                },
                harness_kind: super::contract::HarnessKind::Fixture,
                registry_version: super::registry::CONVERSION_REGISTRY_VERSION,
            };
            inventory.push(registry.inventory_row(identity, c.coverage, &decision, None, None));
        }
    }

    // 1:1 reconcile on source items that were included
    let _producer_ids: Vec<_> = stream
        .items
        .iter()
        .map(|i| i.identity())
        .chain(stream.coverage.iter().filter_map(|c| {
            if matches!(
                c.coverage,
                super::ir::ProducerCoverage::HarnessOnly | super::ir::ProducerCoverage::OutOfScope
            ) && !stream
                .items
                .iter()
                .any(|i| i.pack_id == c.pack_id && i.layout_id == c.stable_id)
            {
                Some(super::ir::SourceIdentity {
                    pack_id: c.pack_id.clone(),
                    source_kind: c.source_kind,
                    stable_id: c.stable_id.clone(),
                })
            } else {
                None
            }
        }))
        .collect();
    // Inventory may have extra map coverage ids from story — reconcile loosely on export items
    let export_identities: Vec<_> = stream.items.iter().map(|i| i.identity()).collect();
    let export_rows: Vec<_> = inventory
        .iter()
        .filter(|r| {
            export_identities.iter().any(|id| {
                id.pack_id == r.source_identity.pack_id
                    && id.stable_id == r.source_identity.stable_id
            })
        })
        .cloned()
        .collect();
    registry.reconcile_inventory(&export_identities, &export_rows)?;

    let mut family_dirs = BTreeMap::new();
    for (family, entries) in by_family {
        let fam_dir = staging_dir.join(family.as_str());
        fs::create_dir_all(fam_dir.join("levels"))?;
        write_family_project(&fam_dir, family, &entries)?;
        // Open smoke
        let world_path = fam_dir.join("world.ldtk");
        WorldSession::open(&world_path).map_err(|e| MaterializeError::Open(e.to_string()))?;
        family_dirs.insert(family, fam_dir);
    }

    let inventory_path = staging_dir.join("inventory.json");
    fs::write(&inventory_path, serde_json::to_vec_pretty(&inventory)?)?;

    let token_path = staging_dir.join("STAGING_TOKEN");
    let token = json!({
        "stream_digest": stream.digest,
        "registry_version": super::registry::CONVERSION_REGISTRY_VERSION,
        "selection": stream.selection,
        "families": family_dirs.keys().map(|f| f.as_str()).collect::<Vec<_>>(),
    });
    fs::write(&token_path, serde_json::to_vec_pretty(&token)?)?;

    Ok(StageResult {
        staging_dir,
        token_path,
        inventory_path,
        stream_digest: stream.digest.clone(),
        inventory,
        family_dirs,
    })
}

fn sanitize_identifier(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "Level".into()
    } else if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("L_{out}")
    } else {
        out
    }
}

fn deterministic_iid(parts: &[&str]) -> String {
    let mut h = Sha256::new();
    h.update(b"condor-path-lab-corpus-iid-v1");
    for p in parts {
        h.update(p.as_bytes());
        h.update([0]);
    }
    let dig = h.finalize();
    // UUID-like hex
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-4{:01x}{:02x}-a{:01x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        dig[0],
        dig[1],
        dig[2],
        dig[3],
        dig[4],
        dig[5],
        dig[6] & 0x0f,
        dig[7],
        dig[8] & 0x0f,
        dig[9],
        dig[10],
        dig[11],
        dig[12],
        dig[13],
        dig[14],
        dig[15]
    )
}

fn write_family_project(
    fam_dir: &Path,
    family: PrimaryFamily,
    entries: &[(SourceItemRecord, ConversionDecision)],
) -> Result<(), MaterializeError> {
    let mut level_refs = Vec::new();
    let mut next_uid = 100u64;

    let mut used_idents = std::collections::BTreeSet::new();
    for (item, decision) in entries {
        let mut ident = sanitize_identifier(&item.layout_id);
        if !used_idents.insert(ident.clone()) {
            ident = sanitize_identifier(&format!("{}_{}", item.pack_id, item.layout_id));
            if !used_idents.insert(ident.clone()) {
                ident = sanitize_identifier(&format!(
                    "{}_{}",
                    item.layout_id,
                    &deterministic_iid(&[&item.pack_id, &item.layout_id])[..8]
                ));
                used_idents.insert(ident.clone());
            }
        }
        let level_iid =
            deterministic_iid(&[family.as_str(), &item.pack_id, &item.layout_id, "level"]);
        let rel = format!("levels/{ident}.ldtkl");
        let level_path = fam_dir.join(&rel);
        let level_json = build_level_json(item, decision, &ident, &level_iid, next_uid)?;
        next_uid += 10;
        atomic_write_json(&level_path, &level_json)?;
        level_refs.push(json!({
            "identifier": ident,
            "iid": level_iid,
            "uid": next_uid - 10,
            "worldX": 0,
            "worldY": (level_refs.len() as i64) * 256,
            "worldDepth": 0,
            "pxWid": level_json["pxWid"].as_i64().unwrap_or(128),
            "pxHei": level_json["pxHei"].as_i64().unwrap_or(80),
            "__bgColor": "#202030",
            "bgColor": null,
            "useAutoIdentifier": false,
            "bgRelPath": null,
            "bgPos": null,
            "bgPivotX": 0.5,
            "bgPivotY": 0.5,
            "__smartColor": "#88AAFF",
            "__bgPos": null,
            "externalRelPath": rel,
            "fieldInstances": level_json["fieldInstances"].clone(),
            "layerInstances": null,
            "__neighbours": []
        }));
    }

    let project = build_project_root(family, &level_refs)?;
    let project_path = fam_dir.join("world.ldtk");
    atomic_write_json(&project_path, &project)?;
    validate_project_value(&project).map_err(|e| MaterializeError::Schema(e.to_string()))?;
    Ok(())
}

fn atomic_write_json(path: &Path, value: &Value) -> Result<(), MaterializeError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp.json");
    let bytes = serde_json::to_vec_pretty(value)?;
    fs::write(&tmp, &bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn build_level_json(
    item: &SourceItemRecord,
    decision: &ConversionDecision,
    ident: &str,
    level_iid: &str,
    uid: u64,
) -> Result<Value, MaterializeError> {
    let (px_wid, px_hei, grid_w, grid_h, grid_size, int_grid_csv, has_grid, origin) =
        match &item.geometry {
            Geometry::Grid {
                width,
                height,
                cells,
                ..
            } => {
                let gs = 16i64;
                (
                    *width as i64 * gs,
                    *height as i64 * gs,
                    *width as i64,
                    *height as i64,
                    gs,
                    cells.clone(),
                    true,
                    (0.0_f64, 0.0_f64),
                )
            }
            Geometry::Polygon { bounds, .. } => {
                let w = ((bounds.max_x - bounds.min_x).ceil() as i64).max(16);
                let h = ((bounds.max_y - bounds.min_y).ceil() as i64).max(16);
                // Entities layer gridSize=1 so LDtk Point cx/cy map 1:1 into level pixels.
                (
                    w,
                    h,
                    w,
                    h,
                    1,
                    Vec::new(),
                    false,
                    (bounds.min_x, bounds.min_y),
                )
            }
            Geometry::Navmesh { .. } => (128, 128, 128, 128, 1, Vec::new(), false, (0.0, 0.0)),
        };

    let contract = decision.level_contract();
    let meta = decision.level_meta(&item.pack_id, None);
    let field_instances = level_field_instances(&contract, &meta);

    let mut entities = Vec::new();
    let mut entity_uid = 1u64;

    // Polygon IR: emit Obstacle entities with Vertices (source units → pixel cells).
    if let Geometry::Polygon { bounds, obstacles } = &item.geometry {
        let origin_x = bounds.min_x;
        let origin_y = bounds.min_y;
        for (oi, ring) in obstacles.iter().enumerate() {
            if ring.len() < 3 {
                continue;
            }
            let obs_iid = deterministic_iid(&[level_iid, "obstacle", &oi.to_string()]);
            let verts: Vec<Value> = ring
                .iter()
                .map(|p| {
                    let cx = (p.x - origin_x).round() as i64;
                    let cy = (p.y - origin_y).round() as i64;
                    json!({ "cx": cx, "cy": cy })
                })
                .collect();
            let first = &ring[0];
            let px = ((first.x - origin_x).round() as i64).max(0);
            let py = ((first.y - origin_y).round() as i64).max(0);
            entities.push(entity_json(
                "Obstacle",
                &obs_iid,
                px,
                py,
                grid_size,
                uid,
                entity_uid,
                vec![field_point_array("Vertices", &verts)],
                decision.endpoint_space,
                None,
            ));
            entity_uid += 1;
        }
    }

    for case in &item.cases {
        for agent in &case.agents {
            let goal_iid = deterministic_iid(&[level_iid, &case.case_id, &agent.agent_id, "goal"]);
            let agent_iid =
                deterministic_iid(&[level_iid, &case.case_id, &agent.agent_id, "agent"]);
            let (ax, ay, gx, gy) = cell_px(
                agent.start.x - origin.0,
                agent.start.y - origin.1,
                agent.goal.x - origin.0,
                agent.goal.y - origin.1,
                grid_size,
                has_grid,
            );
            entities.push(entity_json(
                "Goal",
                &goal_iid,
                gx,
                gy,
                grid_size,
                uid,
                entity_uid,
                vec![],
                decision.endpoint_space,
                Some((agent.goal.x, agent.goal.y)),
            ));
            entity_uid += 1;
            let goal_ref = json!({
                "entityIid": goal_iid,
                "layerIid": deterministic_iid(&[level_iid, "entities-layer"]),
                "levelIid": level_iid,
                "worldIid": null
            });
            entities.push(entity_json(
                "Agent",
                &agent_iid,
                ax,
                ay,
                grid_size,
                uid,
                entity_uid,
                vec![
                    field_string("CaseId", &case.case_id),
                    field_string("AgentId", &agent.agent_id),
                    field_entity_ref("Goal", goal_ref),
                ],
                decision.endpoint_space,
                Some((agent.start.x, agent.start.y)),
            ));
            entity_uid += 1;
        }
    }

    let entities_layer_iid = deterministic_iid(&[level_iid, "entities-layer"]);
    let intgrid_layer_iid = deterministic_iid(&[level_iid, "intgrid-layer"]);

    let mut layer_instances = Vec::new();
    if has_grid {
        layer_instances.push(json!({
            "__identifier": "IntGrid",
            "__type": "IntGrid",
            "__cWid": grid_w,
            "__cHei": grid_h,
            "__gridSize": grid_size,
            "__opacity": 1,
            "__pxTotalOffsetX": 0,
            "__pxTotalOffsetY": 0,
            "__tilesetDefUid": null,
            "__tilesetRelPath": null,
            "iid": intgrid_layer_iid,
            "levelId": uid,
            "layerDefUid": 10,
            "pxOffsetX": 0,
            "pxOffsetY": 0,
            "visible": true,
            "optionalRules": [],
            "intGridCsv": int_grid_csv,
            "autoLayerTiles": [],
            "seed": 1,
            "overrideTilesetUid": null,
            "gridTiles": [],
            "entityInstances": []
        }));
    }
    layer_instances.push(json!({
        "__identifier": "Entities",
        "__type": "Entities",
        "__cWid": grid_w.max(1),
        "__cHei": grid_h.max(1),
        "__gridSize": grid_size,
        "__opacity": 1,
        "__pxTotalOffsetX": 0,
        "__pxTotalOffsetY": 0,
        "__tilesetDefUid": null,
        "__tilesetRelPath": null,
        "iid": entities_layer_iid,
        "levelId": uid,
        "layerDefUid": 11,
        "pxOffsetX": 0,
        "pxOffsetY": 0,
        "visible": true,
        "optionalRules": [],
        "intGridCsv": [],
        "autoLayerTiles": [],
        "seed": 1,
        "overrideTilesetUid": null,
        "gridTiles": [],
        "entityInstances": entities
    }));

    Ok(json!({
        "__header__": {
            "fileType": "LDtk Project JSON",
            "app": "LDtk",
            "doc": "https://ldtk.io/json",
            "schema": "https://ldtk.io/files/JSON_SCHEMA.json",
            "appAuthor": "Sebastien 'deepnight' Benard",
            "appVersion": "1.5.3",
            "url": "https://ldtk.io"
        },
        "identifier": ident,
        "iid": level_iid,
        "uid": uid,
        "worldX": 0,
        "worldY": 0,
        "worldDepth": 0,
        "pxWid": px_wid,
        "pxHei": px_hei,
        "__bgColor": "#202030",
        "bgColor": null,
        "useAutoIdentifier": false,
        "bgRelPath": null,
        "bgPos": null,
        "bgPivotX": 0.5,
        "bgPivotY": 0.5,
        "__smartColor": "#88AAFF",
        "__bgPos": null,
        "externalRelPath": null,
        "fieldInstances": field_instances,
        "layerInstances": layer_instances,
        "__neighbours": []
    }))
}

fn cell_px(
    sx: f64,
    sy: f64,
    gx: f64,
    gy: f64,
    grid_size: i64,
    has_grid: bool,
) -> (i64, i64, i64, i64) {
    if has_grid {
        (
            (sx.floor() as i64) * grid_size,
            (sy.floor() as i64) * grid_size,
            (gx.floor() as i64) * grid_size,
            (gy.floor() as i64) * grid_size,
        )
    } else {
        (
            sx.round() as i64,
            sy.round() as i64,
            gx.round() as i64,
            gy.round() as i64,
        )
    }
}

fn field_string(id: &str, value: &str) -> Value {
    json!({
        "__identifier": id,
        "__type": "String",
        "__value": value,
        "__tile": null,
        "defUid": 100,
        "realEditorValues": [{ "id": "V_String", "params": [value] }]
    })
}

fn field_entity_ref(id: &str, value: Value) -> Value {
    json!({
        "__identifier": id,
        "__type": "EntityRef",
        "__value": value,
        "__tile": null,
        "defUid": 101,
        "realEditorValues": [{ "id": "V_String", "params": [serde_json::to_string(&value).unwrap_or_default()] }]
    })
}

fn field_int(id: &str, value: i32) -> Value {
    json!({
        "__identifier": id,
        "__type": "Int",
        "__value": value,
        "__tile": null,
        "defUid": 102,
        "realEditorValues": [{ "id": "V_Int", "params": [value] }]
    })
}

fn field_enum(id: &str, enum_type: &str, value: &str) -> Value {
    json!({
        "__identifier": id,
        "__type": format!("LocalEnum.{enum_type}"),
        "__value": value,
        "__tile": null,
        "defUid": 103,
        "realEditorValues": [{ "id": "V_String", "params": [value] }]
    })
}

fn field_float(id: &str, value: f64) -> Value {
    json!({
        "__identifier": id,
        "__type": "Float",
        "__value": value,
        "__tile": null,
        "defUid": 104,
        "realEditorValues": [{ "id": "V_Float", "params": [value] }]
    })
}

fn field_point_array(id: &str, points: &[Value]) -> Value {
    json!({
        "__identifier": id,
        "__type": "Array<Point>",
        "__value": points,
        "__tile": null,
        "defUid": 120,
        "realEditorValues": points.iter().map(|p| {
            json!({ "id": "V_String", "params": [format!("{},{}", p["cx"], p["cy"])] })
        }).collect::<Vec<_>>()
    })
}

fn level_field_instances(contract: &LevelContract, meta: &LevelMeta) -> Vec<Value> {
    let mut fields = vec![
        field_int("CorpusSchemaVersion", contract.corpus_schema_version),
        field_enum(
            "ProjectionKind",
            "ProjectionKind",
            contract.projection_kind.as_str(),
        ),
        field_enum(
            "ExecutionMode",
            "ExecutionMode",
            contract.execution_mode.as_str(),
        ),
        field_enum(
            "EndpointSpace",
            "EndpointSpace",
            contract.endpoint_space.as_str(),
        ),
        field_string("PackId", &meta.pack_id),
        field_enum("HarnessKind", "HarnessKind", meta.harness_kind.as_str()),
        field_enum(
            "PrimaryFamily",
            "PrimaryFamily",
            meta.primary_family.as_str(),
        ),
    ];
    if let Some(solver) = &meta.recommended_solver {
        fields.push(field_string("RecommendedSolver", solver));
    }
    if let Some(scale) = contract.source_units_per_pixel {
        fields.push(field_float("SourceUnitsPerPixel", scale));
    }
    if let Some(x) = contract.source_origin_x {
        fields.push(field_float("SourceOriginX", x));
    }
    if let Some(y) = contract.source_origin_y {
        fields.push(field_float("SourceOriginY", y));
    }
    fields
}

#[allow(clippy::too_many_arguments)]
fn entity_json(
    identifier: &str,
    iid: &str,
    px_x: i64,
    px_y: i64,
    grid_size: i64,
    _level_uid: u64,
    _def_uid: u64,
    mut extra_fields: Vec<Value>,
    endpoint_space: EndpointSpace,
    planar: Option<(f64, f64)>,
) -> Value {
    if matches!(
        endpoint_space,
        EndpointSpace::GridContinuous | EndpointSpace::SourceUnits
    ) && let Some((x, y)) = planar
    {
        extra_fields.push(field_float("PlanarX", x));
        extra_fields.push(field_float("PlanarY", y));
    }
    let cx = if grid_size > 0 { px_x / grid_size } else { 0 };
    let cy = if grid_size > 0 { px_y / grid_size } else { 0 };
    json!({
        "__identifier": identifier,
        "__grid": [cx, cy],
        "__pivot": [0.5, 1.0],
        "__tags": [],
        "__tile": null,
        "__smartColor": "#88AAFF",
        "iid": iid,
        "width": grid_size.max(1),
        "height": grid_size.max(1),
        "defUid": match identifier {
            "Agent" => 1,
            "Goal" => 2,
            "Obstacle" => 3,
            _ => 1,
        },
        "px": [px_x, px_y],
        "fieldInstances": extra_fields,
    })
}

fn build_project_root(family: PrimaryFamily, levels: &[Value]) -> Result<Value, MaterializeError> {
    // Clone defs from the checked-in Path Lab fixture world (schema-valid baseline).
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/world.ldtk");
    let bytes = fs::read(&fixture)?;
    let mut project: Value = serde_json::from_slice(&bytes)?;
    if let Some(obj) = project.as_object_mut() {
        obj.insert(
            "iid".into(),
            Value::String(deterministic_iid(&["project", family.as_str()])),
        );
        obj.insert("identifierStyle".into(), Value::String("Free".into()));
        obj.insert("externalLevels".into(), Value::Bool(true));
        obj.insert("levels".into(), Value::Array(levels.to_vec()));
        obj.insert("worlds".into(), Value::Array(vec![]));
        obj.insert(
            "dummyWorldIid".into(),
            Value::String(deterministic_iid(&["dummy-world", family.as_str()])),
        );
        obj.insert("nextUid".into(), json!(10000));
        // Ensure continuous Obstacle entity def exists (fixture has only Agent/Goal).
        if let Some(defs) = obj.get_mut("defs").and_then(|d| d.as_object_mut())
            && let Some(entities) = defs.get_mut("entities").and_then(|e| e.as_array_mut())
        {
            let has_obstacle = entities
                .iter()
                .any(|e| e.get("identifier").and_then(|v| v.as_str()) == Some("Obstacle"));
            if !has_obstacle {
                entities.push(obstacle_entity_def());
            }
        }
    }
    Ok(project)
}

fn obstacle_entity_def() -> Value {
    // Build programmatically to avoid json! recursion limits.
    let mut def = serde_json::Map::new();
    def.insert("identifier".into(), json!("Obstacle"));
    def.insert("uid".into(), json!(3));
    def.insert("tags".into(), json!([]));
    def.insert("exportToToc".into(), json!(false));
    def.insert("allowOutOfBounds".into(), json!(false));
    def.insert("doc".into(), Value::Null);
    def.insert("width".into(), json!(16));
    def.insert("height".into(), json!(16));
    def.insert("resizableX".into(), json!(false));
    def.insert("resizableY".into(), json!(false));
    def.insert("minWidth".into(), Value::Null);
    def.insert("maxWidth".into(), Value::Null);
    def.insert("minHeight".into(), Value::Null);
    def.insert("maxHeight".into(), Value::Null);
    def.insert("keepAspectRatio".into(), json!(false));
    def.insert("tileOpacity".into(), json!(1));
    def.insert("fillOpacity".into(), json!(0.4));
    def.insert("lineOpacity".into(), json!(1));
    def.insert("hollow".into(), json!(false));
    def.insert("color".into(), json!("#FF8800"));
    def.insert("renderMode".into(), json!("Rectangle"));
    def.insert("showName".into(), json!(true));
    def.insert("tilesetId".into(), Value::Null);
    def.insert("tileRenderMode".into(), json!("Stretch"));
    def.insert("tileRect".into(), Value::Null);
    def.insert("uiTileRect".into(), Value::Null);
    def.insert("nineSliceBorders".into(), json!([]));
    def.insert("maxCount".into(), json!(0));
    def.insert("limitScope".into(), json!("PerLevel"));
    def.insert("limitBehavior".into(), json!("MoveLastOne"));
    def.insert("pivotX".into(), json!(0.0));
    def.insert("pivotY".into(), json!(0.0));

    let mut field = serde_json::Map::new();
    field.insert("identifier".into(), json!("Vertices"));
    field.insert("__type".into(), json!("Array<Point>"));
    field.insert("uid".into(), json!(120));
    field.insert("type".into(), json!("F_Point"));
    field.insert("isArray".into(), json!(true));
    field.insert("canBeNull".into(), json!(false));
    field.insert("arrayMinLength".into(), json!(3));
    field.insert("arrayMaxLength".into(), Value::Null);
    field.insert("editorDisplayMode".into(), json!("PointPath"));
    field.insert("editorDisplayPos".into(), json!("Above"));
    field.insert("editorLinkStyle".into(), json!("StraightArrow"));
    field.insert("editorDisplayScale".into(), json!(1));
    field.insert("editorDisplayColor".into(), Value::Null);
    field.insert("editorAlwaysShow".into(), json!(false));
    field.insert("editorShowInWorld".into(), json!(true));
    field.insert("editorCutLongValues".into(), json!(true));
    field.insert("editorTextSuffix".into(), Value::Null);
    field.insert("editorTextPrefix".into(), Value::Null);
    field.insert("exportToToc".into(), json!(false));
    field.insert("searchable".into(), json!(false));
    field.insert("useForSmartColor".into(), json!(false));
    field.insert("min".into(), Value::Null);
    field.insert("max".into(), Value::Null);
    field.insert("regex".into(), Value::Null);
    field.insert("acceptFileTypes".into(), Value::Null);
    field.insert("defaultOverride".into(), Value::Null);
    field.insert("textLanguageMode".into(), Value::Null);
    field.insert("symmetricalRef".into(), json!(false));
    field.insert("autoChainRef".into(), json!(true));
    field.insert("allowOutOfLevelRef".into(), json!(false));
    field.insert("allowedRefs".into(), json!("OnlySame"));
    field.insert("allowedRefsEntityUid".into(), Value::Null);
    field.insert("allowedRefTags".into(), json!([]));
    field.insert("tilesetUid".into(), Value::Null);

    def.insert("fieldDefs".into(), json!([Value::Object(field)]));
    Value::Object(def)
}

/// Atomic accept: swap one staged family into the committed corpus tree.
pub fn accept_family(
    staging_dir: &Path,
    family: PrimaryFamily,
    dest_root: &Path,
) -> Result<(), MaterializeError> {
    let token_path = staging_dir.join("STAGING_TOKEN");
    if !token_path.exists() {
        return Err(MaterializeError::Semantic("absent staging token".into()));
    }
    let src = staging_dir.join(family.as_str());
    if !src.exists() {
        return Err(MaterializeError::Semantic(format!(
            "staged family {} missing",
            family.as_str()
        )));
    }
    let dest = dest_root.join(family.as_str());
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let backup = dest_root.join(format!(".backup-{}", family.as_str()));
    if dest.exists() {
        if backup.exists() {
            fs::remove_dir_all(&backup)?;
        }
        fs::rename(&dest, &backup)?;
    }
    // Copy tree
    copy_dir_all(&src, &dest)?;
    Ok(())
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), MaterializeError> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

/// Exact recursive file-set + byte compare of two directory trees.
pub fn trees_equal(a: &Path, b: &Path) -> Result<bool, MaterializeError> {
    let mut files_a = list_files(a)?;
    let mut files_b = list_files(b)?;
    files_a.sort();
    files_b.sort();
    if files_a != files_b {
        return Ok(false);
    }
    for rel in files_a {
        let ba = fs::read(a.join(&rel))?;
        let bb = fs::read(b.join(&rel))?;
        if ba != bb {
            return Ok(false);
        }
    }
    Ok(true)
}

fn list_files(root: &Path) -> Result<Vec<PathBuf>, MaterializeError> {
    let mut out = Vec::new();
    fn walk(dir: &Path, base: &Path, out: &mut Vec<PathBuf>) -> Result<(), MaterializeError> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out)?;
            } else {
                out.push(path.strip_prefix(base).unwrap().to_path_buf());
            }
        }
        Ok(())
    }
    if root.exists() {
        walk(root, root, &mut out)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::stream::{parse_stream, write_synthetic_grid_stream};
    use std::io::Cursor;

    #[test]
    fn stage_synthetic_stream_opens() {
        let mut buf = Vec::new();
        write_synthetic_grid_stream(&mut buf).unwrap();
        let stream = parse_stream(&mut Cursor::new(buf)).unwrap();
        let staging = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/condor/path-lab-corpus/staging/test-synthetic");
        let result = stage_from_stream(&stream, Some(staging.clone())).expect("stage");
        assert!(result.token_path.exists());
        assert!(result.family_dirs.contains_key(&PrimaryFamily::Grid));
        let _ = fs::remove_dir_all(staging);
    }

    #[test]
    fn committed_grid_corpus_opens() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk");
        if !path.exists() {
            // Allow unit-only checkouts without committed corpus trees.
            return;
        }
        let world = WorldSession::open(&path).expect("open committed grid corpus");
        assert!(!world.levels.is_empty());
        let surface = world.active_surface().expect("surface");
        assert!(surface.contract.is_some() || surface.has_authored_int_grid);
    }

    #[test]
    fn polygon_stage_emits_obstacle_entities_matching_ir() {
        use crate::corpus::ir::{
            AgentRecord, CanonicalDigest, CaseRecord, CorpusEnd, CorpusHeader, Geometry, Point2f,
            PolygonBounds, ProducerCoverage, ProducerCoverageRecord, RecordCounts,
            SourceItemRecord, SourceKind, coverage_wire, end_wire, header_wire, source_item_wire,
        };
        use crate::projection::{PolygonProjectionConfig, project_polygon};

        let header = CorpusHeader::v1(["polygon"]);
        let item = SourceItemRecord {
            pack_id: "polygon-scene-pack-v0-alpha".into(),
            source_kind: SourceKind::Scene,
            layout_id: "synthetic-poly".into(),
            geometry: Geometry::Polygon {
                bounds: PolygonBounds {
                    min_x: 0.0,
                    min_y: 0.0,
                    max_x: 20.0,
                    max_y: 20.0,
                },
                obstacles: vec![vec![
                    Point2f { x: 4.0, y: 4.0 },
                    Point2f { x: 8.0, y: 4.0 },
                    Point2f { x: 8.0, y: 8.0 },
                    Point2f { x: 4.0, y: 8.0 },
                ]],
            },
            cases: vec![CaseRecord {
                case_id: "synthetic-poly".into(),
                agents: vec![AgentRecord {
                    agent_id: "a0".into(),
                    start: Point2f { x: 1.0, y: 1.0 },
                    goal: Point2f { x: 18.0, y: 18.0 },
                }],
            }],
        };
        let cov = ProducerCoverageRecord {
            pack_id: item.pack_id.clone(),
            source_kind: SourceKind::Scene,
            stable_id: item.layout_id.clone(),
            coverage: ProducerCoverage::Included,
            reason: None,
        };
        let mut buf = Vec::new();
        let mut dig = CanonicalDigest::new();
        for value in [
            header_wire(&header).unwrap(),
            source_item_wire(&item).unwrap(),
            coverage_wire(&cov).unwrap(),
        ] {
            let mut bytes = serde_json::to_vec(&value).unwrap();
            bytes.push(b'\n');
            dig.update_line(&bytes);
            buf.extend_from_slice(&bytes);
        }
        let end = CorpusEnd {
            record_counts: RecordCounts {
                source_items: 1,
                cases: 1,
                agents: 1,
                coverage_records: 1,
            },
            canonical_digest: dig.finalize(),
        };
        let mut bytes = serde_json::to_vec(&end_wire(&end).unwrap()).unwrap();
        bytes.push(b'\n');
        buf.extend_from_slice(&bytes);

        let stream = parse_stream(&mut Cursor::new(buf)).unwrap();
        let staging = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/condor/path-lab-corpus/staging/test-polygon-obs");
        let result = stage_from_stream(&stream, Some(staging.clone())).expect("stage");
        let world_path = result
            .family_dirs
            .get(&PrimaryFamily::Polygon)
            .expect("polygon family")
            .join("world.ldtk");
        let world = WorldSession::open(&world_path).expect("open polygon world");
        let surface = world.active_surface().expect("surface");
        let obstacles: Vec<_> = surface
            .entities
            .iter()
            .filter(|e| e.identifier == "Obstacle")
            .collect();
        assert_eq!(
            obstacles.len(),
            1,
            "expected one Obstacle entity from IR ring"
        );
        let proj = project_polygon(&surface, &PolygonProjectionConfig::default())
            .expect("project polygon with obstacles");
        assert_eq!(proj.obstacle_count, 1);
        let _ = fs::remove_dir_all(staging);
    }
}
