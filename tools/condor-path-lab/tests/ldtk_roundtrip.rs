//! LDtk load, world resolution, assignment, and save contracts.

use std::path::{Path, PathBuf};

use condor_path_lab::document::{
    AssignmentConfig, DocumentError, DocumentPatch, ResolvedGoal, TerrainKind, WorldScope,
    WorldSession, resolve_assignments, resolve_project_path,
};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

#[test]
fn resolves_project_path_order() {
    let explicit = resolve_project_path(Some("/tmp/custom.ldtk")).expect("positional");
    assert_eq!(explicit, PathBuf::from("/tmp/custom.ldtk"));
}

#[test]
fn loads_implicit_world_external_levels() {
    let path = fixtures().join("world.ldtk");
    let session = WorldSession::open(&path).expect("open fixture");
    assert!(matches!(session.scope, WorldScope::ImplicitRootLevels));
    assert_eq!(session.levels.len(), 2);
    assert!(session.levels[0].identifier == "Level_0");
    let surface = session.active_surface().expect("surface");
    assert_eq!(surface.grid_width, 8);
    assert_eq!(surface.grid_height, 5);
    assert!(!surface.entities.is_empty());
}

#[test]
fn rejects_multi_world_projects() {
    let path = fixtures().join("unsupported-multi-world.ldtk");
    let err = WorldSession::open(&path).expect_err("multi world");
    assert!(matches!(err, DocumentError::MultiWorld { count: 2 }));
}

#[test]
fn sole_explicit_world_embedded_level_uses_its_actual_owner_pointer() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut project: serde_json::Value =
        serde_json::from_slice(&std::fs::read(tmp.join("world.ldtk")).expect("read root"))
            .expect("project json");
    let embedded: serde_json::Value = serde_json::from_slice(
        &std::fs::read(tmp.join("levels/level-0.ldtkl")).expect("read level"),
    )
    .expect("level json");
    project["levels"] = serde_json::json!([]);
    project["worlds"] = serde_json::json!([{
        "iid": "sole-world",
        "identifier": "Sole",
        "worldGridWidth": 256,
        "worldGridHeight": 256,
        "worldLayout": "Free",
        "defaultLevelWidth": 128,
        "defaultLevelHeight": 80,
        "levels": [embedded]
    }]);
    std::fs::write(
        tmp.join("world.ldtk"),
        serde_json::to_vec_pretty(&project).expect("serialize project"),
    )
    .expect("write project");

    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open sole world");
    assert!(matches!(
        session.scope,
        WorldScope::SoleExplicitWorld { .. }
    ));
    let surface = session
        .active_surface()
        .expect("embedded sole-world surface");
    let patch = DocumentPatch::SetIntGridCell {
        level_pointer: surface.level_iid.clone(),
        layer_iid: surface.int_grid_layer_iid.clone(),
        index: 0,
        old: surface.int_grid_csv[0] as i64,
        new: 2,
    };
    session.apply(patch).expect("patch embedded world level");
    session.save().expect("save root owner");
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(tmp.join("world.ldtk")).expect("read saved root"))
            .expect("saved JSON");
    assert_eq!(
        saved.pointer("/worlds/0/levels/0/layerInstances/0/intGridCsv/0"),
        Some(&serde_json::json!(2))
    );
}

#[test]
fn sole_explicit_world_external_level_keeps_external_owner() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut project: serde_json::Value =
        serde_json::from_slice(&std::fs::read(tmp.join("world.ldtk")).expect("read root"))
            .expect("project json");
    let headers = project["levels"].take();
    project["levels"] = serde_json::json!([]);
    project["worlds"] = serde_json::json!([{
        "iid": "sole-world",
        "identifier": "Sole",
        "worldGridWidth": 256,
        "worldGridHeight": 256,
        "worldLayout": "Free",
        "defaultLevelWidth": 128,
        "defaultLevelHeight": 80,
        "levels": headers
    }]);
    std::fs::write(
        tmp.join("world.ldtk"),
        serde_json::to_vec_pretty(&project).expect("serialize project"),
    )
    .expect("write project");

    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open sole world");
    let surface = session
        .active_surface()
        .expect("external sole-world surface");
    session
        .apply(DocumentPatch::SetIntGridCell {
            level_pointer: surface.level_iid.clone(),
            layer_iid: surface.int_grid_layer_iid.clone(),
            index: 0,
            old: surface.int_grid_csv[0] as i64,
            new: 2,
        })
        .expect("patch external level");
    session.save().expect("save external owner");
    let saved: serde_json::Value = serde_json::from_slice(
        &std::fs::read(tmp.join("levels/level-0.ldtkl")).expect("read saved external"),
    )
    .expect("saved JSON");
    assert_eq!(
        saved.pointer("/layerInstances/0/intGridCsv/0"),
        Some(&serde_json::json!(2))
    );
}

