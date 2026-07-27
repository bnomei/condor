//! Path Lab frame rendering: heat-tinted canvas, inspector, status, playback bar.
//!
//! Owns layout of the mutable LDtk editor shell only. Does not run solvers or
//! write documents — those live in [`crate::solver`] and [`crate::document`].

use std::collections::BTreeMap;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::{App, Mode};
use crate::document::{ResolvedGoal, TerrainKind};
use crate::playback::{RoutePoint, RouteTimeline};
use crate::solver::{
    all_descriptors, benchmark_evidence, descriptor_compatibility_with_case,
    ensure_legal_case_selection,
};

/// Renders the full Path Lab shell.
pub fn render(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(2),
        ])
        .split(area);

    render_title(frame, vertical[0], app);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(30), Constraint::Length(28)])
        .split(vertical[1]);

    render_canvas(frame, body[0], app);
    render_inspector(frame, body[1], app);

    if app.workspace.mode == Mode::Run || app.playback.timeline.is_some() {
        render_playback(frame, vertical[2], app);
    } else {
        render_help_footer(frame, vertical[2], app);
    }
    render_status(frame, vertical[3], app);
}

fn render_title(frame: &mut Frame<'_>, area: Rect, app: &App) {
    // Build the title as spans so the solver name can show green (runnable)
    // or red (incompatible) without filtering the registry.
    let handle = app.world.active_handle();
    let dirty = if app.world.is_dirty() { " [+]" } else { "" };
    let mode = match app.workspace.mode {
        Mode::Normal => "NORMAL",
        Mode::Edit => "EDIT",
        Mode::Run => {
            if app.playback.clock == crate::playback::TurnClock::Playing {
                "PLAY"
            } else {
                "RUN"
            }
        }
        Mode::Command => "COMMAND",
        Mode::Help => "HELP",
        Mode::Picker => "SOLVER",
    };
    let project = app
        .world
        .root_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("project");
    let solver_style = if app.selected_solver_compatible() {
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    };
    let bold = Style::default().add_modifier(Modifier::BOLD);
    let title = Paragraph::new(Line::from(vec![
        Span::styled(format!("{project} / {}{dirty} · ", handle.identifier), bold),
        Span::styled(app.solver.descriptor().title, solver_style),
        Span::styled(format!(" · {mode} {:.1}×", app.playback.speed), bold),
    ]))
    .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, area);
}

