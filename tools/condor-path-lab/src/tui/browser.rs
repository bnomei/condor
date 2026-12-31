//! Projects the LDtk session and latest report into browser rows and picker
//! items keyed by domain identity rather than display order.

use condor_tui::Tone;
use ratatui::{style::Style, text::Line};

use crate::{
    app::App,
    document::{ActiveSurface, EntityView, ResolvedGoal, TerrainKind},
    playback::RoutePoint,
    solver::{AgentOutcome, all_descriptors, descriptor_compatibility_with_case, execution_cases},
    tui::state::{BrowserNodeId, PickerKind},
};

/// One visible row in the stable project/result tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BrowserRow {
    pub id: BrowserNodeId,
    pub depth: usize,
    pub label: String,
    pub detail: String,
    pub expandable: bool,
    pub tone: Tone,
}

/// One stable domain value in a picker overlay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PickerItem {
    pub id: String,
    pub label: String,
    pub detail: String,
    pub tone: Tone,
}

/// Search key combining the node kind with its full identifier.
pub(crate) fn stable_string(id: &BrowserNodeId) -> String {
    match id {
        BrowserNodeId::TopLevel(id) => format!("top:{id}"),
        BrowserNodeId::Category(id) => format!("category:{id}"),
        BrowserNodeId::Level(id) => format!("level:{id}"),
        BrowserNodeId::TerrainValue(value) => format!("terrain:{value}"),
        BrowserNodeId::Entity(id) => format!("entity:{id}"),
        BrowserNodeId::Field {
            entity_iid,
            def_uid,
        } => format!("field:{entity_iid}:{def_uid}"),
        BrowserNodeId::Case(id) => format!("case:{id}"),
        BrowserNodeId::Assignment(id) => format!("assignment:{id}"),
        BrowserNodeId::Solver(id) => format!("solver:{id}"),
        BrowserNodeId::ResultSummary => "result:summary".into(),
        BrowserNodeId::ResultAgent(id) => format!("result-agent:{id}"),
        BrowserNodeId::ResultPath(id) => format!("result-path:{id}"),
    }
}

