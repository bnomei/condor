//! Composes Path Lab frames from the active LDtk level and the latest report.
//! Route segments and preview edits are canvas overlays, not IntGrid patches.

use std::collections::{BTreeMap, BTreeSet};

use condor_tui::{
    KeyBinding, Tone, fit_width, footer_line, inactive_selection_style, panel_block,
    selection_style, tone_name_style,
};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::{
    app::{App, Mode},
    document::TerrainKind,
    playback::{RoutePoint, RouteQuality, RouteTimeline, TurnClock},
    solver::preview::{
        BACKUP_HELP, BAY_HELP, CLEARANCE_HELP, Cheapest, DEPART_HELP, Decision, EDIT_HELP, Effect,
        FARE_HELP, HELP as PREVIEW_HELP, MENU_HELP, REROUTE_HELP, SHARED_HELP, SHORTCUT_HELP,
        ShortcutResult, TURN_HELP, WALK_HELP,
    },
};

use super::{
    bindings::{BROWSER, CANVAS, DETAIL, EDIT, GLOBAL, HELP_GROUPS, TIMELINE},
    browser::{detail_lines, picker_items, rows},
    layout::{modal_rect, path_layout},
    state::{BrowserNodeId, Overlay, PathFocus, PickerKind},
};

/// Draws one frame and updates pane focus, the canvas viewport, and list
/// navigation for the next input event.
pub fn render(frame: &mut Frame<'_>, app: &mut App) {
    let area = frame.area();
    let timeline_available = app.playback.timeline.is_some();
    let requested = app
        .workspace
        .focus
        .current()
        .copied()
        .unwrap_or(PathFocus::Canvas);
    let mut layout = path_layout(area, requested, timeline_available);
    app.workspace
        .focus
        .set_visible(layout.available_focus.iter().copied());
    let focused = app
        .workspace
        .focus
        .current()
        .copied()
        .unwrap_or(PathFocus::Canvas);
    if focused != requested && layout.compact {
        layout = path_layout(area, focused, timeline_available);
    }

    render_title(frame, layout.title, app);
    if let Some(canvas) = layout.canvas {
        let inner = panel_block("Canvas", focused == PathFocus::Canvas).inner(canvas);
        app.set_canvas_viewport(inner.width as usize, inner.height as usize);
        render_canvas(frame, canvas, app, focused == PathFocus::Canvas);
    }
    if let Some(browser) = layout.browser {
        render_browser(frame, browser, app, focused == PathFocus::Browser);
    }
    if let Some(detail) = layout.detail {
        render_detail(frame, detail, app, focused == PathFocus::Detail);
    }
    if let Some(timeline) = layout.timeline {
        render_timeline(frame, timeline, app, focused == PathFocus::Timeline);
    }
    if let Some(footer) = layout.footer {
        render_context_footer(frame, footer, app, focused);
    }
    render_status(frame, layout.status, app);
    if let Some(overlay) = app.workspace.overlay.clone() {
        render_overlay(frame, area, app, overlay);
    }
}