fn render_canvas(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let block = Block::default().title("canvas").borders(Borders::ALL);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Ok(surface) = app.world.active_surface() else {
        frame.render_widget(Paragraph::new("no active surface"), inner);
        return;
    };

    let positions = app
        .playback
        .timeline
        .as_ref()
        .map(|t| t.positions_at(app.playback.turn))
        .unwrap_or_default();
    let moving_agents: std::collections::BTreeSet<_> =
        positions.keys().map(String::as_str).collect();
    let route_cells = app
        .playback
        .timeline
        .as_ref()
        .map(|timeline| {
            rasterize_routes(
                timeline,
                app.playback.turn,
                surface.grid_size,
                surface.layer_offset,
            )
        })
        .unwrap_or_default();

    let mut lines = Vec::new();
    let max_rows = inner.height as usize;
    let max_cols = inner.width as usize;
    // Camera origin: top-left cell, clamped so the viewport stays on the map.
    let max_cam_x = surface.grid_width.saturating_sub(max_cols as i64).max(0);
    let max_cam_y = surface.grid_height.saturating_sub(max_rows as i64).max(0);
    let cam_x = app.workspace.camera.0.clamp(0, max_cam_x) as usize;
    let cam_y = app.workspace.camera.1.clamp(0, max_cam_y) as usize;
    let rows = (surface.grid_height as usize)
        .saturating_sub(cam_y)
        .min(max_rows);
    let cols = (surface.grid_width as usize)
        .saturating_sub(cam_x)
        .min(max_cols);

    for row in 0..rows {
        let mut spans = Vec::with_capacity(cols);
        let y = cam_y + row;
        for col in 0..cols {
            let x = cam_x + col;
            let index = y * surface.grid_width as usize + x;
            let value = if surface.has_authored_int_grid {
                surface.int_grid_csv.get(index).copied().unwrap_or(0)
            } else {
                0
            };
            let rgb = if surface.has_authored_int_grid {
                surface.value_mapping.color(value, surface.bg_color)
            } else {
                surface.bg_color
            };
            let bg = Color::Rgb(rgb.r, rgb.g, rgb.b);
            let is_cursor =
                app.workspace.cursor.0 == x as i64 && app.workspace.cursor.1 == y as i64;

            let mut glyph = if !surface.has_authored_int_grid {
                " "
            } else {
                match surface.terrain(value) {
                    Some(TerrainKind::Blocked) => "█",
                    _ => "·",
                }
            };
            let mut fg = Color::Gray;

            // Returned-route geometry is drawn before entities and moving agents so its
            // segments remain honest but endpoints remain legible.
            if let Some(route) = route_cells.get(&(x, y)) {
                glyph = route.glyph;
                fg = if route.bright {
                    Color::LightBlue
                } else {
                    Color::DarkGray
                };
            }

            // Entity glyphs.
            for entity in &surface.entities {
                if entity.grid.0 == x as i64 && entity.grid.1 == y as i64 {
                    if entity.identifier == app.world.assignment.config.agent_identifier
                        && moving_agents.contains(entity.iid.as_str())
                    {
                        // The timeline draws this Agent at its current route point below.
                        continue;
                    } else if entity.identifier == app.world.assignment.config.agent_identifier {
                        glyph = "A";
                        fg = Color::Cyan;
                    } else if entity.identifier == app.world.assignment.config.goal_identifier {
                        glyph = "G";
                        fg = Color::Yellow;
                    } else {
                        glyph = "o";
                        fg = Color::White;
                    }
                }
            }

            // Playback agent positions.
            for (agent_iid, point) in &positions {
                if let Some((px, py)) =
                    point.as_grid_cell_in_layer(surface.grid_size, surface.layer_offset)
                    && px == x
                    && py == y
                {
                    glyph = agent_glyph(agent_iid);
                    fg = Color::LightGreen;
                }
            }

            if app.workspace.show_numeric_overlay && glyph == "·" && value != 0 {
                // Single digit hint when possible.
                let ch = if (0..10).contains(&value) {
                    char::from_digit(value as u32, 10).unwrap_or('·')
                } else {
                    '#'
                };
                let mut buf = [0u8; 4];
                glyph = ch.encode_utf8(&mut buf);
                // leak-free: use static-like via format into span string below
                let _ = glyph;
                spans.push(Span::styled(ch.to_string(), Style::default().fg(fg).bg(bg)));
                continue;
            }

            let style = if is_cursor {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg).bg(bg)
            };
            spans.push(Span::styled(glyph.to_string(), style));
        }
        lines.push(Line::from(spans));
    }

    frame.render_widget(Paragraph::new(lines), inner);
}

#[derive(Debug, Clone, Copy)]
struct RouteCell {
    glyph: &'static str,
    bright: bool,
}

type RouteConnections = BTreeMap<(i64, i64), (Vec<(i64, i64)>, bool)>;

/// Rasterizes each returned route into directional cell connections. This is presentation of
/// returned paths only; it intentionally never invents solver expansion frames.
fn rasterize_routes(
    timeline: &RouteTimeline,
    turn: usize,
    grid_size: i64,
    layer_offset: (i64, i64),
) -> BTreeMap<(usize, usize), RouteCell> {
    let mut connections = RouteConnections::new();
    for agent in &timeline.agents {
        for point in &agent.points {
            if let Some(cell) = route_cell(*point, grid_size, layer_offset) {
                connections
                    .entry(cell)
                    .or_insert((Vec::new(), point.turn() <= turn));
            }
        }
        for pair in agent.points.windows(2) {
            let (Some(start), Some(end)) = (
                route_cell(pair[0], grid_size, layer_offset),
                route_cell(pair[1], grid_size, layer_offset),
            ) else {
                continue;
            };
            let segment_bright = pair[1].turn() <= turn;
            let cells = bresenham(start, end);
            for segment in cells.windows(2) {
                let from = segment[0];
                let to = segment[1];
                let direction = ((to.0 - from.0).signum(), (to.1 - from.1).signum());
                let from_entry = connections.entry(from).or_insert((Vec::new(), false));
                from_entry.0.push(direction);
                from_entry.1 |= segment_bright;
                let to_entry = connections.entry(to).or_insert((Vec::new(), false));
                to_entry.0.push((-direction.0, -direction.1));
                to_entry.1 |= segment_bright;
            }
        }
    }
    connections
        .into_iter()
        .filter_map(|((x, y), (dirs, bright))| {
            (x >= 0 && y >= 0).then_some((
                (x as usize, y as usize),
                RouteCell {
                    glyph: route_glyph(&dirs),
                    bright,
                },
            ))
        })
        .collect()
}