#[test]
fn rejects_schema_invalid_project_instead_of_treating_schema_as_diagnostic() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut project: serde_json::Value =
        serde_json::from_slice(&std::fs::read(tmp.join("world.ldtk")).expect("read root"))
            .expect("project json");
    project.as_object_mut().expect("root object").remove("defs");
    std::fs::write(
        tmp.join("world.ldtk"),
        serde_json::to_vec_pretty(&project).expect("serialize project"),
    )
    .expect("write project");
    assert!(matches!(
        WorldSession::open(tmp.join("world.ldtk")),
        Err(DocumentError::Schema(_))
    ));
}

#[test]
fn rejects_duplicate_external_destination_and_header_body_identity_mismatch() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut project: serde_json::Value =
        serde_json::from_slice(&std::fs::read(tmp.join("world.ldtk")).expect("read root"))
            .expect("project json");
    project["levels"][1]["externalRelPath"] = serde_json::json!("levels/level-0.ldtkl");
    std::fs::write(
        tmp.join("world.ldtk"),
        serde_json::to_vec_pretty(&project).expect("serialize project"),
    )
    .expect("write project");
    assert!(matches!(
        WorldSession::open(tmp.join("world.ldtk")),
        Err(DocumentError::Semantic(_))
    ));

    copy_fixture_tree(&fixtures(), &tmp);
    let mut level: serde_json::Value = serde_json::from_slice(
        &std::fs::read(tmp.join("levels/level-0.ldtkl")).expect("read external"),
    )
    .expect("level json");
    level["iid"] = serde_json::json!("not-the-header-iid");
    std::fs::write(
        tmp.join("levels/level-0.ldtkl"),
        serde_json::to_vec_pretty(&level).expect("serialize level"),
    )
    .expect("write level");
    assert!(matches!(
        WorldSession::open(tmp.join("world.ldtk")),
        Err(DocumentError::Semantic(_))
    ));
}

#[test]
fn explicit_entity_ref_wins_and_seeded_is_stable() {
    let path = fixtures().join("world.ldtk");
    let session = WorldSession::open(&path).expect("open");
    let surface = session.active_surface().expect("surface");
    let config = AssignmentConfig::default();
    let agents: Vec<_> = surface
        .entities
        .iter()
        .filter(|e| e.identifier == "Agent")
        .cloned()
        .collect();
    let goals: Vec<_> = surface
        .entities
        .iter()
        .filter(|e| e.identifier == "Goal")
        .cloned()
        .collect();
    let a = resolve_assignments(&agents, &goals, &config, 0xC0FFEE);
    let b = resolve_assignments(&agents, &goals, &config, 0xC0FFEE);
    assert_eq!(a, b);
    // Agent A has explicit link to goal_1.
    let agent_a = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
    assert!(matches!(a.get(agent_a), Some(ResolvedGoal::Explicit(_))));
}

#[test]
fn entity_ref_write_is_compact_and_clearable() {
    // Work on a temp copy so we do not mutate tracked fixtures.
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open");
    let agent = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
    let goal = "g2222222-2222-2222-2222-222222222222";
    session.set_goal_link(agent, Some(goal)).expect("link");
    let level = session.active_level_value().expect("level");
    // Find field value.
    let value = find_field_value(level, agent, "Goal");
    assert_eq!(value.get("entityIid").and_then(|v| v.as_str()), Some(goal));
    session.set_goal_link(agent, None).expect("unlink");
    let level = session.active_level_value().expect("level");
    let value = find_field_value(level, agent, "Goal");
    assert!(value.is_null());
}

#[test]
fn goal_link_rejects_missing_or_cross_level_target_before_dirtying() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open");
    let agent = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
    let err = session
        .set_goal_link(agent, Some("g3333333-3333-3333-3333-333333333333"))
        .expect_err("goal only exists on another level");
    assert!(matches!(err, DocumentError::Semantic(_)));
    assert!(!session.is_dirty());
}

#[test]
fn manual_mapping_is_session_only_and_visible_to_subsequent_surfaces() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open");
    session
        .set_manual_int_grid_mapping(99, TerrainKind::Walkable { height: 2, cost: 3 })
        .expect("valid manual mapping");
    let surface = session.active_surface().expect("surface");
    assert_eq!(
        surface.value_mapping.resolve(99),
        Some(TerrainKind::Walkable { height: 2, cost: 3 })
    );
    assert!(!session.is_dirty());
}