/// Builds visible rows. Case-insensitive search includes collapsed branches
/// without changing the saved expansion state.
pub(crate) fn rows(app: &App) -> Vec<BrowserRow> {
    let surface = app.world.active_surface().ok();
    let mut out = Vec::new();
    let filtering = !app.workspace.browser.filter.trim().is_empty();
    let expanded = |id: &BrowserNodeId| filtering || app.workspace.browser.expanded.contains(id);
    let mut add = |id, depth, label: String, detail: String, expandable, tone| {
        out.push(BrowserRow {
            id,
            depth,
            label,
            detail,
            expandable,
            tone,
        });
    };

    let project = BrowserNodeId::TopLevel("project".into());
    add(
        project.clone(),
        0,
        "Levels".into(),
        format!("{} total", app.world.levels.len()),
        true,
        Tone::Reference,
    );
    if expanded(&project) {
        for (index, level) in app.world.levels.iter().enumerate() {
            add(
                BrowserNodeId::Level(level.iid.clone()),
                1,
                level.identifier.clone(),
                format!("#{} · {}", index + 1, short_id(&level.iid)),
                false,
                if index == app.world.active_level {
                    Tone::Accent
                } else {
                    Tone::Neutral
                },
            );
        }
    }

    let document = BrowserNodeId::TopLevel("document".into());
    add(
        document.clone(),
        0,
        "Active level".into(),
        app.world.active_handle().identifier.clone(),
        true,
        Tone::Reference,
    );
    if expanded(&document)
        && let Some(surface) = &surface
    {
        add(
            BrowserNodeId::Category("surface".into()),
            1,
            "Surface".into(),
            format!(
                "{}×{} · grid {}",
                surface.px_wid, surface.px_hei, surface.grid_size
            ),
            false,
            Tone::Neutral,
        );
        category_rows(app, surface, &mut add, &expanded);
    }

    let run = BrowserNodeId::TopLevel("run".into());
    add(
        run.clone(),
        0,
        "Solvers".into(),
        format!("{} public", all_descriptors().len()),
        true,
        Tone::Reference,
    );
    if expanded(&run) {
        let solvers = BrowserNodeId::Category("solvers".into());
        add(
            solvers.clone(),
            1,
            "Registry".into(),
            format!("{} entries", all_descriptors().len()),
            true,
            Tone::Neutral,
        );
        if expanded(&solvers) {
            for desc in all_descriptors() {
                let reason = surface.as_ref().and_then(|surface| {
                    descriptor_compatibility_with_case(
                        desc,
                        surface,
                        &app.solver.projection_ids,
                        &app.solver.case_selection,
                    )
                    .err()
                });
                add(
                    BrowserNodeId::Solver(desc.id.0.into()),
                    2,
                    desc.title.into(),
                    reason.clone().unwrap_or_else(|| desc.id.0.into()),
                    false,
                    if reason.is_some() {
                        Tone::Error
                    } else {
                        Tone::Success
                    },
                );
            }
        }
        let settings = BrowserNodeId::Category("settings".into());
        add(
            settings.clone(),
            1,
            "Settings".into(),
            settings_summary(app),
            true,
            Tone::Neutral,
        );
        if expanded(&settings) {
            for (name, value) in setting_items(app) {
                add(
                    BrowserNodeId::Category(format!("setting:{name}")),
                    2,
                    name.into(),
                    value,
                    false,
                    Tone::Muted,
                );
            }
        }
    }

    let results = BrowserNodeId::TopLevel("results".into());
    add(
        results.clone(),
        0,
        "Latest result".into(),
        app.solver
            .last_report
            .as_ref()
            .map_or("not run".into(), |r| {
                format!("{} · {:.3} ms", r.solver.0, r.solve_ms)
            }),
        true,
        Tone::Reference,
    );
    if expanded(&results)
        && let Some(report) = &app.solver.last_report
    {
        add(
            BrowserNodeId::ResultSummary,
            1,
            "Summary".into(),
            format!("{:?} · {} agents", report.outcome, report.agents.len()),
            false,
            outcome_tone(report.outcome),
        );
        for (iid, outcome) in &report.agents {
            let agent = BrowserNodeId::ResultAgent(iid.clone());
            add(
                agent.clone(),
                1,
                short_id(iid),
                outcome_summary(outcome),
                outcome.route().is_some(),
                outcome_tone_for_agent(outcome),
            );
            if outcome.route().is_some() && expanded(&agent) {
                let route = outcome.route().unwrap_or_default();
                add(
                    BrowserNodeId::ResultPath(iid.clone()),
                    2,
                    "Path".into(),
                    format!("{} samples", route.len()),
                    false,
                    outcome_tone_for_agent(outcome),
                );
            }
        }
    }

    let query = app.workspace.browser.filter.trim().to_lowercase();
    if query.is_empty() {
        out
    } else {
        out.into_iter()
            .filter(|row| {
                format!("{} {} {}", stable_string(&row.id), row.label, row.detail)
                    .to_lowercase()
                    .contains(&query)
            })
            .collect()
    }
}

fn category_rows<F, E>(app: &App, surface: &ActiveSurface, add: &mut F, expanded: &E)
where
    F: FnMut(BrowserNodeId, usize, String, String, bool, Tone),
    E: Fn(&BrowserNodeId) -> bool,
{
    let terrain = BrowserNodeId::Category("terrain".into());
    add(
        terrain.clone(),
        1,
        "Terrain".into(),
        format!("{} values", surface.present_values.len()),
        true,
        Tone::Neutral,
    );
    if expanded(&terrain) {
        for value in &surface.present_values {
            add(
                BrowserNodeId::TerrainValue(*value),
                2,
                value.to_string(),
                terrain_detail(surface, *value),
                false,
                terrain_tone(surface, *value),
            );
        }
    }
    let entities = BrowserNodeId::Category("entities".into());
    add(
        entities.clone(),
        1,
        "Entities + Fields".into(),
        surface.entities.len().to_string(),
        true,
        Tone::Neutral,
    );
    if expanded(&entities) {
        for entity in &surface.entities {
            let id = BrowserNodeId::Entity(entity.iid.clone());
            add(
                id.clone(),
                2,
                entity.identifier.clone(),
                format!(
                    "{} · grid {},{}",
                    short_id(&entity.iid),
                    entity.grid.0,
                    entity.grid.1
                ),
                !entity.fields.is_empty(),
                Tone::Neutral,
            );
            if expanded(&id) {
                for field in &entity.fields {
                    add(
                        BrowserNodeId::Field {
                            entity_iid: entity.iid.clone(),
                            def_uid: field.def_uid,
                        },
                        3,
                        field.identifier.clone(),
                        value_text(field.value.as_ref()),
                        false,
                        Tone::Muted,
                    );
                }
            }
        }
    }
    let cases = BrowserNodeId::Category("cases".into());
    let case_values = execution_cases(surface, &app.world.assignment.config.agent_identifier);
    add(
        cases.clone(),
        1,
        "Cases".into(),
        case_values.len().to_string(),
        true,
        Tone::Neutral,
    );
    if expanded(&cases) {
        for case in case_values {
            add(
                BrowserNodeId::Case(case.case_id.clone()),
                2,
                case.case_id,
                format!("{} agents", case.agent_iids.len()),
                false,
                Tone::Neutral,
            );
        }
    }
    let assignments = BrowserNodeId::Category("assignments".into());
    add(
        assignments.clone(),
        1,
        "Assignments".into(),
        app.world.assignment.resolved.len().to_string(),
        true,
        Tone::Neutral,
    );
    if expanded(&assignments) {
        for (agent, goal) in &app.world.assignment.resolved {
            add(
                BrowserNodeId::Assignment(agent.clone()),
                2,
                short_id(agent),
                assignment_detail(goal),
                false,
                if goal.goal_iid().is_some() {
                    Tone::Success
                } else {
                    Tone::Error
                },
            );
        }
    }
}