fn route_cell(point: RoutePoint, grid_size: i64, layer_offset: (i64, i64)) -> Option<(i64, i64)> {
    point
        .as_grid_cell_in_layer(grid_size, layer_offset)
        .map(|(x, y)| (x as i64, y as i64))
}

fn bresenham(start: (i64, i64), end: (i64, i64)) -> Vec<(i64, i64)> {
    let (mut x, mut y) = start;
    let dx = (end.0 - x).abs();
    let sx = if x < end.0 { 1 } else { -1 };
    let dy = -(end.1 - y).abs();
    let sy = if y < end.1 { 1 } else { -1 };
    let mut error = dx + dy;
    let mut out = Vec::new();
    loop {
        out.push((x, y));
        if (x, y) == end {
            break;
        }
        let twice = 2 * error;
        if twice >= dy {
            error += dy;
            x += sx;
        }
        if twice <= dx {
            error += dx;
            y += sy;
        }
    }
    out
}

fn route_glyph(directions: &[(i64, i64)]) -> &'static str {
    let north = directions.contains(&(0, -1));
    let east = directions.contains(&(1, 0));
    let south = directions.contains(&(0, 1));
    let west = directions.contains(&(-1, 0));
    if north && south && east && west {
        return "┼";
    }
    if north && south && (east || west) {
        return "┤";
    }
    if east && west && (north || south) {
        return "┬";
    }
    match (north, east, south, west) {
        (true, false, true, false) => "│",
        (false, true, false, true) => "─",
        (true, true, false, false) => "╰",
        (false, true, true, false) => "╭",
        (false, false, true, true) => "╮",
        (true, false, false, true) => "╯",
        _ => {
            let forward = directions.first().copied().unwrap_or((0, 0));
            if forward.0 * forward.1 < 0 {
                "╱"
            } else if forward.0 != 0 && forward.1 != 0 {
                "╲"
            } else {
                "•"
            }
        }
    }
}

fn agent_glyph(agent_iid: &str) -> &'static str {
    // Stable single-letter from hash of iid.
    const LETTERS: &[&str] = &[
        "A", "B", "C", "D", "E", "F", "H", "I", "J", "K", "M", "N", "O", "P", "Q", "R", "S", "T",
        "V", "W", "X", "Y", "Z",
    ];
    let mut hash = 0usize;
    for b in agent_iid.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as usize);
    }
    LETTERS[hash % LETTERS.len()]
}