fn render_title(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let tone = if app.selected_solver_compatible() {
        Tone::Success
    } else {
        Tone::Error
    };
    let dirty = if app.world.is_dirty() { " [+]" } else { "" };
    let mode = if app.playback.clock == TurnClock::Playing {
        "PLAY"
    } else {
        match app.workspace.mode {
            Mode::Normal => "NORMAL",
            Mode::Edit => "EDIT",
        }
    };
    let focus = app
        .workspace
        .focus
        .current()
        .copied()
        .unwrap_or(PathFocus::Canvas);
    let project = app
        .world
        .root_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("project");
    if let Some(report) = &app.solver.last_report
        && let Some(preview) = report.preview()
    {
        let tone = if report.outcome == crate::BatchRunOutcome::AllFound {
            Tone::Success
        } else {
            Tone::Warning
        };
        if report.shared_preview.is_some() {
            if let Decision::Departures(d) = &preview.decision {
                let len = if area.width >= 80 { 36 } else { 8 };
                let timing = format!("spawn {}/{} · {}", d.spawn, d.horizon, d.summary());
                let role = if timing.chars().count() + len + 13 <= usize::from(area.width) {
                    "@ courier"
                } else {
                    "@"
                };
                let title = format!("{role} {:.len$} · {timing}", d.iid());
                let browse = if d.can_browse() { "< > spawn · " } else { "" };
                let controls = if app.playback.timeline.is_some() {
                    "Space play · R tracks"
                } else {
                    "P retry"
                };
                frame.render_widget(
                    Paragraph::new(vec![
                        Line::styled(title, tone_name_style(tone, true)),
                        Line::from(d.traffic()),
                        Line::from(format!("{browse}{controls} · {mode}{dirty}")),
                    ]),
                    area,
                );
                return;
            }
            let mut lines = vec![Line::styled(preview.summary(), tone_name_style(tone, true))];
            if let Decision::Reroute(c) = &preview.decision {
                if let Some(order) = c.orders.get(preview.selected) {
                    let len = if area.width >= 72 { 36 } else { 8 };
                    let label = if let crate::solver::AgentOutcome::Preview { preview, .. } =
                        &report.agents[&order.iid]
                        && order.repaired.is_some()
                    {
                        preview.summary()
                    } else if c
                        .direct_hits
                        .as_ref()
                        .is_some_and(|ids| ids.contains(&order.iid))
                    {
                        "direct hit".into()
                    } else {
                        "not hit".into()
                    };
                    lines.push(Line::from(format!(
                        "@ {:.len$} · {label}{dirty}",
                        order.iid
                    )));
                    // Both direction strings are ASCII, one byte per tick after zero.
                    let width = (usize::from(area.width).saturating_sub(20) / 2).max(1);
                    let start = app
                        .playback
                        .turn
                        .saturating_sub(width.div_ceil(2))
                        .min(order.issued.len().saturating_sub(width));
                    let end = (start + width).min(order.issued.len());
                    let window = |walk: &str| {
                        if walk.is_empty() {
                            return "stay".into();
                        }
                        format!(
                            "{}{}{}",
                            if start > 0 { "…" } else { "" },
                            &walk[start..end],
                            if end < walk.len() { "…" } else { "" }
                        )
                    };
                    let text = if let Some(walk) = &order.repaired {
                        format!("Issued {} → {}", window(&order.issued), window(walk))
                    } else {
                        // No repair timeline: summarize long final holds by count.
                        let trip = order.issued.trim_end_matches('.');
                        let waits = order.issued.len() - trip.len();
                        let text = if waits > 8 {
                            format!("Issued {trip} · wait {waits}")
                        } else {
                            format!("Issued {}", order.issued)
                        };
                        fit_width(&text, area.width as usize)
                    };
                    lines.push(Line::from(text));
                } else {
                    lines.push(Line::from("No orders issued · P retry"));
                    lines.push(Line::from(format!("Repair untested · {mode}{dirty}")));
                }
                frame.render_widget(Paragraph::new(lines), area);
                return;
            }
            if let Some((index, bay, charged)) = preview.selected_bay() {
                let [x, y] = bay.cell;
                let date = bay
                    .due
                    .as_ref()
                    .map_or(String::new(), |d| format!(" due {d}"));
                let fee = if charged { " +1" } else { "" };
                let len = if area.width >= 84 { 36 } else { 8 };
                lines.push(Line::from(format!(
                    "B{index} Goal {:.len$} ({x},{y}){date}{fee}",
                    bay.goal_iid
                )));
                let agent = match (&bay.agent_iid, bay.start) {
                    (Some(iid), Some([x, y])) => format!("Agent {iid:.len$} ({x},{y})"),
                    _ if report.outcome == crate::BatchRunOutcome::AllFound => "Unused".into(),
                    _ => "No plan".into(),
                };
                let play = if app.playback.timeline.is_some() {
                    " · Space play"
                } else {
                    ""
                };
                let marker = if bay.agent_iid.is_some() { "@ " } else { "" };
                lines.push(Line::from(format!(
                    "{marker}{agent} · < > bays{play}{dirty}"
                )));
                frame.render_widget(Paragraph::new(lines), area);
                return;
            }
            match &preview.decision {
                Decision::Visits { rank, budget, .. } => {
                    let round = preview.round().expect("visits batch");
                    let cap = budget.map_or_else(|| "off".into(), |v| v.to_string());
                    let visits = round.visits().expect("visits result");
                    lines.push(Line::from(round.visit_label(*rank)));
                    let play = if app.playback.timeline.is_some() {
                        " · Space play"
                    } else {
                        ""
                    };
                    lines.push(Line::from(format!(
                        "{visits} visits · cap {cap} · < > edits{play}"
                    )));
                    frame.render_widget(Paragraph::new(lines), area);
                    return;
                }
                Decision::Split { monitors, cut, .. } => {
                    if let Some((number, monitor)) = preview.selected_monitor() {
                        let [x, y] = monitor.cell;
                        let mark = if cut.contains(&monitor.cell) {
                            "X cut"
                        } else {
                            "M"
                        };
                        let cycle = if monitors.len() > 1 { " · < >" } else { "" };
                        lines.push(Line::from(format!(
                            "Monitor {number}/{} · {x},{y} · load {} · {mark}{cycle}",
                            monitors.len(),
                            monitor.load
                        )));
                    } else {
                        lines.push(Line::from("No watches outside depot"));
                    }
                }
                Decision::Field { .. } | Decision::Repair { .. } => {
                    let (iid, outcome) = app
                        .workspace
                        .browser
                        .selected_path_agent
                        .as_ref()
                        .and_then(|iid| report.agents.get_key_value(iid))
                        .unwrap_or_else(|| {
                            report.agents.first_key_value().expect("field participant")
                        });
                    if let crate::solver::AgentOutcome::Preview { preview: agent, .. } = outcome {
                        let label = preview
                            .round()
                            .and_then(|round| round.endpoint_label(iid))
                            .unwrap_or_else(|| agent.summary());
                        lines.push(Line::from(format!("Agent {iid:.8} · {label}")));
                    }
                }
                _ => lines.push(Line::from(format!(
                    "{} Agents refused · no routes",
                    report.agents.len()
                ))),
            }
            let controls = if app.playback.timeline.is_none() {
                "P retry"
            } else if matches!(focus, PathFocus::Canvas | PathFocus::Timeline) {
                "R prices · Space play/pause"
            } else {
                "R prices · Tab to Timeline"
            };
            let edits = if preview.round().is_some() {
                "< > edits · "
            } else {
                ""
            };
            lines.push(Line::from(format!("{edits}{controls} · {mode}{dirty}")));
            frame.render_widget(Paragraph::new(lines), area);
            return;
        }
        let agent = report.agents.keys().next().expect("single trip");
        let play = if app.playback.timeline.is_none() {
            "P retry"
        } else if matches!(focus, PathFocus::Canvas | PathFocus::Timeline) {
            "Space play"
        } else {
            "Tab to Timeline"
        };
        let trip = match &preview.decision {
            Decision::Clearance(plan) => {
                let edit = preview.selected;
                let play = if matches!(focus, PathFocus::Canvas | PathFocus::Timeline)
                    && app.playback.clock == TurnClock::Playing
                {
                    "Space pause"
                } else {
                    play
                };
                let mut title = format!("Edit {edit}/{} · < > edit · {play}", plan.edits);
                let mut hits = format!("Old {:?}  New {:?}", plan.original, plan.replacement);
                let mut pause = format!("Pause {:?}", plan.required);
                let width = usize::from(area.width);
                if hits.len().max(pause.len()) > width
                    && let Some(id) = plan.required.get(plan.ticket)
                {
                    // Page by required ID because the same ticket can affect
                    // both the original and replacement walks.
                    let hit = |set: &[usize]| if set.contains(id) { "yes" } else { "no" };
                    hits = format!(
                        "Old {}  New {}  [,] [.] IDs",
                        hit(&plan.original),
                        hit(&plan.replacement)
                    );
                    pause = format!("Pause {}/{}: {id}", plan.ticket + 1, plan.required.len());
                }
                let context = format!(" · {mode}{dirty} · {agent:.8}");
                if title.chars().count() + context.chars().count() <= width {
                    title.push_str(&context);
                }
                Some((title, hits, pause))
            }
            Decision::NoPair if preview.backup_cap.is_some() => Some((
                "No affordable pair".into(),
                "Check doors or raise the ceiling.".into(),
                play.into(),
            )),
            Decision::Invalid { reason } if preview.backup_cap.is_some() => {
                Some(("Invalid input".into(), reason.clone(), play.into()))
            }
            Decision::Refused { reason } if preview.backup_cap.is_some() => {
                Some(("Refused".into(), reason.clone(), play.into()))
            }
            Decision::Impossible | Decision::Invalid { .. } => Some((
                "Clearance · no script".into(),
                preview.summary(),
                format!("P retry · {mode}{dirty}"),
            )),
            Decision::Refused { reason } if preview.input.starts_with("clearance") => Some((
                "Clearance refused".into(),
                reason.clone(),
                format!("P retry · {mode}{dirty}"),
            )),
            Decision::Fares { fares, cap } => {
                let i = preview.selected;
                let mut title = preview.summary();
                let mut detail = String::from("+0…8");
                let mut hint = format!("< > fare · P clear · {mode}{dirty} · {agent:.8}");
                for (j, fare) in fares.iter().enumerate() {
                    let count = fare.count_label();
                    if i == j {
                        detail.push_str(&format!(" [{count}]"));
                    } else {
                        detail.push_str(&format!(" {count}"));
                    }
                }
                // A strict '>' followed by a full u128 needs all 40 columns.
                let width = usize::from(area.width);
                if title.chars().count().max(detail.chars().count()) > width {
                    title = format!("Fare {} (+{i}) · routes", fares[i].price);
                    detail = fares[i].count_label();
                    if detail.len() > width {
                        hint = detail.split_off(width);
                    }
                } else if title.chars().count() + cap.len() + 7 <= width {
                    title.push_str(&format!(" · cap {cap}"));
                }
                Some((title, detail, hint))
            }
            Decision::Shortcut { original, result } => {
                let index = preview.selected;
                let [x, y] = original[index];
                let action = match result {
                    ShortcutResult::Found { kept_indices, .. } => {
                        if kept_indices.binary_search(&index).is_ok() {
                            "kept"
                        } else {
                            "skipped"
                        }
                    }
                    ShortcutResult::Refused { .. } => "refused",
                };
                Some((
                    preview.summary(),
                    format!("Input #{index} ({x},{y}) · {action} · {agent:.8}"),
                    format!("< > input · {play} · {mode}{dirty}"),
                ))
            }
            Decision::Turns {
                wallet,
                result,
                thresholds,
                ..
            } => {
                let hint = if let Some(t) = thresholds.get(preview.selected) {
                    let cycle = if thresholds.len() > 1 { "< > " } else { "" };
                    let index = preview.selected + 1;
                    let n = thresholds.len();
                    let text = format!(
                        "{cycle}Threshold {index}/{n} · {} → {} bends",
                        t.fare, t.bends
                    );
                    if text.chars().count() > area.width as usize {
                        format!("{cycle}{index}/{n} · {} → {}", t.fare, t.bends)
                    } else {
                        text
                    }
                } else {
                    "No thresholds".into()
                };
                Some((
                    format!("Wallet {wallet} · {play} · {mode}{dirty}"),
                    result.summary(),
                    hint,
                ))
            }
            Decision::Backups {
                routes,
                doors,
                total,
                ..
            } => {
                let mut fares = format!("Fares 1:{}  2:{}", routes[0].fare, routes[1].fare);
                let legend = if doors.is_empty() {
                    " · no doors"
                } else {
                    " · doors: 1/2/–"
                };
                if fares.len() + legend.chars().count() <= area.width as usize {
                    fares.push_str(legend);
                }
                let mut controls = format!("< > switch · {play}");
                if preview.backup_cap.is_none() {
                    controls.push_str(&format!(" · {mode}{dirty}"));
                }
                Some((
                    format!("Backup {}/2 · total {total}", preview.selected + 1),
                    fares,
                    controls,
                ))
            }
            _ => None,
        };
        if let Some((mut title, detail, mut hint)) = trip {
            if let Some(cap) = preview.backup_cap {
                let width = usize::from(area.width);
                let limit = format!(" · node limit {}", cap.node_limit);
                if title.chars().count() + limit.chars().count() <= width {
                    title.push_str(&limit);
                } else {
                    title.push_str(&format!(" · ≤{} nodes", cap.node_limit));
                }
                // Omitting the label leaves 39 digits for a u128 in 40 columns.
                let each = format!("Each ≤{}", cap.ceiling);
                hint = if each.chars().count() + 3 + hint.chars().count() <= width {
                    format!("{each} · {hint}")
                } else if each.chars().count() <= width {
                    each
                } else {
                    fit_width(&format!("≤{}", cap.ceiling), width)
                };
                let context = format!(" · {mode}{dirty}");
                if hint.chars().count() + context.chars().count() <= width {
                    hint.push_str(&context);
                }
            }
            frame.render_widget(
                Paragraph::new(vec![
                    Line::styled(title, tone_name_style(tone, true)),
                    Line::from(detail),
                    Line::from(hint),
                ]),
                area,
            );
            return;
        }
        if let Decision::Cheapest {
            result,
            visits,
            budget,
            cap,
        } = &preview.decision
        {
            let mut detail = String::new();
            if let Some(price) = result.price() {
                detail.push_str(&format!("cost {price} · "));
            }
            if let Some(n) = cap {
                detail.push_str(&format!("cap {n} · "));
            }
            detail.push_str(&format!("{visits} visits"));
            if let Some(limit) = budget {
                detail.push_str(&format!(" · budget {limit}"));
            }
            let controls = match result {
                Cheapest::Count { .. } => "P walks N to play",
                Cheapest::Walks { alternatives, .. } => {
                    let cycle = if alternatives.len() > 1 {
                        "< > cycle · "
                    } else {
                        ""
                    };
                    let play = if matches!(focus, PathFocus::Canvas | PathFocus::Timeline) {
                        "Space play"
                    } else {
                        "Tab to Timeline"
                    };
                    &format!("{cycle}{play}")
                }
                _ => "P retry",
            };
            let lines = vec![
                Line::styled(preview.summary(), tone_name_style(tone, true)),
                Line::from(detail),
                Line::from(format!("{controls} · {mode}{dirty} · {agent:.8}")),
            ];
            frame.render_widget(Paragraph::new(lines), area);
            return;
        }
        let menu_title = match &preview.decision {
            Decision::Classes { menu, price } => {
                Some((menu, "Route Classes", format!("price {price}")))
            }
            Decision::Detours { menu, optimum, .. } => {
                Some((menu, "Two-Step Detours", format!("{optimum} + 2 steps")))
            }
            _ => None,
        };
        if let Some((menu, name, detail)) = menu_title {
            let cycle = if menu.can_cycle() { "< > rank · " } else { "" };
            let lines = vec![
                Line::styled(
                    format!("{name} · {}", menu.count_label()),
                    tone_name_style(tone, true),
                ),
                Line::from(format!("{} · {detail}", menu.summary())),
                Line::from(format!("{cycle}{play} · {mode}{dirty} · {agent:.8}")),
            ];
            frame.render_widget(Paragraph::new(lines), area);
            return;
        }
        if let Decision::DoorPairs {
            price,
            singles,
            pairs,
        } = &preview.decision
        {
            let mut lines = vec![Line::styled(
                format!("Door Pairs · base {price} · {mode}{dirty} · {agent:.8}"),
                tone_name_style(Tone::Accent, true),
            )];
            if let Some((number, cut)) = preview.selected_cut() {
                let [x, y] = cut.cells[0];
                let label = if let Some([u, v]) = cut.cells.get(1) {
                    format!("Pair {number}/{} · {x},{y} + {u},{v}", pairs.len())
                } else {
                    format!("Single {number}/{} · {x},{y}", singles.len())
                };
                lines.push(Line::from(if singles.len() + pairs.len() > 1 {
                    format!("{label}  < > cycle")
                } else {
                    label
                }));
                lines.push(match &cut.effect {
                    Effect::Increased { price } => Line::styled(
                        format!("Cost increases to {price}"),
                        tone_name_style(Tone::Warning, true),
                    ),
                    Effect::Disconnected => {
                        Line::styled("Disconnected", tone_name_style(Tone::Error, true))
                    }
                });
            } else {
                lines.push(Line::from("No critical singles or minimal pairs"));
            }
            frame.render_widget(Paragraph::new(lines), area);
            return;
        }
        let mut context = format!(
            "{mode}{dirty} · {} · Agent {agent:.8} · {focus:?}",
            app.world.active_handle().identifier
        );
        let solver = format!(" · r: {}", app.solver.descriptor().title);
        if context.chars().count() + solver.chars().count() <= area.width as usize {
            context.push_str(&solver);
        }
        let mut lines = Vec::new();
        if area.height >= 2 {
            lines.push(Line::from(vec![
                Span::styled("Preview  ", tone_name_style(Tone::Accent, true)),
                Span::raw(fit_width(
                    &preview.input,
                    area.width.saturating_sub(9) as usize,
                )),
            ]));
        }
        lines.push(Line::styled(preview.summary(), tone_name_style(tone, true)));
        if let Decision::Ranked { alternatives, .. } = &preview.decision {
            let rank = if alternatives.len() > 1 {
                "< > rank · "
            } else {
                ""
            };
            let play = if matches!(focus, PathFocus::Canvas | PathFocus::Timeline) {
                "Space play/pause"
            } else {
                "Tab to Timeline"
            };
            lines.push(Line::from(format!(
                "{rank}{play} · {mode}{dirty} · {agent:.8}"
            )));
        } else {
            lines.push(Line::from(fit_width(&context, area.width as usize)));
        }
        frame.render_widget(Paragraph::new(lines), area);
        return;
    }
    let line = Line::from(vec![
        Span::styled(
            format!(
                "{project} / {}{dirty} · ",
                app.world.active_handle().identifier
            ),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::styled(app.solver.descriptor().title, tone_name_style(tone, true)),
        Span::styled(
            format!(" · {mode} · {focus:?} · {:.1}×", app.playback.speed),
            Style::default().add_modifier(Modifier::BOLD),
        ),
    ]);
    frame.render_widget(
        Paragraph::new(line).block(panel_block("Path Lab", false)),
        area,
    );
}

fn render_canvas(frame: &mut Frame<'_>, area: Rect, app: &App, focused: bool) {
    let block = panel_block("Canvas", focused);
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
        .map(|timeline| timeline.positions_at(app.playback.turn))
        .unwrap_or_default();
    let moving: BTreeSet<&str> = positions.keys().map(String::as_str).collect();
    let preview = app.solver.last_report.as_ref().and_then(|r| r.preview());
    let shortcut = matches!(
        preview.map(|p| &p.decision),
        Some(Decision::Shortcut { .. })
    );
    let clearance = matches!(preview.map(|p| &p.decision), Some(Decision::Clearance(_)));
    let bay = preview
        .and_then(|p| p.selected_bay())
        .map(|(_, bay, _)| bay);
    let bay_agent = bay.and_then(|bay| bay.agent_iid.as_deref());
    let reroute = preview.and_then(|p| match &p.decision {
        Decision::Reroute(c) => c.orders.get(p.selected).map(|order| (c.closed, order)),
        _ => None,
    });
    let courier = match preview.map(|p| &p.decision) {
        Some(Decision::Departures(d)) => Some(d.iid()),
        _ => None,
    };
    let cut = preview.and_then(|p| p.selected_cut());
    let marker = preview.and_then(|p| p.round()).and_then(|r| r.marker());
    let edits: BTreeMap<_, _> = preview.into_iter().flat_map(|p| p.edited_cells()).collect();
    let shared = app
        .solver
        .last_report
        .as_ref()
        .is_some_and(|r| r.shared_preview.is_some());
    let pending = if shared
        || shortcut
        || clearance
        || preview.is_some_and(|p| {
            matches!(
                p.decision,
                Decision::Ranked { .. }
                    | Decision::Turns { .. }
                    | Decision::Backups { .. }
                    | Decision::Cheapest { .. }
                    | Decision::Classes { .. }
                    | Decision::Detours { .. }
            )
        }) {
        Tone::Accent
    } else {
        Tone::Muted
    };
    let routes = app
        .playback
        .timeline
        .as_ref()
        .map(|timeline| {
            rasterize_routes(
                timeline,
                app.playback.turn,
                surface.grid_size,
                surface.layer_offset,
                reroute.map(|(_, order)| order.iid.as_str()).or(app
                    .workspace
                    .browser
                    .selected_path_agent
                    .as_deref()),
                pending,
            )
        })
        .unwrap_or_default();
    let cam_x = app.workspace.camera.0.max(0) as usize;
    let cam_y = app.workspace.camera.1.max(0) as usize;
    // The last row and column of vertices are outside the cell raster.
    let row_count = (surface.grid_height as usize + usize::from(shortcut))
        .saturating_sub(cam_y)
        .min(inner.height as usize);
    let col_count = (surface.grid_width as usize + usize::from(shortcut))
        .saturating_sub(cam_x)
        .min(inner.width as usize);
    let mut lines = Vec::with_capacity(row_count);
    for row in 0..row_count {
        let y = cam_y + row;
        let mut spans = Vec::with_capacity(col_count);
        for col in 0..col_count {
            let x = cam_x + col;
            let cell = x < surface.grid_width as usize && y < surface.grid_height as usize;
            let index = y * surface.grid_width as usize + x;
            let value = surface.int_grid_csv.get(index).copied().unwrap_or(0);
            let rgb = if cell && surface.has_authored_int_grid {
                surface.value_mapping.color(value, surface.bg_color)
            } else {
                surface.bg_color
            };
            let mut glyph = if !cell || !surface.has_authored_int_grid {
                " ".to_owned()
            } else if matches!(surface.terrain(value), Some(TerrainKind::Blocked)) {
                "█".to_owned()
            } else {
                "·".to_owned()
            };
            let mut fg = Color::Gray;
            let mut modifiers = Modifier::empty();
            if let Some(route) = routes.get(&(x, y)) {
                glyph = route.glyph.into();
                fg = route.color;
                modifiers = route.modifiers;
            }
            for entity in &surface.entities {
                if entity.grid != (x as i64, y as i64) {
                    continue;
                }
                // Hide the courier's authored start even before spawn, when
                // the courier has no playback position.
                if entity.identifier == app.world.assignment.config.agent_identifier
                    && (moving.contains(entity.iid.as_str())
                        || courier == Some(entity.iid.as_str()))
                {
                    continue;
                }
                if entity.identifier == app.world.assignment.config.agent_identifier {
                    glyph = "A".into();
                    fg = Tone::Accent.color();
                } else if entity.identifier == app.world.assignment.config.goal_identifier {
                    glyph = "G".into();
                    fg = Tone::Warning.color();
                } else {
                    glyph = "o".into();
                    fg = Color::White;
                }
            }
            if let Some(bay) = bay {
                if bay.cell == [x, y] {
                    glyph = "B".into();
                    fg = Tone::Warning.color();
                }
                if positions.is_empty() && bay.start == Some([x, y]) {
                    glyph = "@".into();
                    fg = Tone::Accent.color();
                }
            }
            if let Some(Decision::Backups { doors, routes, .. }) = preview.map(|p| &p.decision)
                && doors.contains(&[x, y])
            {
                glyph = match routes.iter().position(|card| card.uses.contains(&[x, y])) {
                    Some(i) => (i + 1).to_string(),
                    None => "–".into(),
                };
                fg = Tone::Warning.color();
                modifiers = Modifier::BOLD;
            }
            for (agent, point) in &positions {
                if point.as_grid_cell_in_layer(surface.grid_size, surface.layer_offset)
                    == Some((x, y))
                {
                    // Shared previews reserve X and M for cuts and monitors.
                    glyph = if shortcut
                        || clearance
                        || bay_agent == Some(agent)
                        || courier == Some(agent)
                        || reroute.is_some_and(|(_, order)| &order.iid == agent)
                    {
                        "@"
                    } else if shared {
                        "●"
                    } else {
                        agent_glyph(agent)
                    }
                    .into();
                    fg = Tone::Success.color();
                    modifiers = Modifier::BOLD;
                }
            }
            if app.workspace.show_numeric_overlay && glyph == "·" && value != 0 {
                glyph = char::from_digit(value as u32, 10)
                    .unwrap_or('#')
                    .to_string();
            }
            if let Some((closed, order)) = reroute {
                if closed == [x, y] {
                    glyph = "×".into();
                    fg = Tone::Error.color();
                    modifiers = Modifier::BOLD;
                } else if positions.is_empty() && order.start == [x, y] {
                    glyph = "@".into();
                    fg = Tone::Accent.color();
                }
            }
            if let Some(&open) = edits.get(&[x, y]) {
                if !open {
                    glyph = "×".into();
                    fg = Tone::Error.color();
                } else if !routes.contains_key(&(x, y))
                    && !matches!(glyph.as_str(), "●" | "A" | "G")
                {
                    glyph = "+".into();
                    fg = Tone::Success.color();
                }
                modifiers = Modifier::BOLD;
            }
            if marker == Some([x, y]) {
                glyph = "V".into();
                fg = Tone::Warning.color();
                modifiers = Modifier::BOLD;
            }
            if cut.is_some_and(|(_, cut)| cut.cells.contains(&[x, y])) {
                glyph = "X".into();
                fg = Tone::Warning.color();
                modifiers = Modifier::BOLD;
            }
            if let Some(Decision::Split { monitors, cut, .. }) = preview.map(|p| &p.decision)
                && monitors.iter().any(|m| m.cell == [x, y])
            {
                glyph = if cut.contains(&[x, y]) { "X" } else { "M" }.into();
                fg = Tone::Warning.color();
                modifiers = Modifier::BOLD;
            }
            let style = if app.workspace.cursor == (x as i64, y as i64) {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(fg)
                    .bg(Color::Rgb(rgb.r, rgb.g, rgb.b))
                    .add_modifier(modifiers)
            };
            spans.push(Span::styled(glyph, style));
        }
        lines.push(Line::from(spans));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

fn render_browser(frame: &mut Frame<'_>, area: Rect, app: &mut App, focused: bool) {
    let title = if app.workspace.browser.filter.is_empty() {
        "Browser".into()
    } else {
        format!("Browser /{}", app.workspace.browser.filter)
    };
    let block = panel_block(title, focused);
    let inner = block.inner(area);
    let visible = rows(app);
    app.workspace
        .browser
        .nav
        .set_page_len(inner.height as usize);
    let selected = app
        .workspace
        .browser
        .selected
        .as_ref()
        .and_then(|id| visible.iter().position(|row| &row.id == id))
        .unwrap_or_else(|| {
            app.workspace
                .browser
                .nav
                .selected()
                .min(visible.len().saturating_sub(1))
        });
    app.workspace.browser.nav.select(visible.len(), selected);
    if app.workspace.browser.selected.is_none() {
        app.workspace.browser.selected = visible.get(selected).map(|row| row.id.clone());
    }
    let range = app.workspace.browser.nav.visible_range(visible.len());
    let items = visible[range.clone()]
        .iter()
        .map(|row| {
            let marker = if row.expandable {
                if app.workspace.browser.expanded.contains(&row.id) {
                    "-"
                } else {
                    "+"
                }
            } else {
                match row.tone {
                    Tone::Success => "✓",
                    Tone::Warning => "!",
                    Tone::Error => "×",
                    _ => "·",
                }
            };
            ListItem::new(Line::from(vec![
                Span::raw(format!("{}{} ", "  ".repeat(row.depth), marker)),
                Span::styled(row.label.clone(), Style::default().fg(row.tone.color())),
                Span::styled(
                    format!("  {}", row.detail),
                    Style::default().fg(Color::DarkGray),
                ),
            ]))
        })
        .collect::<Vec<_>>();
    let mut state = ListState::default().with_selected(selected.checked_sub(range.start));
    frame.render_stateful_widget(
        List::new(items).block(block).highlight_style(if focused {
            selection_style()
        } else {
            inactive_selection_style()
        }),
        area,
        &mut state,
    );
}

fn render_detail(frame: &mut Frame<'_>, area: Rect, app: &mut App, focused: bool) {
    let block = panel_block("Detail", focused);
    let inner = block.inner(area);
    app.workspace
        .browser
        .path_step_nav
        .set_page_len(inner.height.saturating_sub(2) as usize);
    let mut lines = detail_lines(app, app.workspace.browser.selected.as_ref());
    if !matches!(
        app.workspace.browser.selected,
        Some(BrowserNodeId::ResultPath(_))
    ) {
        lines = lines
            .into_iter()
            .skip(app.workspace.browser.detail_scroll)
            .collect();
    }
    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_timeline(frame: &mut Frame<'_>, area: Rect, app: &App, focused: bool) {
    let turn = app.playback.turn;
    let final_turn = app.playback.final_turn();
    let width = area.width.saturating_sub(4) as usize;
    let marker = (turn * width).checked_div(final_turn).unwrap_or(0);
    let bar = (0..width)
        .map(|index| {
            if index == marker {
                '●'
            } else if index < marker {
                '━'
            } else {
                '─'
            }
        })
        .collect::<String>();
    let metrics = app.solver.last_report.as_ref().map_or_else(
        || "! no result".into(),
        |report| {
            if let Some(Decision::Clearance(_)) = report.preview().map(|p| &p.decision)
                && let Some(timeline) = &app.playback.timeline
                && let Some((x, y)) = timeline.agents[0].points[turn].as_grid_cell()
            {
                let state = if turn == final_turn {
                    "parked"
                } else {
                    "courier"
                };
                return format!("@ {state} ({x},{y}) · tick {turn}");
            }
            if let Some(Decision::Shortcut {
                result: ShortcutResult::Found { kept_indices, .. },
                ..
            }) = report.preview().map(|p| &p.decision)
                && let Some(timeline) = &app.playback.timeline
                && let RoutePoint::Planar { x, y, .. } = timeline.agents[0].points[turn]
            {
                return format!(
                    "@ #{} ({x},{y}) · leg {turn}/{final_turn}",
                    kept_indices[turn]
                );
            }
            if let Some(preview) = report.preview()
                && let Decision::Reroute(c) = &preview.decision
            {
                let order = &c.orders[preview.selected];
                let (x, y) = report.agents[&order.iid].route().unwrap()[turn]
                    .as_grid_cell()
                    .unwrap();
                if turn == 0 {
                    return format!("@ start ({x},{y}) · issued → repaired");
                }
                let step = |walk: &str| match walk.as_bytes()[turn - 1] {
                    b'.' => "wait".into(),
                    step => char::from(step).to_string(),
                };
                return format!(
                    "@ ({x},{y}) · {} → {}",
                    step(&order.issued),
                    step(order.repaired.as_ref().unwrap())
                );
            }
            if let Some(Decision::Departures(d)) = report.preview().map(|p| &p.decision) {
                let state = match report.agents[d.iid()].route() {
                    None => "absent",
                    Some(_) if turn < d.spawn => "absent",
                    Some(route) if turn >= route.last().unwrap().turn() => "parked",
                    Some(_) if turn == d.spawn => "spawn",
                    Some(route) => {
                        let i = turn - d.spawn;
                        if route[i].as_grid_cell() == route[i - 1].as_grid_cell() {
                            "wait"
                        } else {
                            "move"
                        }
                    }
                };
                return if report.agents[d.iid()].route().is_some() {
                    format!("@ {state} · hold through {final_turn}")
                } else {
                    "@ absent · fixed traffic only".into()
                };
            }
            if report.preview().is_some() {
                return format!(
                    "{} · {final_turn} steps · {:.2} ms",
                    report.solver, report.solve_ms
                );
            }
            let warning = report
                .budget_disclosure
                .as_ref()
                .map(|_| "! budget unavailable · unbudgeted run · ")
                .unwrap_or_default();
            format!(
                "{warning}{:?} · {} agents · solve {:.2} ms",
                report.outcome,
                report.agents.len(),
                report.solve_ms
            )
        },
    );
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(format!(
                "turn {turn}/{final_turn}  {bar}  {:.1}×",
                app.playback.speed
            )),
            Line::from(metrics),
        ])
        .block(panel_block("Timeline", focused)),
        area,
    );
}

fn render_context_footer(frame: &mut Frame<'_>, area: Rect, app: &App, focus: PathFocus) {
    let pane = match focus {
        PathFocus::Canvas => CANVAS,
        PathFocus::Browser => BROWSER,
        PathFocus::Detail => DETAIL,
        PathFocus::Timeline => TIMELINE,
    };
    let edit = if app.workspace.mode == Mode::Edit {
        EDIT
    } else {
        &[]
    };
    // Omit a whole hint rather than separating a key from its action.
    let mut room = usize::from(area.width);
    let mut line = Line::default();
    for binding in pane.iter().chain(edit).chain(GLOBAL) {
        let hint = footer_line(std::slice::from_ref(binding));
        let width = hint.width();
        if width == 0 || width + 2 > room {
            continue;
        }
        if !line.spans.is_empty() {
            line.push_span("  ");
        }
        line.spans.extend(hint.spans);
        room -= width + 2;
    }
    frame.render_widget(
        Paragraph::new(line).block(Block::default().borders(Borders::ALL)),
        area,
    );
}

fn render_status(frame: &mut Frame<'_>, area: Rect, app: &App) {
    if area.height == 0 {
        return;
    }
    let text = match &app.workspace.overlay {
        Some(Overlay::Command(edit)) => format!(":{}", edit.text()),
        Some(Overlay::Search(search)) => format!("/{}", search.draft.text()),
        Some(Overlay::FieldEdit(field)) => {
            format!("{}: {}", field.field_id, field.edit.text())
        }
        Some(Overlay::MappingEdit(mapping)) => {
            format!("terrain {}: {}", mapping.value, mapping.edit.text())
        }
        Some(Overlay::Picker(picker)) if picker.filter_edit.is_some() => format!(
            "/{}",
            picker
                .filter_edit
                .as_ref()
                .map(|edit| edit.draft.text())
                .unwrap_or_default()
        ),
        _ => {
            let status = &app.workspace.status;
            let full = format!("{status} · {}", app.assignment_summary());
            if Line::raw(&full).width() <= usize::from(area.width) {
                full
            } else {
                fit_width(status, area.width as usize)
            }
        }
    };
    frame.render_widget(
        Paragraph::new(Span::styled(
            text,
            Style::default().fg(app.workspace.status_tone.color()),
        )),
        area,
    );
}

fn render_overlay(frame: &mut Frame<'_>, screen: Rect, app: &mut App, overlay: Overlay) {
    let area = modal_rect(screen);
    frame.render_widget(Clear, area);
    match overlay {
        Overlay::Help { scroll } => render_help(frame, area, scroll),
        Overlay::Picker(mut picker) => {
            let block = modal_block(picker_label(picker.kind), area);
            let inner = block.inner(area);
            frame.render_widget(block, area);
            let sections = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Min(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                ])
                .split(inner);
            picker.nav.set_page_len(sections[0].height as usize);
            let query = picker
                .filter_edit
                .as_ref()
                .map_or(picker.query.as_str(), |filter| filter.draft.text());
            let items = picker_items(app, picker.kind, query);
            let selected = picker
                .selected_id
                .as_deref()
                .and_then(|id| items.iter().position(|item| item.id == id))
                .unwrap_or_else(|| picker.nav.selected().min(items.len().saturating_sub(1)));
            picker.nav.select(items.len(), selected);
            picker.selected_id = items.get(selected).map(|item| item.id.clone());
            let range = picker.nav.visible_range(items.len());
            let list = items[range.clone()]
                .iter()
                .map(|item| {
                    let symbol = match item.tone {
                        Tone::Success => "✓",
                        Tone::Warning => "!",
                        Tone::Error => "×",
                        _ => "·",
                    };
                    ListItem::new(Line::from(vec![
                        Span::styled(
                            format!("{symbol} {}", item.label),
                            Style::default().fg(item.tone.color()),
                        ),
                        Span::styled(
                            format!("  {}", item.detail),
                            Style::default().fg(Color::DarkGray),
                        ),
                    ]))
                })
                .collect::<Vec<_>>();
            let mut state = ListState::default().with_selected(selected.checked_sub(range.start));
            frame.render_stateful_widget(
                List::new(list).highlight_style(selection_style()),
                sections[0],
                &mut state,
            );
            let controls = if picker.filter_edit.is_some() {
                "typing filter · Enter keep · Esc restore"
            } else if inner.width < 57 {
                "j/k · / filter · Enter apply · Esc cancel"
            } else {
                "j/k move · J/K page · / filter · Enter apply · Esc cancel"
            };
            frame.render_widget(
                Paragraph::new(controls).style(Style::default().fg(Tone::Accent.color())),
                sections[1],
            );
            frame.render_widget(
                Paragraph::new(app.workspace.status.as_str())
                    .style(Style::default().fg(app.workspace.status_tone.color())),
                sections[2],
            );
            app.workspace.overlay = Some(Overlay::Picker(picker));
        }
        Overlay::Search(search) => {
            render_prompt(frame, area, "Browser search", search.draft.text(), app)
        }
        Overlay::Command(edit) if edit.text().starts_with("preview ") => {
            let area = if area.height < 25 || area.width < 50 {
                screen
            } else {
                area
            };
            frame.render_widget(Clear, area);
            let block = modal_block("Preview · Enter run · Esc cancel", area);
            let inner = block.inner(area);
            frame.render_widget(block, area);
            let [input, hints] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
            let offset = (edit.cursor() + 2).saturating_sub(input.width as usize);
            frame.render_widget(
                Paragraph::new(format!(":{}", edit.text()))
                    .style(tone_name_style(Tone::Accent, true))
                    .scroll((0, offset.min(u16::MAX as usize) as u16)),
                input,
            );
            if input.width > 0 && input.height > 0 {
                frame.set_cursor_position((input.x + (edit.cursor() + 1 - offset) as u16, input.y));
            }
            let help = match edit.text().split_whitespace().nth(1) {
                Some("clearance") => Paragraph::new(CLEARANCE_HELP),
                Some("shortcut") => Paragraph::new(SHORTCUT_HELP),
                Some("depart") => Paragraph::new(DEPART_HELP),
                Some("reroute") => Paragraph::new(REROUTE_HELP),
                Some("assign" | "delays") => Paragraph::new(BAY_HELP),
                None => match app.world.active_surface() {
                    Ok(surface)
                        if crate::solver::effective_execution_mode(&surface)
                            == crate::corpus::ExecutionMode::JointMapf =>
                    {
                        Paragraph::new(format!(
                            "reroute H X,Y · named orders\ndepart H T · named courier (A)\n{BAY_HELP}"
                        ))
                    }
                    Ok(surface)
                        if crate::solver::effective_endpoint_space(&surface)
                            == crate::corpus::EndpointSpace::GridContinuous =>
                    {
                        Paragraph::new(SHORTCUT_HELP)
                    }
                    _ => Paragraph::new(preview_help()),
                },
                Some("fares") => Paragraph::new(FARE_HELP),
                Some("count" | "walks") => Paragraph::new(WALK_HELP),
                Some("turns") => Paragraph::new(TURN_HELP),
                Some("backups") => Paragraph::new(BACKUP_HELP),
                Some("classes" | "detours") => Paragraph::new(MENU_HELP),
                Some("field" | "split") => Paragraph::new(SHARED_HELP),
                Some("repair" | "visits") => Paragraph::new(EDIT_HELP),
                _ => Paragraph::new(preview_help()),
            };
            frame.render_widget(help.wrap(Wrap { trim: false }), hints);
        }
        Overlay::Command(edit) => {
            render_prompt(frame, area, "Command", &format!(":{}", edit.text()), app)
        }
        Overlay::FieldEdit(field) => render_prompt(
            frame,
            area,
            &format!("Field {} ({})", field.field_id, field.field_type),
            field.edit.text(),
            app,
        ),
        Overlay::MappingEdit(mapping) => render_prompt(
            frame,
            area,
            &format!("Terrain {} mapping", mapping.value),
            mapping.edit.text(),
            app,
        ),
    }
}