/// Builds all entries for one picker kind, filtered across id, label, and detail.
pub(crate) fn picker_items(app: &App, kind: PickerKind, query: &str) -> Vec<PickerItem> {
    let surface = app.world.active_surface().ok();
    let mut items = Vec::new();
    let mut push = |id: String, label: String, detail: String, tone| {
        items.push(PickerItem {
            id,
            label,
            detail,
            tone,
        })
    };
    match kind {
        PickerKind::Level => {
            for (i, level) in app.world.levels.iter().enumerate() {
                push(
                    level.iid.clone(),
                    level.identifier.clone(),
                    format!("#{} · {}", i + 1, short_id(&level.iid)),
                    Tone::Neutral,
                );
            }
        }
        PickerKind::Terrain => {
            if let Some(s) = &surface {
                for value in &s.present_values {
                    push(
                        value.to_string(),
                        value.to_string(),
                        terrain_detail(s, *value),
                        terrain_tone(s, *value),
                    );
                }
            }
        }
        PickerKind::Entity => {
            if let Some(s) = &surface {
                for e in &s.entities {
                    push(
                        e.iid.clone(),
                        e.identifier.clone(),
                        format!("{} · grid {},{}", short_id(&e.iid), e.grid.0, e.grid.1),
                        Tone::Neutral,
                    );
                }
            }
        }
        PickerKind::Assignment => {
            for (agent, goal) in &app.world.assignment.resolved {
                push(
                    agent.clone(),
                    short_id(agent),
                    assignment_detail(goal),
                    if goal.goal_iid().is_some() {
                        Tone::Success
                    } else {
                        Tone::Error
                    },
                );
            }
        }
        PickerKind::Case => {
            if let Some(s) = &surface {
                push(
                    "__all__".into(),
                    "All independent".into(),
                    "one query per Agent".into(),
                    Tone::Neutral,
                );
                for case in execution_cases(s, &app.world.assignment.config.agent_identifier) {
                    push(
                        case.case_id.clone(),
                        case.case_id,
                        format!("{} agents", case.agent_iids.len()),
                        Tone::Neutral,
                    );
                }
            }
        }
        PickerKind::Solver => {
            for desc in all_descriptors() {
                let reason = surface.as_ref().and_then(|s| {
                    descriptor_compatibility_with_case(
                        desc,
                        s,
                        &app.solver.projection_ids,
                        &app.solver.case_selection,
                    )
                    .err()
                });
                push(
                    desc.id.0.into(),
                    desc.title.into(),
                    reason
                        .clone()
                        .unwrap_or_else(|| format!("{} · {}", desc.id.0, desc.target)),
                    if reason.is_some() {
                        Tone::Error
                    } else {
                        Tone::Success
                    },
                );
            }
        }
        PickerKind::ResultAgent => {
            if let Some(report) = &app.solver.last_report {
                for (iid, outcome) in &report.agents {
                    push(
                        iid.clone(),
                        short_id(iid),
                        outcome_summary(outcome),
                        outcome_tone_for_agent(outcome),
                    );
                }
            }
        }
        PickerKind::Goal => {
            if let Some(s) = &surface {
                for e in s.goals(&app.world.assignment.config) {
                    push(
                        e.iid.clone(),
                        e.identifier.clone(),
                        format!("{} · grid {},{}", short_id(&e.iid), e.grid.0, e.grid.1),
                        Tone::Reference,
                    );
                }
            }
        }
    }
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        items
    } else {
        items
            .into_iter()
            .filter(|i| {
                format!("{} {} {}", i.id, i.label, i.detail)
                    .to_lowercase()
                    .contains(&query)
            })
            .collect()
    }
}

