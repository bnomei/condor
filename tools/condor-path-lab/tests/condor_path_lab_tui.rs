//! Path Lab TUI input/render contracts (TestBackend).

use std::path::PathBuf;

use condor_path_lab::{
    App, Mode,
    command::{Command, parse_command},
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

#[test]
fn command_parser_covers_handoff_verbs() {
    assert_eq!(parse_command(":reroll-goals"), Command::RerollGoals);
    assert_eq!(parse_command(":w"), Command::Write);
    assert_eq!(parse_command("q"), Command::Quit);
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
    assert!(app.selected_solver_disabled_reason().is_none());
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
        KeyEvent::new(KeyCode::Char('L'), KeyModifiers::NONE),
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
        KeyEvent::new(KeyCode::Char('L'), KeyModifiers::NONE),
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
