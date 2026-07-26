//! Emit Path Lab corpus IR v1 on stdout from public harness loaders only.
//!
//! Build-time handoff only. No LDtk, no Path Lab dependency. Diagnostics go to
//! stderr. Incomplete enumeration is a dedicated emit error (not [`CorpusError`]).

use std::collections::BTreeMap;
use std::io::{self, Write};

use condor_grid::{Cell, Grid, Point};
use serde::Serialize;
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::CorpusError;
use crate::any_angle::{
    load_any_angle_baseline_corpus_v2, load_any_angle_correctness_pack,
    load_any_angle_hand_authored_benchmark,
};
use crate::benchmark_scenario_pack::{
    BenchmarkScenario, load_atlas_scenario_pack, load_community_benchmark_derived_scenario_pack,
    load_scenario_pack, load_story_grid_lab_pack, load_story_weighted_lab_pack,
    load_weighted_scenario_pack,
};
use crate::flow_field::load_flow_field_story_pack;
use crate::mapf::load_mapf_fixture_pack;
use crate::navmesh::{
    load_dynamic_navmesh_update_trace_pack, load_navmesh_exact_discriminator_pack,
    load_navmesh_fixture_pack, load_practical_navmesh_fixture_pack,
};
use crate::polygonal::{load_polygon_scene_pack, load_polygon_scene_stress_pack};
use crate::replanning::{
    load_interpolated_fallback_replan_trace_pack, load_interpolated_moving_goal_replan_trace_pack,
    load_interpolated_partial_path_replan_trace_pack, load_interpolated_replan_trace_pack,
    load_replan_story_pack, load_replan_trace_pack,
};

/// IR schema id (duplicated from Path Lab; no shared crate).
pub const IR_SCHEMA_ID: &str = "condor-path-lab-corpus-ir";
/// IR version.
pub const IR_VERSION: u32 = 1;

