//! Path Lab TUI input/render contracts (TestBackend).

use std::path::PathBuf;

use condor_path_lab::{
    App, Mode,
    command::{Command, parse_command},
    document::{DocumentPatch, TerrainKind},
    handle_key, render,
    solver::all_descriptors,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn sample_app() -> App {
    App::open(fixtures().join("world.ldtk")).expect("open fixture world")
}

fn copied_fixture_app() -> (App, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "condor-path-lab-tui-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("levels")).expect("fixture levels");
    let source = fixtures();
    for path in [
        "world.ldtk",
        "levels/level-0.ldtkl",
        "levels/entity-refs.ldtkl",
    ] {
        std::fs::copy(source.join(path), dir.join(path)).expect("copy fixture");
    }
    (
        App::open(dir.join("world.ldtk")).expect("open copied fixture"),
        dir,
    )
}

#[test]
fn command_parser_covers_handoff_verbs() {
    assert_eq!(parse_command(":reroll-goals"), Command::RerollGoals);
    assert_eq!(parse_command(":w"), Command::Write);
    assert_eq!(parse_command("q"), Command::Quit);
}

#[test]
fn dirty_quit_is_refused_in_normal_run_and_command_modes() {
    let mut app = sample_app();
    app.enter_edit();
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    );
    assert!(app.world.is_dirty());
    app.enter_normal();
    assert!(!handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)
    ));
    assert!(app.workspace.status.contains("unsaved changes"));
    app.enter_run();
    assert!(!handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)
    ));
    app.open_command();
    app.workspace.command_buffer = "q".into();
    assert!(!app.execute_command());
    assert!(app.world.is_dirty());
}

#[test]
fn failed_write_quit_keeps_dirty_memory_and_refuses_exit() {
    let (mut app, dir) = copied_fixture_app();
    app.enter_edit();
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    );
    assert!(app.world.is_dirty());
    // Change the owned external level after open so the save conflict path is real.
    let source = dir.join("levels/level-0.ldtkl");
    let mut bytes = std::fs::read(&source).expect("read external level");
    bytes.push(b' ');
    std::fs::write(&source, bytes).expect("external edit");
    app.workspace.command_buffer = "wq".into();
    assert!(!app.execute_command());
    assert!(app.world.is_dirty());
    assert!(app.workspace.status.contains("save failed"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn blocked_toggle_restores_each_cells_authored_value() {
    let mut app = sample_app();
    app.world
        .set_manual_int_grid_mapping(2, TerrainKind::Walkable { height: 2, cost: 1 })
        .expect("map value 2");
    app.world
        .set_manual_int_grid_mapping(3, TerrainKind::Walkable { height: 3, cost: 1 })
        .expect("map value 3");
    let (level_pointer, layer_iid, authored) = {
        let surface = app.world.active_surface().expect("surface");
        (
            surface.level_iid.clone(),
            surface.int_grid_layer_iid.clone(),
            [surface.int_grid_csv[0], surface.int_grid_csv[1]],
        )
    };
    for (index, new) in [(0, 2), (1, 3)] {
        app.world
            .apply(DocumentPatch::SetIntGridCell {
                level_pointer: level_pointer.clone(),
                layer_iid: layer_iid.clone(),
                index,
                old: authored[index] as i64,
                new,
            })
            .expect("author distinct walkable value");
    }

    app.workspace.cursor = (0, 0);
    app.toggle_blocked();
    app.workspace.cursor = (1, 0);
    app.toggle_blocked();
    app.workspace.cursor = (0, 0);
    app.toggle_blocked();
    app.workspace.cursor = (1, 0);
    app.toggle_blocked();

    let surface = app.world.active_surface().expect("surface");
    assert_eq!(&surface.int_grid_csv[..2], &[2, 3]);
}

#[test]
fn session_commands_mutate_all_public_setting_families_and_identifier_routes() {
    let mut app = sample_app();
    for command in [
        "set budget 17",
        "set hpa-cluster 4",
        "set flow-limit 9",
        "set mapf-objective makespan",
        "set mapf-horizon 21",
        "set tra-policy waypoint-policy-profile-v1",
        "set agent Runner",
        "set goal Target",
        "set agent-goal-ref TargetRef",
        "set obstacle Wall",
        "set nav-cell MeshCell",
        "set nav-portal MeshPortal",
    ] {
        app.workspace.command_buffer = command.into();
        assert!(!app.execute_command(), "{command}");
    }
    assert_eq!(app.solver.settings.budget_expansions, Some(17));
    assert_eq!(app.solver.settings.hpa_cluster_size, 4);
    assert_eq!(app.solver.settings.flow_max_steps, 9);
    assert_eq!(app.solver.settings.mapf_max_timesteps, 21);
    assert_eq!(
        app.solver.projection_ids.assignment.agent_identifier,
        "Runner"
    );
    assert_eq!(app.solver.projection_ids.nav_portal, "MeshPortal");
}

#[test]
fn normal_mode_navigation_and_mode_switches() {
    let mut app = sample_app();
    assert_eq!(app.workspace.mode, Mode::Normal);
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('l'), KeyModifiers::NONE),
    );
    assert_eq!(app.workspace.cursor.0, 1);
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
    );
    assert_eq!(app.workspace.mode, Mode::Edit);
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert_eq!(app.workspace.mode, Mode::Normal);
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
    );
    assert_eq!(app.workspace.mode, Mode::Picker);
}