fn preview_help() -> Vec<Line<'static>> {
    let mut lines = vec![Line::styled(
        ":preview pins → retry  :preview clear → reset",
        tone_name_style(Tone::Reference, true),
    )];
    lines.extend(
        PREVIEW_HELP
            .lines()
            .map(|line| match line.split_once("  ") {
                Some((example, label)) => Line::from(vec![
                    Span::styled(
                        format!("{example}  "),
                        Style::default().fg(Tone::Accent.color()),
                    ),
                    Span::raw(label),
                ]),
                None => Line::from(line),
            }),
    );
    lines
}

fn render_help(frame: &mut Frame<'_>, area: Rect, scroll: usize) {
    let mut lines = Vec::new();
    for (group, bindings) in HELP_GROUPS {
        lines.push(Line::styled(
            *group,
            Style::default()
                .fg(Tone::Reference.color())
                .add_modifier(Modifier::BOLD),
        ));
        for command in KeyBinding::visible_commands(bindings) {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {:<12}", command.keys()),
                    Style::default().fg(Tone::Accent.color()),
                ),
                Span::raw(command.label()),
            ]));
        }
    }
    lines.extend([
        Line::from(""),
        Line::styled("Commands", Style::default().fg(Tone::Reference.color())),
        Line::from("  :w  :q  :wq  :e!  :external-edit  :reroll-goals"),
        Line::from(
            "  :set budget|hpa-cluster|flow-limit|mapf-objective|mapf-horizon|tra-policy VALUE",
        ),
        Line::from("  :set agent|goal|agent-goal-ref|obstacle|nav-cell|nav-portal NAME"),
        Line::styled(
            "Esc closes one layer · base Esc leaves Edit only · q quits",
            Style::default().fg(Tone::Muted.color()),
        ),
    ]);
    lines.extend(preview_help());
    lines.extend(CLEARANCE_HELP.lines().map(Line::from));
    lines.extend(SHORTCUT_HELP.lines().map(Line::from));
    lines.extend(WALK_HELP.lines().map(Line::from));
    lines.extend(MENU_HELP.lines().map(Line::from));
    lines.extend(SHARED_HELP.lines().map(Line::from));
    lines.extend(EDIT_HELP.lines().map(Line::from));
    lines.extend(REROUTE_HELP.lines().map(Line::from));
    lines.extend(DEPART_HELP.lines().map(Line::from));
    lines.extend(BAY_HELP.lines().map(Line::from));
    frame.render_widget(
        Paragraph::new(lines)
            .scroll((scroll.min(u16::MAX as usize) as u16, 0))
            .block(modal_block("Help · j/k scroll · Esc close", area))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_prompt(frame: &mut Frame<'_>, area: Rect, title: &str, value: &str, app: &App) {
    let block = modal_block(format!("{title} · Enter apply · Esc cancel"), area);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(inner);
    frame.render_widget(Paragraph::new(value), sections[0]);
    frame.render_widget(
        Paragraph::new(app.workspace.status.as_str())
            .style(Style::default().fg(app.workspace.status_tone.color())),
        sections[1],
    );
}

fn modal_block(title: impl Into<String>, area: Rect) -> Block<'static> {
    if area.height <= 6 {
        Block::default()
    } else {
        Block::default()
            .title(title.into())
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .border_style(Style::default().fg(Tone::Reference.color()))
    }
}