fn render_inspector(frame: &mut Frame<'_>, area: Rect, app: &App) {
    if app.workspace.mode == Mode::Help {
        let lines = [
            "movement: h j k l / arrows",
            "modes: e edit · a solver · : command",
            "run: Space · R rerun",
            "playback: Space , . 0 $ PgUp PgDn",
            "files: :w · :q · :wq · :e! · E editor",
            "",
            "session identifier mappings:",
            ":set agent NAME",
            ":set goal NAME",
            ":set agent-goal-ref FIELD",
            ":set obstacle NAME",
            ":set obstacle-vertices FIELD",
            ":set nav-cell NAME",
            ":set nav-cell-vertices FIELD",
            ":set nav-cell-enabled FIELD",
            ":set nav-portal NAME",
            ":set portal-cell-a FIELD",
            ":set portal-cell-b FIELD",
            ":set portal-left FIELD",
            ":set portal-right FIELD",
            ":set portal-enabled FIELD",
            "",
            "solver settings:",
            ":set budget N|off",
            ":set hpa-cluster N",
            ":set flow-limit N",
            ":set mapf-objective sum-of-costs|makespan",
            ":set mapf-horizon N",
            ":set tra-policy NAME",
        ]
        .map(Line::from);
        frame.render_widget(
            Paragraph::new(Vec::from(lines))
                .block(Block::default().title("help").borders(Borders::ALL))
                .wrap(Wrap { trim: true }),
            area,
        );
        return;
    }

    let mut lines = Vec::new();
    if let Ok(surface) = app.world.active_surface() {
        let (cx, cy) = app.workspace.cursor;
        let index = (cy * surface.grid_width + cx) as usize;
        let value = surface.int_grid_csv.get(index).copied().unwrap_or(0);
        lines.push(Line::from(format!("cursor {cx},{cy}")));
        lines.push(Line::from(format!("int {value}")));
        match surface.terrain(value) {
            Some(TerrainKind::Blocked) => lines.push(Line::from("Blocked")),
            Some(TerrainKind::Walkable { height, cost }) => {
                lines.push(Line::from(format!("Walkable h={height} c={cost}")));
            }
            None => lines.push(Line::from(Span::styled(
                "unmapped",
                Style::default().fg(Color::Red),
            ))),
        }
        if let Some(kind) = surface.value_mapping.manual.get(&value) {
            let text = match kind {
                TerrainKind::Blocked => "manual: Blocked".to_string(),
                TerrainKind::Walkable { height, cost } => {
                    format!("manual: Walkable h={height} c={cost}")
                }
            };
            lines.push(Line::from(Span::styled(
                text,
                Style::default().fg(Color::Magenta),
            )));
        } else {
            let label = if surface.terrain(value).is_some() {
                "mapping: auto/session default"
            } else {
                "mapping: unmapped (m to map)"
            };
            lines.push(Line::from(Span::styled(
                label,
                Style::default().fg(Color::DarkGray),
            )));
        }

        if let Some(selected_iid) = app.workspace.selected_entity.as_deref()
            && let Some(entity) = surface
                .entities
                .iter()
                .find(|entity| entity.iid == selected_iid)
        {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                format!("selected {}", entity.identifier),
                Style::default().add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(entity.iid.clone()));
            let fields: Vec<_> = entity
                .fields
                .iter()
                .filter(|field| {
                    (!field.is_array
                        && matches!(
                            field.type_name.as_str(),
                            "Int"
                                | "Float"
                                | "Bool"
                                | "String"
                                | "Text"
                                | "Multilines"
                                | "FilePath"
                                | "Point"
                        ))
                        || (field.is_array && field.type_name == "Array<Point>")
                })
                .collect();
            if !fields.is_empty() {
                let field = fields[app.workspace.selected_field % fields.len()];
                lines.push(Line::from(format!(
                    "field {} ({})",
                    field.identifier, field.type_name
                )));
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "assignments",
            Style::default().add_modifier(Modifier::BOLD),
        )));
        for (agent, goal) in &app.world.assignment.resolved {
            let label = match goal {
                ResolvedGoal::Explicit(id) => format!("{agent} → {id} explicit"),
                ResolvedGoal::SoleGoal(id) => format!("{agent} → {id} sole"),
                ResolvedGoal::SeededRandom(id) => format!("{agent} → {id} seeded"),
                ResolvedGoal::Invalid(err) => format!("{agent} ! {err}"),
            };
            lines.push(Line::from(label));
        }

        if let Some(report) = &app.solver.last_report {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "result",
                Style::default().add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(format!("{:?}", report.outcome)));
            lines.push(Line::from(format!(
                "solve {:.2} ms (instrumented)",
                report.solve_ms
            )));
            if report.budget_disclosure.is_some() {
                lines.push(Line::from(Span::styled(
                    "budget unavailable",
                    Style::default().fg(Color::Yellow),
                )));
                lines.push(Line::from(Span::styled(
                    "unbudgeted run",
                    Style::default().fg(Color::Yellow),
                )));
            }
            if let Some(ms) = report.mapf_makespan {
                lines.push(Line::from(format!("makespan {ms}")));
            }
            if report.mapf_failed {
                lines.push(Line::from(Span::styled(
                    format!(
                        "MAPF failed: {}",
                        report.mapf_failure_reason.as_deref().unwrap_or("partial")
                    ),
                    Style::default().fg(Color::Red),
                )));
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "captured benchmark evidence",
            Style::default().add_modifier(Modifier::BOLD),
        )));
        match benchmark_evidence(app.solver.descriptor()) {
            Some(evidence) => {
                lines.push(Line::from(format!(
                    "{} · {}",
                    evidence.coverage_status.label(),
                    evidence
                        .evidence_id
                        .or(evidence.capture_target)
                        .unwrap_or("catalog only")
                )));
            }
            None => lines.push(Line::from(Span::styled(
                "none for exact solver",
                Style::default().fg(Color::DarkGray),
            ))),
        }

        if app.workspace.mode == Mode::Picker {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "solvers",
                Style::default().add_modifier(Modifier::BOLD),
            )));
            let mut case_selection = app.solver.case_selection.clone();
            ensure_legal_case_selection(
                &surface,
                &app.world.assignment.config.agent_identifier,
                &mut case_selection,
            );
            let list_width = area.width.saturating_sub(2) as usize;
            for (i, desc) in all_descriptors().iter().enumerate() {
                let selected = i == app.solver.selected;
                let mark = if selected { ">" } else { " " };
                let compatible = descriptor_compatibility_with_case(
                    desc,
                    &surface,
                    &app.solver.projection_ids,
                    &case_selection,
                )
                .is_ok();
                // Full registry always listed; green = runnable, red = blocked.
                // Long reasons stay on the status line for the selection.
                let mut name_style = if compatible {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default().fg(Color::Red)
                };
                if selected {
                    name_style = name_style.add_modifier(Modifier::BOLD);
                }
                let title = fit_width(desc.title, list_width.saturating_sub(2));
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{mark} "),
                        if selected {
                            Style::default().add_modifier(Modifier::BOLD)
                        } else {
                            Style::default()
                        },
                    ),
                    Span::styled(title, name_style),
                ]));
            }
        }
    }

    let para = Paragraph::new(lines)
        .block(Block::default().title("inspector").borders(Borders::ALL))
        .wrap(Wrap { trim: true });
    frame.render_widget(para, area);
}