#[test]
fn run_mode_playback_controls() {
    let mut app = sample_app();
    app.run_selected_solver();
    assert_eq!(app.workspace.mode, Mode::Run);
    assert!(app.solver.last_report.is_some());
    let final_turn = app.playback.final_turn();
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('$'), KeyModifiers::NONE),
    );
    assert_eq!(app.playback.turn, final_turn);
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('0'), KeyModifiers::NONE),
    );
    assert_eq!(app.playback.turn, 0);
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char(']'), KeyModifiers::NONE),
    );
    assert!(app.playback.speed > 1.0);
}

#[test]
fn reroll_goals_invalidates_results_without_dirtying() {
    let mut app = sample_app();
    app.run_selected_solver();
    assert!(app.solver.last_report.is_some());
    assert!(!app.world.is_dirty());
    let seed = app.world.assignment.seed;
    app.workspace.command_buffer = "reroll-goals".into();
    let quit = app.execute_command();
    assert!(!quit);
    assert_ne!(app.world.assignment.seed, seed);
    assert!(app.solver.last_report.is_none());
    assert!(!app.world.is_dirty());
}

#[test]
fn renders_on_narrow_and_wide_backends() {
    let app = sample_app();
    for (w, h) in [(40u16, 12u16), (120u16, 40u16)] {
        let backend = TestBackend::new(w, h);
        let mut terminal = Terminal::new(backend).expect("terminal");
        terminal.draw(|frame| render(frame, &app)).expect("draw");
    }
}

#[test]
fn unavailable_budget_disclosure_is_visible_in_rendered_result() {
    let mut app = sample_app();
    app.solver.selected = all_descriptors()
        .iter()
        .position(|descriptor| descriptor.id.0 == "grid-flow-field")
        .expect("flow field descriptor");
    app.solver.settings.budget_expansions = Some(4);
    app.run_selected_solver();

    let backend = TestBackend::new(160, 50);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal.draw(|frame| render(frame, &app)).expect("draw");
    let buffer = terminal.backend().buffer();
    let mut rendered = String::new();
    for y in 0..buffer.area().height {
        for x in 0..buffer.area().width {
            if let Some(cell) = buffer.cell((x, y)) {
                rendered.push_str(cell.symbol());
            }
        }
        rendered.push('\n');
    }
    assert!(rendered.contains("budget unavailable"));
    assert!(rendered.contains("unbudgeted run"));
}