/// Emitter failures independent of fixture [`CorpusError`].
#[derive(Debug, Error)]
pub enum EmitError {
    #[error("corpus load: {0}")]
    Load(#[from] CorpusError),
    #[error("emit incomplete: {0}")]
    Incomplete(String),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("io: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, Serialize)]
struct WireHeader {
    record_type: &'static str,
    schema: &'static str,
    version: u32,
    selection: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct WireSourceItem {
    record_type: &'static str,
    pack_id: String,
    source_kind: String,
    layout_id: String,
    geometry: WireGeometry,
    cases: Vec<WireCase>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum WireGeometry {
    Grid {
        width: u32,
        height: u32,
        cells: Vec<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cost_model: Option<String>,
    },
    Polygon {
        bounds: WireBounds,
        obstacles: Vec<Vec<WirePoint>>,
    },
    Navmesh {
        cells: serde_json::Value,
        portals: serde_json::Value,
    },
}

#[derive(Debug, Clone, Serialize)]
struct WireBounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

#[derive(Debug, Clone, Copy, Serialize)]
struct WirePoint {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Serialize)]
struct WireCase {
    case_id: String,
    agents: Vec<WireAgent>,
}

#[derive(Debug, Clone, Serialize)]
struct WireAgent {
    agent_id: String,
    start: WirePoint,
    goal: WirePoint,
}

#[derive(Debug, Clone, Serialize)]
struct WireCoverage {
    record_type: &'static str,
    pack_id: String,
    source_kind: String,
    stable_id: String,
    coverage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct WireEnd {
    record_type: &'static str,
    record_counts: WireCounts,
    canonical_digest: String,
}

#[derive(Debug, Clone, Serialize)]
struct WireCounts {
    source_items: u32,
    cases: u32,
    agents: u32,
    coverage_records: u32,
}

/// Emit the full in-scope corpus IR for `selection` (family names or `all`).
pub fn emit_path_lab_corpus(
    selection: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), EmitError> {
    let select_all = selection.is_empty() || selection.iter().any(|s| s == "all");
    let wants = |family: &str| select_all || selection.iter().any(|s| s == family);

    let mut items: Vec<WireSourceItem> = Vec::new();
    let mut coverage: Vec<WireCoverage> = Vec::new();

    if wants("grid") {
        emit_grid_wave(&mut items, &mut coverage, err)?;
    }
    if wants("any-angle") {
        emit_any_angle_wave(&mut items, &mut coverage, err)?;
    }
    if wants("polygon") {
        emit_polygon_wave(&mut items, &mut coverage, err)?;
    }
    if wants("navmesh") {
        emit_navmesh_wave(&mut items, &mut coverage, err)?;
    }
    if wants("mapf") {
        emit_mapf_wave(&mut items, &mut coverage, err)?;
    }
    if wants("replanning") {
        emit_replanning_wave(&mut items, &mut coverage, err)?;
    }

    // Deterministic stream order
    items.sort_by(|a, b| (&a.pack_id, &a.layout_id).cmp(&(&b.pack_id, &b.layout_id)));
    coverage.sort_by(|a, b| (&a.pack_id, &a.stable_id).cmp(&(&b.pack_id, &b.stable_id)));

    let header = WireHeader {
        record_type: "header",
        schema: IR_SCHEMA_ID,
        version: IR_VERSION,
        selection: if select_all {
            vec!["all".into()]
        } else {
            selection.to_vec()
        },
    };

    let mut digest = Sha256::new();
    let mut counts = WireCounts {
        source_items: 0,
        cases: 0,
        agents: 0,
        coverage_records: 0,
    };

    write_record(out, &mut digest, &header)?;
    for item in &items {
        counts.source_items += 1;
        counts.cases += item.cases.len() as u32;
        counts.agents += item
            .cases
            .iter()
            .map(|c| c.agents.len() as u32)
            .sum::<u32>();
        write_record(out, &mut digest, item)?;
    }
    for cov in &coverage {
        counts.coverage_records += 1;
        write_record(out, &mut digest, cov)?;
    }

    // Every source item must have coverage
    let mut cov_ids: BTreeMap<(String, String), ()> = BTreeMap::new();
    for c in &coverage {
        cov_ids.insert((c.pack_id.clone(), c.stable_id.clone()), ());
    }
    for item in &items {
        if !cov_ids.contains_key(&(item.pack_id.clone(), item.layout_id.clone())) {
            return Err(EmitError::Incomplete(format!(
                "missing producer coverage for {}/{}",
                item.pack_id, item.layout_id
            )));
        }
    }

    let end = WireEnd {
        record_type: "end",
        record_counts: counts,
        canonical_digest: format!("sha256:{:x}", digest.finalize()),
    };
    // Footer not included in digest
    let line = serde_json::to_vec(&end)?;
    out.write_all(&line)?;
    out.write_all(b"\n")?;
    writeln!(
        err,
        "emit_path_lab_corpus: items={} cases={} agents={} coverage={}",
        end.record_counts.source_items,
        end.record_counts.cases,
        end.record_counts.agents,
        end.record_counts.coverage_records
    )?;
    Ok(())
}

fn write_record<T: Serialize>(
    out: &mut dyn Write,
    digest: &mut Sha256,
    value: &T,
) -> Result<(), EmitError> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    digest.update(&bytes);
    out.write_all(&bytes)?;
    Ok(())
}

fn grid_to_cells(grid: &Grid) -> Vec<i32> {
    let mut cells = Vec::with_capacity(grid.cell_count());
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let p = Point::new(x, y);
            let code = match grid.cell(p) {
                Some(Cell::Blocked) => 1,
                Some(Cell::Open) => {
                    let cost = grid.traversal_cost(p).unwrap_or(1);
                    if cost <= 1 {
                        0
                    } else {
                        // Weighted class: encode cost as positive value ≥2
                        cost as i32
                    }
                }
                None => 1,
            };
            cells.push(code);
        }
    }
    cells
}

fn scenario_item(pack_id: &str, s: &BenchmarkScenario) -> WireSourceItem {
    WireSourceItem {
        record_type: "source_item",
        pack_id: pack_id.into(),
        source_kind: "scenario".into(),
        layout_id: s.scenario_id.clone(),
        geometry: WireGeometry::Grid {
            width: s.width as u32,
            height: s.height as u32,
            cells: grid_to_cells(&s.grid),
            cost_model: Some(s.cost_model.clone()),
        },
        cases: vec![WireCase {
            case_id: s.scenario_id.clone(),
            agents: vec![WireAgent {
                agent_id: "a0".into(),
                start: WirePoint {
                    x: s.request.start.x as f64,
                    y: s.request.start.y as f64,
                },
                goal: WirePoint {
                    x: s.request.goal.x as f64,
                    y: s.request.goal.y as f64,
                },
            }],
        }],
    }
}

/// Story packs: group by map_id after verifying shared layout hash.
fn story_items(
    pack_id: &str,
    scenarios: &[BenchmarkScenario],
) -> Result<Vec<WireSourceItem>, EmitError> {
    let mut by_map: BTreeMap<String, Vec<&BenchmarkScenario>> = BTreeMap::new();
    for s in scenarios {
        let map_id = s.map_id.clone().unwrap_or_else(|| s.scenario_id.clone());
        by_map.entry(map_id).or_default().push(s);
    }
    let mut out = Vec::new();
    for (map_id, group) in by_map {
        let first = group[0];
        let cells = grid_to_cells(&first.grid);
        for other in &group[1..] {
            let other_cells = grid_to_cells(&other.grid);
            if other_cells != cells || other.width != first.width || other.height != first.height {
                return Err(EmitError::Incomplete(format!(
                    "map_id {map_id} geometry mismatch between {} and {}",
                    first.scenario_id, other.scenario_id
                )));
            }
        }
        let cases = group
            .iter()
            .map(|s| WireCase {
                case_id: s.scenario_id.clone(),
                agents: vec![WireAgent {
                    agent_id: "a0".into(),
                    start: WirePoint {
                        x: s.request.start.x as f64,
                        y: s.request.start.y as f64,
                    },
                    goal: WirePoint {
                        x: s.request.goal.x as f64,
                        y: s.request.goal.y as f64,
                    },
                }],
            })
            .collect();
        out.push(WireSourceItem {
            record_type: "source_item",
            pack_id: pack_id.into(),
            source_kind: "scenario".into(),
            layout_id: map_id,
            geometry: WireGeometry::Grid {
                width: first.width as u32,
                height: first.height as u32,
                cells,
                cost_model: Some(first.cost_model.clone()),
            },
            cases,
        });
    }
    Ok(out)
}

fn push_included(coverage: &mut Vec<WireCoverage>, pack_id: &str, kind: &str, stable_id: &str) {
    coverage.push(WireCoverage {
        record_type: "producer_coverage",
        pack_id: pack_id.into(),
        source_kind: kind.into(),
        stable_id: stable_id.into(),
        coverage: "included".into(),
        reason: None,
    });
}

fn emit_grid_wave(
    items: &mut Vec<WireSourceItem>,
    coverage: &mut Vec<WireCoverage>,
    err: &mut dyn Write,
) -> Result<(), EmitError> {
    for (name, load) in [
        ("uniform", load_scenario_pack as fn() -> Result<_, _>),
        ("weighted", load_weighted_scenario_pack),
        ("atlas", load_atlas_scenario_pack),
        ("community", load_community_benchmark_derived_scenario_pack),
    ] {
        let pack = load().map_err(EmitError::from)?;
        writeln!(
            err,
            "loaded {name} pack_id={} n={}",
            pack.pack_id,
            pack.scenarios.len()
        )?;
        for s in &pack.scenarios {
            items.push(scenario_item(&pack.pack_id, s));
            push_included(coverage, &pack.pack_id, "scenario", &s.scenario_id);
        }
    }

    let story = load_story_grid_lab_pack()?;
    writeln!(
        err,
        "loaded story-grid pack_id={} n={}",
        story.pack_id,
        story.scenarios.len()
    )?;
    let story_grouped = story_items(&story.pack_id, &story.scenarios)?;
    for item in &story_grouped {
        // Coverage at case grain for story queries
        for case in &item.cases {
            push_included(coverage, &story.pack_id, "scenario", &case.case_id);
        }
    }
    // Also cover layout identities
    for item in &story_grouped {
        push_included(coverage, &story.pack_id, "map", &item.layout_id);
    }
    items.extend(story_grouped);

    let wstory = load_story_weighted_lab_pack()?;
    let w_items = story_items(&wstory.pack_id, &wstory.scenarios)?;
    for item in &w_items {
        for case in &item.cases {
            push_included(coverage, &wstory.pack_id, "scenario", &case.case_id);
        }
        push_included(coverage, &wstory.pack_id, "map", &item.layout_id);
    }
    items.extend(w_items);

    let flow = load_flow_field_story_pack()?;
    let mut by_map: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for s in &flow.scenarios {
        by_map.entry(s.map_id.clone()).or_default().push(s);
    }
    for (map_id, group) in by_map {
        let first = group[0];
        let cells = grid_to_cells(&first.grid);
        let cases = group
            .iter()
            .map(|s| WireCase {
                case_id: s.scenario_id.clone(),
                agents: s
                    .agent_starts
                    .iter()
                    .enumerate()
                    .map(|(i, start)| WireAgent {
                        agent_id: format!("a{i}"),
                        start: WirePoint {
                            x: start.x as f64,
                            y: start.y as f64,
                        },
                        goal: WirePoint {
                            x: s.goal.x as f64,
                            y: s.goal.y as f64,
                        },
                    })
                    .collect(),
            })
            .collect::<Vec<_>>();
        for case in &cases {
            push_included(coverage, &flow.pack_id, "scenario", &case.case_id);
        }
        push_included(coverage, &flow.pack_id, "map", &map_id);
        items.push(WireSourceItem {
            record_type: "source_item",
            pack_id: flow.pack_id.clone(),
            source_kind: "scenario".into(),
            layout_id: map_id,
            geometry: WireGeometry::Grid {
                width: first.width as u32,
                height: first.height as u32,
                cells,
                cost_model: Some("unit".into()),
            },
            cases,
        });
    }
    Ok(())
}

fn emit_any_angle_wave(
    items: &mut Vec<WireSourceItem>,
    coverage: &mut Vec<WireCoverage>,
    err: &mut dyn Write,
) -> Result<(), EmitError> {
    let correctness = load_any_angle_correctness_pack()?;
    writeln!(
        err,
        "any-angle correctness n={}",
        correctness.scenarios.len()
    )?;
    for s in &correctness.scenarios {
        items.push(WireSourceItem {
            record_type: "source_item",
            pack_id: correctness.pack_id.clone(),
            source_kind: "scenario".into(),
            layout_id: s.scenario_id.clone(),
            geometry: WireGeometry::Grid {
                width: s.grid.width() as u32,
                height: s.grid.height() as u32,
                cells: grid_to_cells(&s.grid),
                cost_model: Some("occupancy".into()),
            },
            cases: vec![WireCase {
                case_id: s.scenario_id.clone(),
                agents: vec![WireAgent {
                    agent_id: "a0".into(),
                    start: WirePoint {
                        x: s.request.start.x,
                        y: s.request.start.y,
                    },
                    goal: WirePoint {
                        x: s.request.goal.x,
                        y: s.request.goal.y,
                    },
                }],
            }],
        });
        push_included(coverage, &correctness.pack_id, "scenario", &s.scenario_id);
    }

    for pack in [
        load_any_angle_hand_authored_benchmark()?,
        load_any_angle_baseline_corpus_v2()?,
    ] {
        for s in &pack.scenarios {
            items.push(WireSourceItem {
                record_type: "source_item",
                pack_id: pack.pack_id.clone(),
                source_kind: "scenario".into(),
                layout_id: s.scenario_id.clone(),
                geometry: WireGeometry::Grid {
                    width: s.grid.width() as u32,
                    height: s.grid.height() as u32,
                    cells: grid_to_cells(&s.grid),
                    cost_model: Some("occupancy".into()),
                },
                cases: vec![WireCase {
                    case_id: s.scenario_id.clone(),
                    agents: vec![WireAgent {
                        agent_id: "a0".into(),
                        start: WirePoint {
                            x: s.request.start.x,
                            y: s.request.start.y,
                        },
                        goal: WirePoint {
                            x: s.request.goal.x,
                            y: s.request.goal.y,
                        },
                    }],
                }],
            });
            push_included(coverage, &pack.pack_id, "scenario", &s.scenario_id);
        }
    }
    Ok(())
}

fn emit_polygon_wave(
    items: &mut Vec<WireSourceItem>,
    coverage: &mut Vec<WireCoverage>,
    err: &mut dyn Write,
) -> Result<(), EmitError> {
    for pack in [
        load_polygon_scene_pack()?,
        load_polygon_scene_stress_pack()?,
    ] {
        writeln!(err, "polygon pack {} n={}", pack.pack_id, pack.scenes.len())?;
        for scene in &pack.scenes {
            let wb = &scene.scene.world_bounds;
            let bounds = WireBounds {
                min_x: wb.min.x,
                min_y: wb.min.y,
                max_x: wb.max.x,
                max_y: wb.max.y,
            };
            let obstacles = scene
                .scene
                .obstacles
                .iter()
                .map(|poly| {
                    poly.vertices()
                        .iter()
                        .map(|p| WirePoint { x: p.x, y: p.y })
                        .collect()
                })
                .collect();
            items.push(WireSourceItem {
                record_type: "source_item",
                pack_id: pack.pack_id.clone(),
                source_kind: "scene".into(),
                layout_id: scene.scene_id.clone(),
                geometry: WireGeometry::Polygon { bounds, obstacles },
                cases: vec![WireCase {
                    case_id: scene.scene_id.clone(),
                    agents: vec![WireAgent {
                        agent_id: "a0".into(),
                        start: WirePoint {
                            x: scene.request.start.x,
                            y: scene.request.start.y,
                        },
                        goal: WirePoint {
                            x: scene.request.goal.x,
                            y: scene.request.goal.y,
                        },
                    }],
                }],
            });
            push_included(coverage, &pack.pack_id, "scene", &scene.scene_id);
        }
    }
    Ok(())
}

fn emit_navmesh_wave(
    items: &mut Vec<WireSourceItem>,
    coverage: &mut Vec<WireCoverage>,
    err: &mut dyn Write,
) -> Result<(), EmitError> {
    for pack in [
        load_navmesh_fixture_pack()?,
        load_practical_navmesh_fixture_pack()?,
    ] {
        writeln!(
            err,
            "navmesh pack {} n={}",
            pack.pack_id,
            pack.fixtures.len()
        )?;
        for f in &pack.fixtures {
            // Encode mesh as opaque JSON for IR; materializer may defer if unrepresentable
            let cells = serde_json::json!({ "fixture_id": f.fixture_id });
            let portals = serde_json::json!([]);
            items.push(WireSourceItem {
                record_type: "source_item",
                pack_id: pack.pack_id.clone(),
                source_kind: "fixture".into(),
                layout_id: f.fixture_id.clone(),
                geometry: WireGeometry::Navmesh { cells, portals },
                cases: vec![WireCase {
                    case_id: f.fixture_id.clone(),
                    agents: vec![WireAgent {
                        agent_id: "a0".into(),
                        start: WirePoint {
                            x: f.query.start.x,
                            y: f.query.start.y,
                        },
                        goal: WirePoint {
                            x: f.query.goal.x,
                            y: f.query.goal.y,
                        },
                    }],
                }],
            });
            push_included(coverage, &pack.pack_id, "fixture", &f.fixture_id);
        }
    }

    let disc = load_navmesh_exact_discriminator_pack()?;
    writeln!(err, "navmesh discriminator n={}", disc.fixtures.len())?;
    for f in &disc.fixtures {
        items.push(WireSourceItem {
            record_type: "source_item",
            pack_id: disc.pack_id.clone(),
            source_kind: "fixture".into(),
            layout_id: f.fixture_id.clone(),
            geometry: WireGeometry::Navmesh {
                cells: serde_json::json!({ "fixture_id": f.fixture_id }),
                portals: serde_json::json!([]),
            },
            cases: vec![WireCase {
                case_id: f.fixture_id.clone(),
                agents: vec![WireAgent {
                    agent_id: "a0".into(),
                    start: WirePoint {
                        x: f.query.start.x,
                        y: f.query.start.y,
                    },
                    goal: WirePoint {
                        x: f.query.goal.x,
                        y: f.query.goal.y,
                    },
                }],
            }],
        });
        push_included(coverage, &disc.pack_id, "fixture", &f.fixture_id);
    }

    let dyn_pack = load_dynamic_navmesh_update_trace_pack()?;
    for t in &dyn_pack.traces {
        items.push(WireSourceItem {
            record_type: "source_item",
            pack_id: dyn_pack.pack_id.clone(),
            source_kind: "trace_initial".into(),
            layout_id: t.trace_id.clone(),
            geometry: WireGeometry::Navmesh {
                cells: serde_json::json!({ "trace_id": t.trace_id }),
                portals: serde_json::json!([]),
            },
            cases: vec![WireCase {
                case_id: t.trace_id.clone(),
                agents: vec![WireAgent {
                    agent_id: "a0".into(),
                    start: WirePoint {
                        x: t.query.start.x,
                        y: t.query.start.y,
                    },
                    goal: WirePoint {
                        x: t.query.goal.x,
                        y: t.query.goal.y,
                    },
                }],
            }],
        });
        push_included(coverage, &dyn_pack.pack_id, "trace_initial", &t.trace_id);
    }
    Ok(())
}

fn emit_mapf_wave(
    items: &mut Vec<WireSourceItem>,
    coverage: &mut Vec<WireCoverage>,
    _err: &mut dyn Write,
) -> Result<(), EmitError> {
    let pack = load_mapf_fixture_pack()?;
    for f in &pack.fixtures {
        let harness_only = matches!(
            f.fixture_id.as_str(),
            "starter-invalid-move" | "starter-invalid-start-goal"
        );
        if harness_only {
            coverage.push(WireCoverage {
                record_type: "producer_coverage",
                pack_id: pack.pack_id.clone(),
                source_kind: "fixture".into(),
                stable_id: f.fixture_id.clone(),
                coverage: "harness_only".into(),
                reason: Some("INVALID_SOURCE_INITIAL_STATE".into()),
            });
            continue;
        }
        let cells = grid_to_cells(&f.problem.grid);
        let agents = f
            .problem
            .agents
            .iter()
            .enumerate()
            .map(|(i, a)| WireAgent {
                agent_id: format!("a{i}"),
                start: WirePoint {
                    x: a.start.x as f64,
                    y: a.start.y as f64,
                },
                goal: WirePoint {
                    x: a.goal.x as f64,
                    y: a.goal.y as f64,
                },
            })
            .collect();
        items.push(WireSourceItem {
            record_type: "source_item",
            pack_id: pack.pack_id.clone(),
            source_kind: "fixture".into(),
            layout_id: f.fixture_id.clone(),
            geometry: WireGeometry::Grid {
                width: f.problem.grid.width() as u32,
                height: f.problem.grid.height() as u32,
                cells,
                cost_model: Some("unit".into()),
            },
            cases: vec![WireCase {
                case_id: f.fixture_id.clone(),
                agents,
            }],
        });
        push_included(coverage, &pack.pack_id, "fixture", &f.fixture_id);
    }
    Ok(())
}

fn emit_replanning_wave(
    items: &mut Vec<WireSourceItem>,
    coverage: &mut Vec<WireCoverage>,
    err: &mut dyn Write,
) -> Result<(), EmitError> {
    let discrete = load_replan_trace_pack()?;
    writeln!(err, "replan discrete traces={}", discrete.traces.len())?;
    for t in &discrete.traces {
        let grid = grid_from_blocked(t.width, t.height, &t.initial_blocked)?;
        items.push(trace_grid_item_f64(
            &discrete.pack_id,
            &t.trace_id,
            &grid,
            t.initial_start[0] as f64,
            t.initial_start[1] as f64,
            t.initial_goal[0] as f64,
            t.initial_goal[1] as f64,
        ));
        push_included(coverage, &discrete.pack_id, "trace_initial", &t.trace_id);
    }

    let story = load_replan_story_pack()?;
    for t in &story.traces {
        let grid = t.initial_grid()?;
        items.push(trace_grid_item_f64(
            &story.pack_id,
            &t.trace_id,
            &grid,
            t.start[0] as f64,
            t.start[1] as f64,
            t.goal[0] as f64,
            t.goal[1] as f64,
        ));
        push_included(coverage, &story.pack_id, "trace_initial", &t.trace_id);
    }

    emit_interpolated_replan(items, coverage)?;
    Ok(())
}

fn grid_from_blocked(
    width: usize,
    height: usize,
    blocked: &[[usize; 2]],
) -> Result<Grid, EmitError> {
    let mut grid = Grid::new(width, height).map_err(|e| EmitError::Incomplete(e.to_string()))?;
    for b in blocked {
        let _ = grid.set_cell(Point::new(b[0], b[1]), Cell::Blocked);
    }
    Ok(grid)
}

fn emit_interpolated_replan(
    items: &mut Vec<WireSourceItem>,
    coverage: &mut Vec<WireCoverage>,
) -> Result<(), EmitError> {
    let pack = load_interpolated_replan_trace_pack()?;
    for t in &pack.traces {
        let grid = grid_from_blocked(t.width, t.height, &t.initial_blocked)?;
        items.push(trace_grid_item_f64(
            &pack.pack_id,
            &t.trace_id,
            &grid,
            t.initial_start[0],
            t.initial_start[1],
            t.initial_goal[0],
            t.initial_goal[1],
        ));
        push_included(coverage, &pack.pack_id, "trace_initial", &t.trace_id);
    }
    for loader in [
        load_interpolated_moving_goal_replan_trace_pack as fn() -> Result<_, _>,
        load_interpolated_partial_path_replan_trace_pack,
        load_interpolated_fallback_replan_trace_pack,
    ] {
        let pack = loader()?;
        for t in &pack.traces {
            let grid = grid_from_blocked(t.width, t.height, &t.initial_blocked)?;
            items.push(trace_grid_item_f64(
                &pack.pack_id,
                &t.trace_id,
                &grid,
                t.initial_start[0],
                t.initial_start[1],
                t.initial_goal[0],
                t.initial_goal[1],
            ));
            push_included(coverage, &pack.pack_id, "trace_initial", &t.trace_id);
        }
    }
    Ok(())
}

fn trace_grid_item_f64(
    pack_id: &str,
    trace_id: &str,
    grid: &Grid,
    sx: f64,
    sy: f64,
    gx: f64,
    gy: f64,
) -> WireSourceItem {
    WireSourceItem {
        record_type: "source_item",
        pack_id: pack_id.into(),
        source_kind: "trace_initial".into(),
        layout_id: trace_id.into(),
        geometry: WireGeometry::Grid {
            width: grid.width() as u32,
            height: grid.height() as u32,
            cells: grid_to_cells(grid),
            cost_model: Some("unit".into()),
        },
        cases: vec![WireCase {
            case_id: trace_id.into(),
            agents: vec![WireAgent {
                agent_id: "a0".into(),
                start: WirePoint { x: sx, y: sy },
                goal: WirePoint { x: gx, y: gy },
            }],
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_grid_selection_produces_footer_digest() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        emit_path_lab_corpus(&["grid".into()], &mut out, &mut err).expect("emit");
        let text = String::from_utf8(out).expect("utf8");
        let lines: Vec<_> = text.lines().collect();
        assert!(lines.len() > 3);
        assert!(lines[0].contains("\"record_type\":\"header\""));
        let end: serde_json::Value = serde_json::from_str(lines.last().unwrap()).unwrap();
        assert_eq!(end["record_type"], "end");
        let dig = end["canonical_digest"].as_str().unwrap();
        assert!(dig.starts_with("sha256:"));
        assert_eq!(dig.len(), "sha256:".len() + 64);
        // Recompute digest
        let mut h = Sha256::new();
        for line in &lines[..lines.len() - 1] {
            h.update(line.as_bytes());
            h.update(b"\n");
        }
        assert_eq!(format!("sha256:{:x}", h.finalize()), dig);
    }
}