fn fit_width(text: &str, max_width: usize) -> String {
    if UnicodeWidthStr::width(text) <= max_width {
        return text.to_owned();
    }
    if max_width == 0 {
        return String::new();
    }

    let content_width = max_width.saturating_sub(1);
    let mut width = 0;
    let mut output = String::new();
    for character in text.chars() {
        let character_width = character.width().unwrap_or(0);
        if width + character_width > content_width {
            break;
        }
        output.push(character);
        width += character_width;
    }
    output.push('…');
    output
}

fn render_playback(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let turn = app.playback.turn;
    let final_turn = app.playback.final_turn();
    let width = area.width.saturating_sub(4) as usize;
    let pos = (turn * width).checked_div(final_turn).unwrap_or(0);
    let mut bar = String::new();
    for i in 0..width {
        if i == pos {
            bar.push('●');
        } else if i < pos {
            bar.push('━');
        } else {
            bar.push('─');
        }
    }
    let line = format!(
        "◀◀  ◀  ▶  ▶▶   turn {turn}/{final_turn}   {bar}   {:.1}×",
        app.playback.speed
    );
    let metrics = if let Some(report) = &app.solver.last_report {
        let costs = report
            .agents
            .iter()
            .filter_map(|(agent, outcome)| match outcome {
                crate::solver::AgentOutcome::Found { cost, .. }
                | crate::solver::AgentOutcome::Partial { cost, .. }
                | crate::solver::AgentOutcome::Fallback { cost, .. } => {
                    Some(format!("{agent}:{}", cost.display()))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(",");
        let moves = report
            .agents
            .values()
            .filter_map(|outcome| outcome.route())
            .map(|route| route.len().saturating_sub(1))
            .sum::<usize>();
        let visits = report
            .agents
            .values()
            .map(|outcome| match outcome {
                crate::solver::AgentOutcome::Found { visits, .. }
                | crate::solver::AgentOutcome::Partial { visits, .. }
                | crate::solver::AgentOutcome::Fallback { visits, .. }
                | crate::solver::AgentOutcome::NoPath { visits } => *visits,
                crate::solver::AgentOutcome::Error { .. } => 0,
            })
            .sum::<usize>();
        let mapf = report
            .mapf_makespan
            .map(|makespan| format!(" · makespan {makespan}"))
            .unwrap_or_default();
        let budget = report
            .budget_disclosure
            .as_ref()
            .map(|_| "budget unavailable · unbudgeted run · ")
            .unwrap_or_default();
        format!(
            "{budget}moves {moves} · visited {visits} · cost [{costs}] · solve {:.2} ms (instrumented){mapf} · returned-route playback",
            report.solve_ms,
        )
    } else {
        "no result".into()
    };
    let para = Paragraph::new(vec![Line::from(line), Line::from(metrics)])
        .block(Block::default().title("playback").borders(Borders::ALL));
    frame.render_widget(para, area);
}

fn render_help_footer(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let text = match app.workspace.mode {
        Mode::Edit => {
            "[/] level  +/- paint  x block  m map  M clear-map  v select  Shift-H/L move  J/K move-or-order  f field  Enter edit  a/d points  u undo"
        }
        Mode::Picker => "j/k select  Enter run  Esc cancel",
        Mode::Help => "Esc close help",
        Mode::Command => "Enter run command  Esc cancel",
        Mode::Run => {
            "Space play  ,/. or h/l step  0/$ ends  PgUp/PgDn seek  [/] speed  r reset  R solve"
        }
        _ => {
            "[/] level  HJKL pan  hjkl cursor  e edit  v select  g link-goal  U unlink  a solver  Space run  E editor  : cmd  ? help  q quit"
        }
    };
    let para = Paragraph::new(text).block(Block::default().borders(Borders::ALL));
    frame.render_widget(para, area);
}

fn render_status(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let text = if app.workspace.mode == Mode::Command {
        format!(":{}", app.workspace.command_buffer)
    } else if let Some(buffer) = &app.workspace.field_edit_buffer {
        format!("{} · field value: {buffer}", app.workspace.status)
    } else if let Some(buffer) = &app.workspace.mapping_edit_buffer {
        format!("{} · mapping: {buffer}", app.workspace.status)
    } else {
        format!("{} · {}", app.workspace.status, app.assignment_summary())
    };
    frame.render_widget(Paragraph::new(text), area);
}

// silence unused import warning helper
#[allow(dead_code)]
fn _route_point_turn(p: RoutePoint) -> usize {
    p.turn()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::{AgentRoute, RouteQuality};

    #[test]
    fn returned_routes_use_directional_segments_and_corners() {
        let timeline = RouteTimeline {
            agents: vec![AgentRoute {
                agent_iid: "a".into(),
                points: vec![
                    RoutePoint::grid(0, 0, 0),
                    RoutePoint::grid(1, 2, 0),
                    RoutePoint::grid(2, 2, 2),
                ],
                quality: RouteQuality::Found,
                hold_at_goal: true,
            }],
            final_turn: 2,
            ..RouteTimeline::default()
        };
        let cells = rasterize_routes(&timeline, 1, 16, (0, 0));
        assert_eq!(cells[&(1, 0)].glyph, "─");
        assert_eq!(cells[&(2, 0)].glyph, "╮");
        assert_eq!(cells[&(2, 1)].glyph, "│");
        assert!(cells[&(1, 0)].bright);
        assert!(!cells[&(2, 1)].bright);
    }

    #[test]
    fn diagonal_segments_use_requested_diagonal_glyphs() {
        let cells = bresenham((0, 2), (2, 0));
        assert_eq!(cells, vec![(0, 2), (1, 1), (2, 0)]);
        assert_eq!(route_glyph(&[(1, -1)]), "╱");
        assert_eq!(route_glyph(&[(1, 1)]), "╲");
    }
}