fn picker_label(kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Level => "Levels",
        PickerKind::Terrain => "Terrain",
        PickerKind::Entity => "Entities",
        PickerKind::Assignment => "Assignments",
        PickerKind::Case => "Cases",
        PickerKind::Solver => "Solvers",
        PickerKind::ResultAgent => "Result agents",
        PickerKind::Goal => "Goals",
    }
}

#[derive(Clone, Copy, Debug)]
struct RouteCell {
    glyph: &'static str,
    color: Color,
    modifiers: Modifier,
}

type RouteConnections = BTreeMap<(i64, i64), (Vec<(i64, i64)>, bool, RouteQuality, bool)>;

// Overlapping routes share a glyph. Any elapsed segment marks the cell as
// visited, but the selected Agent's route quality takes precedence for color.
fn rasterize_routes(
    timeline: &RouteTimeline,
    turn: usize,
    grid_size: i64,
    layer_offset: (i64, i64),
    selected_agent: Option<&str>,
    pending: Tone,
) -> BTreeMap<(usize, usize), RouteCell> {
    let mut connections = RouteConnections::new();
    for agent in &timeline.agents {
        if agent.points.first().is_some_and(|p| p.turn() > turn) {
            continue;
        }
        let selected = selected_agent == Some(agent.agent_iid.as_str());
        for point in &agent.points {
            if let Some(cell) = route_cell(*point, grid_size, layer_offset) {
                let entry = connections.entry(cell).or_insert((
                    Vec::new(),
                    point.turn() <= turn,
                    agent.quality,
                    selected,
                ));
                entry.1 |= point.turn() <= turn;
                if selected || !entry.3 {
                    entry.2 = agent.quality;
                }
                entry.3 |= selected;
            }
        }
        for pair in agent.points.windows(2) {
            let (Some(start), Some(end)) = (
                route_cell(pair[0], grid_size, layer_offset),
                route_cell(pair[1], grid_size, layer_offset),
            ) else {
                continue;
            };
            for segment in bresenham(start, end).windows(2) {
                let from = segment[0];
                let to = segment[1];
                let direction = ((to.0 - from.0).signum(), (to.1 - from.1).signum());
                connections
                    .entry(from)
                    .or_insert((Vec::new(), false, agent.quality, selected))
                    .0
                    .push(direction);
                connections
                    .entry(to)
                    .or_insert((Vec::new(), false, agent.quality, selected))
                    .0
                    .push((-direction.0, -direction.1));
                for cell in [from, to] {
                    if let Some(entry) = connections.get_mut(&cell) {
                        entry.1 |= pair[1].turn() <= turn;
                        if selected || !entry.3 {
                            entry.2 = agent.quality;
                        }
                        entry.3 |= selected;
                    }
                }
            }
        }
    }
    connections
        .into_iter()
        .filter_map(|((x, y), (directions, elapsed, quality, selected))| {
            (x >= 0 && y >= 0).then_some((
                (x as usize, y as usize),
                RouteCell {
                    glyph: route_glyph(&directions),
                    color: if elapsed {
                        route_color(quality)
                    } else {
                        pending.color()
                    },
                    modifiers: if selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    },
                },
            ))
        })
        .collect()
}