/// Formats detail text for the selected node. Path rows include only the
/// samples in the current step viewport.
pub(crate) fn detail_lines(app: &App, selected: Option<&BrowserNodeId>) -> Vec<Line<'static>> {
    let Some(selected) = selected else {
        return vec![line("Select a browser item", Tone::Muted)];
    };
    let surface = app.world.active_surface().ok();
    match selected {
        BrowserNodeId::Solver(id) => solver_lines(app, id, surface.as_ref()),
        BrowserNodeId::Entity(iid) => surface
            .as_ref()
            .and_then(|s| s.entities.iter().find(|e| &e.iid == iid))
            .map(entity_lines)
            .unwrap_or_else(|| vec![line("Entity unavailable", Tone::Error)]),
        BrowserNodeId::Field {
            entity_iid,
            def_uid,
        } => surface
            .as_ref()
            .and_then(|s| s.entities.iter().find(|e| &e.iid == entity_iid))
            .and_then(|e| e.fields.iter().find(|f| f.def_uid == *def_uid))
            .map(|f| {
                vec![
                    line(
                        format!("{} · {}", f.identifier, f.type_name),
                        Tone::Reference,
                    ),
                    line(value_text(f.value.as_ref()), Tone::Neutral),
                ]
            })
            .unwrap_or_else(|| vec![line("Field unavailable", Tone::Error)]),
        BrowserNodeId::Assignment(agent) => assignment_lines(app, agent),
        BrowserNodeId::ResultSummary => report_lines(app),
        BrowserNodeId::ResultAgent(agent) => result_agent_lines(app, agent),
        BrowserNodeId::ResultPath(agent) => result_path_lines(app, agent),
        BrowserNodeId::TerrainValue(value) => surface
            .as_ref()
            .map(|s| {
                vec![
                    line(format!("IntGrid value {value}"), Tone::Reference),
                    line(terrain_detail(s, *value), terrain_tone(s, *value)),
                ]
            })
            .unwrap_or_default(),
        BrowserNodeId::Level(iid) => app
            .world
            .levels
            .iter()
            .find(|l| &l.iid == iid)
            .map(|l| {
                vec![
                    line(&l.identifier, Tone::Reference),
                    line(format!("iid {} · uid {}", l.iid, l.uid), Tone::Muted),
                ]
            })
            .unwrap_or_default(),
        _ => rows(app)
            .into_iter()
            .find(|r| &r.id == selected)
            .map(|r| vec![line(r.label, r.tone), line(r.detail, Tone::Muted)])
            .unwrap_or_default(),
    }
}

fn solver_lines(app: &App, id: &str, surface: Option<&ActiveSurface>) -> Vec<Line<'static>> {
    let Some(desc) = all_descriptors().iter().find(|d| d.id.0 == id) else {
        return vec![line("Unknown solver", Tone::Error)];
    };
    let compatibility = surface.map_or_else(
        || Err("active surface unavailable".into()),
        |s| {
            descriptor_compatibility_with_case(
                desc,
                s,
                &app.solver.projection_ids,
                &app.solver.case_selection,
            )
        },
    );
    let (symbol, reason, tone) = match compatibility {
        Ok(()) => ("✓", "compatible".into(), Tone::Success),
        Err(reason) => ("×", reason, Tone::Error),
    };
    vec![
        line(format!("{symbol} {} · {}", desc.title, desc.id.0), tone),
        line(reason, tone),
        line(format!("entrypoint: {}", desc.entrypoint), Tone::Reference),
        line(
            format!(
                "projection: {:?} · lifecycle: {:?}",
                desc.projection, desc.lifecycle
            ),
            Tone::Neutral,
        ),
        line(
            format!(
                "cost: {} ({})",
                desc.cost_model.label(),
                desc.cost_unit.label()
            ),
            Tone::Neutral,
        ),
        line(settings_summary(app), Tone::Muted),
    ]
}