#[test]
fn playback_replaces_moving_agents_authored_start_glyph() {
    let mut app = sample_app();
    let (start, agent_iid, grid_size, layer_offset) = {
        let surface = app.world.active_surface().expect("surface");
        let agent = surface.agents(&app.world.assignment.config)[0];
        (
            agent.grid,
            agent.iid.clone(),
            surface.grid_size,
            surface.layer_offset,
        )
    };
    app.run_selected_solver();
    app.playback.turn = app.playback.final_turn();
    let moved = app
        .playback
        .timeline
        .as_ref()
        .and_then(|timeline| timeline.positions_at(app.playback.turn).remove(&agent_iid))
        .and_then(|point| point.as_grid_cell_in_layer(grid_size, layer_offset))
        .is_some_and(|position| position != (start.0 as usize, start.1 as usize));
    assert!(moved, "fixture agent must move for this render contract");

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal.draw(|frame| render(frame, &app)).expect("draw");
    let start_cell = terminal
        .backend()
        .buffer()
        .cell((1 + start.0 as u16, 4 + start.1 as u16))
        .expect("start cell");
    assert_ne!(start_cell.symbol(), "A");
}

#[test]
fn registry_exposed_in_picker() {
    assert_eq!(all_descriptors().len(), 26);
    let mut app = sample_app();
    app.open_picker();
    for _ in 0..3 {
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
        );
    }
    // Fixture is uniform-cost; early registry entries remain runnable.
    assert!(app.selected_solver_disabled_reason().is_none());
}

#[test]
fn cycle_solver_steps_one_entry_without_skipping() {
    // Picker browses the full registry; incompatible entries stay selectable
    // (green/red chrome + status reason) instead of being skipped.
    let mut app = sample_app();
    let n = all_descriptors().len();
    app.open_picker();
    let start = app.solver.selected;
    for step in 1..=n {
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
        );
        assert_eq!(
            app.solver.selected,
            (start + step) % n,
            "cycle must advance by exactly one entry each keypress"
        );
    }
    assert_eq!(app.solver.selected, start);
}

#[test]
fn incompatible_solver_stays_selected_with_status_reason() {
    use ratatui::style::Color;

    let mut app = sample_app();
    // Weighted walkable cells disable unit-cost solvers (same class as corpus
    // weighted maps). Session mapping is enough without a second fixture.
    let walkable_value = {
        let surface = app.world.active_surface().expect("surface");
        *surface
            .int_grid_csv
            .iter()
            .find(|v| matches!(surface.terrain(**v), Some(TerrainKind::Walkable { .. })))
            .expect("walkable IntGrid value on fixture")
    };
    app.world
        .set_manual_int_grid_mapping(walkable_value, TerrainKind::Walkable { height: 0, cost: 3 })
        .expect("weighted mapping");

    let n = all_descriptors().len();
    let bfs_idx = all_descriptors()
        .iter()
        .position(|d| d.id.0 == "grid-bfs")
        .expect("grid-bfs");
    app.solver.selected = bfs_idx;
    let reason = app
        .selected_solver_disabled_reason()
        .expect("unit-cost BFS should disable on weighted cells");
    assert!(
        reason.to_lowercase().contains("cost") || reason.contains("unit"),
        "expected cost-semantics reason, got: {reason}"
    );
    assert!(!app.selected_solver_compatible());

    app.open_picker();
    assert_eq!(app.solver.selected, bfs_idx);
    assert!(
        app.workspace.status.contains("disabled"),
        "status should report why: {}",
        app.workspace.status
    );

    // j/k must not auto-skip away from the incompatible pick.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE),
    );
    assert_eq!(app.solver.selected, (bfs_idx + n - 1) % n);
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
    );
    assert_eq!(app.solver.selected, bfs_idx);

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal.draw(|frame| render(frame, &app)).expect("draw");
    assert!(
        buffer_has_fg(&terminal, app.solver.descriptor().title, Color::Red),
        "incompatible solver name should render red (title was {})",
        app.solver.descriptor().title
    );
}