fn route_color(quality: RouteQuality) -> Color {
    match quality {
        RouteQuality::Found => Tone::Success.color(),
        RouteQuality::Partial | RouteQuality::Fallback => Tone::Warning.color(),
        RouteQuality::NoPath | RouteQuality::Error => Tone::Error.color(),
    }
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
    match (north, east, south, west) {
        (true, true, true, true) => "┼",
        (true, _, true, true) => "┤",
        (true, true, true, _) => "├",
        (_, true, true, true) => "┬",
        (true, true, _, true) => "┴",
        (true, false, true, false) => "│",
        (false, true, false, true) => "─",
        (true, true, false, false) => "╰",
        (false, true, true, false) => "╭",
        (false, false, true, true) => "╮",
        (true, false, false, true) => "╯",
        _ => match directions.first().copied().unwrap_or((0, 0)) {
            (x, y) if x * y < 0 => "╱",
            (x, y) if x != 0 && y != 0 => "╲",
            _ => "•",
        },
    }
}

fn agent_glyph(agent_iid: &str) -> &'static str {
    const LETTERS: &[&str] = &[
        "A", "B", "C", "D", "E", "F", "H", "I", "J", "K", "M", "N", "O", "P", "Q", "R", "S", "T",
        "V", "W", "X", "Y", "Z",
    ];
    let hash = agent_iid.bytes().fold(0usize, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(byte as usize)
    });
    LETTERS[hash % LETTERS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::AgentRoute;

    #[test]
    fn returned_routes_preserve_quality_and_directional_geometry() {
        let timeline = RouteTimeline {
            agents: vec![AgentRoute {
                agent_iid: "a".into(),
                points: vec![
                    RoutePoint::grid(0, 0, 0),
                    RoutePoint::grid(1, 2, 0),
                    RoutePoint::grid(2, 2, 2),
                ],
                quality: RouteQuality::Partial,
                hold_at_goal: false,
            }],
            final_turn: 2,
            ..RouteTimeline::default()
        };
        let cells = rasterize_routes(&timeline, 1, 16, (0, 0), Some("a"), Tone::Muted);
        assert_eq!(cells[&(1, 0)].glyph, "─");
        assert_eq!(cells[&(2, 0)].glyph, "╮");
        assert_eq!(cells[&(1, 0)].color, Tone::Warning.color());
        assert!(cells[&(1, 0)].modifiers.contains(Modifier::BOLD));
        assert_eq!(cells[&(2, 1)].color, Tone::Muted.color());
    }

    #[test]
    fn diagonal_segments_use_directional_glyphs() {
        assert_eq!(bresenham((0, 2), (2, 0)), vec![(0, 2), (1, 1), (2, 0)]);
        assert_eq!(route_glyph(&[(1, -1)]), "╱");
        assert_eq!(route_glyph(&[(1, 1)]), "╲");
    }
}