fn entity_lines(entity: &EntityView) -> Vec<Line<'static>> {
    let mut lines = vec![
        line(
            format!("{} · {}", entity.identifier, entity.iid),
            Tone::Reference,
        ),
        line(
            format!(
                "pixel {},{} · grid {},{} · {}×{}",
                entity.px.0, entity.px.1, entity.grid.0, entity.grid.1, entity.width, entity.height
            ),
            Tone::Neutral,
        ),
    ];
    for field in &entity.fields {
        lines.push(line(
            format!("{}: {}", field.identifier, value_text(field.value.as_ref())),
            Tone::Muted,
        ));
    }
    lines
}

fn assignment_lines(app: &App, agent: &str) -> Vec<Line<'static>> {
    match app.world.assignment.resolved.get(agent) {
        Some(goal) => vec![
            line(format!("Agent {agent}"), Tone::Reference),
            line(
                format!(
                    "{} {}",
                    if goal.goal_iid().is_some() {
                        "✓"
                    } else {
                        "×"
                    },
                    assignment_detail(goal)
                ),
                if goal.goal_iid().is_some() {
                    Tone::Success
                } else {
                    Tone::Error
                },
            ),
        ],
        None => vec![line("Assignment unavailable", Tone::Error)],
    }
}

fn report_lines(app: &App) -> Vec<Line<'static>> {
    let Some(r) = &app.solver.last_report else {
        return vec![line("! No result yet", Tone::Warning)];
    };
    let mut lines = vec![
        line(
            format!("{:?} · {}", r.outcome, r.solver.0),
            outcome_tone(r.outcome),
        ),
        line(
            format!("solve {:.3} ms · {} agents", r.solve_ms, r.agents.len()),
            Tone::Neutral,
        ),
    ];
    if let Some(ms) = r.preparation_ms {
        lines.push(line(format!("prepare {ms:.3} ms"), Tone::Muted));
    }
    if let Some(makespan) = r.mapf_makespan {
        lines.push(line(
            format!("makespan {makespan} · sum-cost {:?}", r.mapf_sum_of_costs),
            Tone::Neutral,
        ));
    }
    if let Some(reason) = &r.mapf_failure_reason {
        lines.push(line(format!("! {reason}"), Tone::Warning));
    }
    if let Some(note) = &r.budget_disclosure {
        lines.push(line(format!("! {note}"), Tone::Warning));
    }
    lines.extend(r.native_notes.iter().cloned().map(|n| line(n, Tone::Muted)));
    lines
}

fn result_agent_lines(app: &App, agent: &str) -> Vec<Line<'static>> {
    app.solver
        .last_report
        .as_ref()
        .and_then(|r| r.agents.get(agent))
        .map(|o| {
            vec![
                line(format!("Agent {agent}"), Tone::Reference),
                line(outcome_summary(o), outcome_tone_for_agent(o)),
            ]
        })
        .unwrap_or_else(|| vec![line("Result agent unavailable", Tone::Error)])
}

fn result_path_lines(app: &App, agent: &str) -> Vec<Line<'static>> {
    let Some(outcome) = app
        .solver
        .last_report
        .as_ref()
        .and_then(|r| r.agents.get(agent))
    else {
        return vec![line("Result path unavailable", Tone::Error)];
    };
    let Some(route) = outcome.route() else {
        return vec![line("× No materialized path", Tone::Error)];
    };
    let range = app
        .workspace
        .browser
        .path_step_nav
        .visible_range(route.len());
    let mut lines = vec![
        line(format!("Path {agent}"), Tone::Reference),
        line(
            format!(
                "{} samples · showing {}..{} · {}",
                route.len(),
                range.start,
                range.end,
                outcome_summary(outcome)
            ),
            outcome_tone_for_agent(outcome),
        ),
    ];
    for (index, point) in route[range.clone()].iter().enumerate() {
        lines.push(line(
            format!("{:>5}: {}", range.start + index, point_text(*point)),
            Tone::Neutral,
        ));
    }
    lines
}