#[test]
fn compatible_solver_title_renders_green() {
    use ratatui::style::Color;

    let mut app = sample_app();
    let astar_idx = all_descriptors()
        .iter()
        .position(|d| d.id.0 == "grid-astar")
        .expect("grid-astar");
    app.solver.selected = astar_idx;
    assert!(
        app.selected_solver_compatible(),
        "fixture should allow unit-cost grid-astar"
    );

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal.draw(|frame| render(frame, &app)).expect("draw");
    assert!(
        buffer_has_fg(&terminal, app.solver.descriptor().title, Color::Green),
        "compatible solver name should render green (title was {})",
        app.solver.descriptor().title
    );
}

/// True when `needle` appears as consecutive cell symbols with the given fg.
///
/// Matches by cell index (not UTF-8 byte index) so multi-byte glyphs like `·`
/// do not shift the color lookup.
fn buffer_has_fg(
    terminal: &Terminal<TestBackend>,
    needle: &str,
    fg: ratatui::style::Color,
) -> bool {
    let needle_chars: Vec<char> = needle.chars().collect();
    if needle_chars.is_empty() {
        return false;
    }
    let buffer = terminal.backend().buffer();
    let area = buffer.area();
    for y in 0..area.height {
        let width = area.width as usize;
        if width < needle_chars.len() {
            continue;
        }
        for start in 0..=(width - needle_chars.len()) {
            let mut ok = true;
            for (offset, expected) in needle_chars.iter().enumerate() {
                let cell = buffer
                    .cell((start as u16 + offset as u16, y))
                    .expect("cell");
                if cell.symbol() != expected.to_string() || cell.style().fg != Some(fg) {
                    ok = false;
                    break;
                }
            }
            if ok {
                return true;
            }
        }
    }
    false
}

#[test]
fn cursor_selects_specific_agent_then_links_goal_under_cursor() {
    let mut app = sample_app();
    let surface = app.world.active_surface().expect("surface");
    let agent = surface.agents(&app.world.assignment.config)[0];
    let goal = surface.goals(&app.world.assignment.config)[1];
    app.workspace.cursor = agent.grid;
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE),
    );
    assert_eq!(
        app.workspace.selected_entity.as_deref(),
        Some(agent.iid.as_str())
    );
    app.workspace.cursor = goal.grid;
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE),
    );
    assert!(app.world.is_dirty());
    assert!(matches!(
        app.world.assignment.resolved.get(&agent.iid),
        Some(condor_path_lab::ResolvedGoal::Explicit(iid)) if iid == &goal.iid
    ));
}

#[test]
fn edit_mode_moves_selected_entity_and_relative_seeks_are_usable() {
    let mut app = sample_app();
    let surface = app.world.active_surface().expect("surface");
    let agent = surface.agents(&app.world.assignment.config)[0];
    app.workspace.cursor = agent.grid;
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE),
    );
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
    );
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL),
    );
    let moved = app.world.active_surface().expect("surface");
    let moved_agent = moved
        .entities
        .iter()
        .find(|entity| entity.iid == agent.iid)
        .expect("moved agent");
    assert_eq!(moved_agent.grid.0, agent.grid.0 + 1);

    app.run_selected_solver();
    let final_turn = app.playback.final_turn();
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE),
    );
    assert!(app.playback.turn > 0 || final_turn == 0);
}

#[test]
fn external_editor_request_is_deferred_to_terminal_owner() {
    let mut app = sample_app();
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('E'), KeyModifiers::NONE),
    );
    assert!(app.take_external_editor_request());
    assert!(!app.take_external_editor_request());
}

#[test]
fn edit_mode_manual_intgrid_mapping_is_session_only_and_clearable() {
    let mut app = sample_app();
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
    );
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE),
    );
    app.workspace.mapping_edit_buffer = Some("walkable 2 3".into());
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    let surface = app.world.active_surface().expect("surface");
    let value = surface.int_grid_csv[0];
    assert_eq!(
        surface.value_mapping.manual.get(&value),
        Some(&condor_path_lab::document::TerrainKind::Walkable { height: 2, cost: 3 })
    );
    assert!(!app.world.is_dirty());
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('M'), KeyModifiers::NONE),
    );
    assert!(!app.world.manual_int_grid_mapping.contains_key(&value));
}