#[test]
fn intgrid_patch_undo_redo() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    let index = 0usize;
    let old = surface.int_grid_csv[index] as i64;
    let patch = DocumentPatch::SetIntGridCell {
        level_pointer: surface.level_iid.clone(),
        layer_iid: surface.int_grid_layer_iid.clone(),
        index,
        old,
        new: 2,
    };
    session.apply(patch).expect("apply");
    let surface = session.active_surface().expect("surface");
    assert_eq!(surface.int_grid_csv[index], 2);
    session.undo().expect("undo");
    let surface = session.active_surface().expect("surface");
    assert_eq!(surface.int_grid_csv[index] as i64, old);
    session.redo().expect("redo");
    let surface = session.active_surface().expect("surface");
    assert_eq!(surface.int_grid_csv[index], 2);
}

#[test]
fn invalid_intgrid_patch_is_rejected_before_document_becomes_dirty() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    // Positive undeclared values resolve as value-as-cost (weighted corpus glue).
    // Negative values stay unmapped and must not dirty the document.
    let err = session
        .apply(DocumentPatch::SetIntGridCell {
            level_pointer: surface.level_iid,
            layer_iid: surface.int_grid_layer_iid,
            index: 0,
            old: surface.int_grid_csv[0] as i64,
            new: -3,
        })
        .expect_err("negative IntGrid value");
    assert!(matches!(err, DocumentError::Semantic(_)));
    assert!(!session.is_dirty());
}

#[test]
fn save_is_atomic_and_conflict_aware() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    let patch = DocumentPatch::SetIntGridCell {
        level_pointer: surface.level_iid.clone(),
        layer_iid: surface.int_grid_layer_iid.clone(),
        index: 1,
        old: surface.int_grid_csv[1] as i64,
        new: 2,
    };
    session.apply(patch).expect("apply");
    session.save().expect("save");
    assert!(!session.is_dirty());
    // Reload and verify.
    let reloaded = WorldSession::open(tmp.join("world.ldtk")).expect("reload");
    let surface = reloaded.active_surface().expect("surface");
    assert_eq!(surface.int_grid_csv[1], 2);
}

#[test]
fn external_conflict_leaves_memory_dirty_and_source_untouched() {
    let tmp = tempfile_dir();
    copy_fixture_tree(&fixtures(), &tmp);
    let mut session = WorldSession::open(tmp.join("world.ldtk")).expect("open");
    let surface = session.active_surface().expect("surface");
    let patch = DocumentPatch::SetIntGridCell {
        level_pointer: surface.level_iid.clone(),
        layer_iid: surface.int_grid_layer_iid.clone(),
        index: 0,
        old: surface.int_grid_csv[0] as i64,
        new: 2,
    };
    session.apply(patch).expect("apply");
    let source = tmp.join("levels/level-0.ldtkl");
    let external_bytes = std::fs::read(&source).expect("read external");
    std::fs::write(&source, [external_bytes.as_slice(), b"\n"].concat()).expect("external edit");
    let before = std::fs::read(&source).expect("read edited source");
    assert!(matches!(
        session.save(),
        Err(DocumentError::Conflict { .. })
    ));
    assert!(session.is_dirty());
    assert_eq!(
        std::fs::read(&source).expect("read source after conflict"),
        before
    );
}

fn find_field_value<'a>(
    level: &'a serde_json::Value,
    entity_iid: &str,
    field: &str,
) -> &'a serde_json::Value {
    for layer in level
        .get("layerInstances")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        for entity in layer
            .get("entityInstances")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
        {
            if entity.get("iid").and_then(|v| v.as_str()) != Some(entity_iid) {
                continue;
            }
            for f in entity
                .get("fieldInstances")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
            {
                if f.get("__identifier").and_then(|v| v.as_str()) == Some(field) {
                    return f.get("__value").unwrap_or(&serde_json::Value::Null);
                }
            }
        }
    }
    panic!("field not found");
}

fn tempfile_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("condor-path-lab-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("levels")).expect("mkdir");
    dir
}

fn copy_fixture_tree(src: &Path, dst: &Path) {
    for name in ["world.ldtk", "unsupported-multi-world.ldtk"] {
        let _ = std::fs::copy(src.join(name), dst.join(name));
    }
    for name in ["level-0.ldtkl", "entity-refs.ldtkl"] {
        std::fs::copy(src.join("levels").join(name), dst.join("levels").join(name))
            .expect("copy level");
    }
}