fn setting_items(app: &App) -> Vec<(&'static str, String)> {
    let s = &app.solver.settings;
    vec![
        (
            "budget",
            s.budget_expansions
                .map_or("unlimited".into(), |v| v.to_string()),
        ),
        ("hpa-cluster", s.hpa_cluster_size.to_string()),
        ("flow-max-steps", s.flow_max_steps.to_string()),
        ("mapf-max-timesteps", s.mapf_max_timesteps.to_string()),
        ("mapf-objective", format!("{:?}", s.mapf_objective)),
        ("tra-cache", s.tra_cache_policy.label().into()),
    ]
}
fn settings_summary(app: &App) -> String {
    setting_items(app)
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(" · ")
}
fn terrain_detail(s: &ActiveSurface, value: i32) -> String {
    match s.terrain(value) {
        Some(TerrainKind::Blocked) => "blocked".into(),
        Some(TerrainKind::Walkable { height, cost }) => {
            format!("walkable · height {height} · cost {cost}")
        }
        None => "! unmapped".into(),
    }
}
fn terrain_tone(s: &ActiveSurface, value: i32) -> Tone {
    if s.terrain(value).is_some() {
        Tone::Neutral
    } else {
        Tone::Warning
    }
}
fn assignment_detail(goal: &ResolvedGoal) -> String {
    match goal {
        ResolvedGoal::Invalid(e) => format!("× {e}"),
        _ => format!("✓ {} → {}", goal.label(), goal.goal_iid().unwrap_or("?")),
    }
}
fn value_text(value: Option<&serde_json::Value>) -> String {
    value.map_or("null".into(), |v| {
        serde_json::to_string(v).unwrap_or_else(|_| "<invalid>".into())
    })
}
fn short_id(id: &str) -> String {
    id.chars().filter(|c| *c != '-').take(8).collect()
}
fn point_text(point: RoutePoint) -> String {
    match point {
        RoutePoint::Grid { turn, x, y } => format!("t{turn} grid({x},{y})"),
        RoutePoint::Planar { turn, x, y } => format!("t{turn} planar({x:.3},{y:.3})"),
        RoutePoint::LevelPixel { turn, x, y } => format!("t{turn} pixel({x:.3},{y:.3})"),
    }
}
fn outcome_summary(o: &AgentOutcome) -> String {
    let visit_count = |visits: Option<usize>| {
        visits.map_or_else(|| "visits unavailable".into(), |n| format!("{n} visits"))
    };
    match o {
        AgentOutcome::Preview { preview, .. }
            if matches!(
                preview.decision,
                crate::solver::preview::Decision::Timed { .. }
            ) =>
        {
            preview.summary()
        }
        AgentOutcome::Preview { preview, .. } => {
            format!("{} · {}", preview.summary(), preview.input)
        }
        AgentOutcome::Found {
            route,
            cost,
            visits,
        } => format!(
            "✓ found · {} steps · cost {} · {}",
            route.len(),
            cost.display(),
            visit_count(*visits)
        ),
        AgentOutcome::Partial {
            route,
            cost,
            visits,
            reason,
        } => format!(
            "! partial · {} steps · cost {} · {visits} visits · {reason}",
            route.len(),
            cost.display()
        ),
        AgentOutcome::Fallback {
            route,
            cost,
            visits,
            reason,
        } => format!(
            "! fallback · {} steps · cost {} · {visits} visits · {reason}",
            route.len(),
            cost.display()
        ),
        AgentOutcome::NoPath { visits } => format!("× no path · {}", visit_count(*visits)),
        AgentOutcome::Error { stage, message } => format!("× {stage}: {message}"),
    }
}
fn outcome_tone_for_agent(o: &AgentOutcome) -> Tone {
    match o {
        AgentOutcome::Preview { preview, .. }
            if preview.quality() != crate::playback::RouteQuality::Found =>
        {
            Tone::Warning
        }
        AgentOutcome::Preview { .. } => Tone::Success,
        AgentOutcome::Found { .. } => Tone::Success,
        AgentOutcome::Partial { .. } | AgentOutcome::Fallback { .. } => Tone::Warning,
        AgentOutcome::NoPath { .. } | AgentOutcome::Error { .. } => Tone::Error,
    }
}
fn outcome_tone(o: crate::solver::BatchRunOutcome) -> Tone {
    match o {
        crate::solver::BatchRunOutcome::AllFound => Tone::Success,
        crate::solver::BatchRunOutcome::Mixed => Tone::Warning,
        crate::solver::BatchRunOutcome::AllFailed => Tone::Error,
    }
}
fn line(text: impl Into<String>, tone: Tone) -> Line<'static> {
    Line::styled(text.into(), Style::default().fg(tone.color()))
}
