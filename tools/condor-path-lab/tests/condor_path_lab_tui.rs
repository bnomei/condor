//! Path Lab TUI input/render contracts (TestBackend).

use std::path::PathBuf;

use condor_path_lab::{
    App, BrowserNodeId, Mode, Overlay, PathFocus,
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

fn rendered_text(app: &mut App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal.draw(|frame| render(frame, app)).expect("draw");
    let buffer = terminal.backend().buffer();
    let mut rendered = String::new();
    for y in 0..buffer.area().height {
        for x in 0..buffer.area().width {
            rendered.push_str(buffer.cell((x, y)).expect("cell").symbol());
        }
        rendered.push('\n');
    }
    rendered
}

fn type_keys(app: &mut App, input: &str) {
    for c in input.chars() {
        let code = match c {
            '\n' => KeyCode::Enter,
            '\x1b' => KeyCode::Esc,
            c => KeyCode::Char(c),
        };
        assert!(!handle_key(app, KeyEvent::new(code, KeyModifiers::NONE)));
    }
}

#[test]
fn clearance_steps_one_corner_at_a_time_and_forgets_stale_scripts() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/open-64-g0\n\nA/06c5b7cf\n\nPclearance ");
    let help = rendered_text(&mut app, 40, 12);
    assert!(
        help.contains("ID@T:X,Y") && help.contains("Park at Goal"),
        "{help}"
    );
    let solver = app.solver.descriptor().id;
    type_keys(&mut app, "NNEEEEE EENNEEE 30@2:28,33\n ");
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    let view = rendered_text(&mut app, 40, 12);
    assert!(
        view.contains("Old []  New []") && view.contains("Pause [30]"),
        "{view}"
    );
    let points = |app: &App| {
        app.playback.timeline.as_ref().unwrap().agents[0]
            .points
            .clone()
    };
    let original = points(&app);
    for step in 1..=4 {
        let before = points(&app);
        type_keys(&mut app, ">");
        let after = points(&app);
        assert_eq!(before.iter().zip(&after).filter(|(a, b)| a != b).count(), 1);
        assert_eq!(app.playback.turn, 0);
        assert!(rendered_text(&mut app, 40, 12).contains(&format!("Edit {step}/4")));
    }
    type_keys(&mut app, ">");
    assert_eq!(points(&app)[2].as_grid_cell(), Some((29, 34)));
    type_keys(&mut app, "<<<<<");
    assert_eq!(points(&app), original);
    type_keys(
        &mut app,
        "Pclearance NNEEEEE EENNEEE 101@0:27,34N 102@0:27,34E 103@8:32,32 1234567890@2:28,33 2345678901@2:28,33\n",
    );
    for expected in [
        "Old yes  New no",
        "Old no  New yes",
        "Old yes  New yes",
        "Old no  New no",
    ] {
        let page = rendered_text(&mut app, 40, 12);
        assert!(page.contains(expected), "{page}");
        type_keys(&mut app, ".");
    }
    assert!(rendered_text(&mut app, 40, 12).contains("Pause 5/5: 2345678901"));
    assert!(!app.world.is_dirty());
    type_keys(&mut app, "e");
    app.workspace.cursor = (28, 33);
    type_keys(&mut app, "x");
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    type_keys(&mut app, "Pclearance NNEEEEE EENNEEE\n");
    assert!(rendered_text(&mut app, 40, 12).contains("impossible"));
    assert!(app.playback.timeline.is_none());
    type_keys(&mut app, "u");
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Pclearance NNEEEEE EENNEEE\n");
    assert!(rendered_text(&mut app, 100, 30).contains("Pause []"));
    type_keys(&mut app, "Pclear\n");
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    assert_eq!(app.solver.descriptor().id, solver);
}

#[test]
fn shortcut_inspection_is_independent_of_playback_and_rechecks_original_legs() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/any-angle/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/aa-legal-corner-touch\n\nA/77896aa2\n\n");
    let solver = app.solver.descriptor().id;
    type_keys(&mut app, "P");
    let help = rendered_text(&mut app, 40, 12);
    assert!(
        help.contains("shortcut") && help.contains("middle stops") && help.contains("direct leg"),
        "{help}"
    );
    type_keys(&mut app, "shortcut 3,2 3,2\n ");
    app.playback.tick(250.0);
    type_keys(&mut app, ">>");
    let view = rendered_text(&mut app, 40, 12);
    assert!(
        view.contains("(3,2) · skipped") && view.contains("@ #1 (3,2)"),
        "{view}"
    );
    assert!(
        view.contains("Keep [0, 1, 3]") && view.contains("Length 5.841619"),
        "{view}"
    );
    assert!(!app.world.is_dirty());
    let preview = "Pshortcut 3,2 3,2\n";
    type_keys(&mut app, "e");
    app.workspace.cursor = (2, 2);
    type_keys(&mut app, "x");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    type_keys(&mut app, preview);
    assert_eq!(app.playback.final_turn(), 1);
    type_keys(&mut app, "u");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    type_keys(&mut app, preview);
    assert_eq!(app.playback.final_turn(), 2);
    app.workspace.cursor = (3, 3);
    type_keys(&mut app, "x");
    type_keys(&mut app, preview);
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("illegal leg starting at waypoint 2"),
        "{view}"
    );
    assert!(app.playback.timeline.is_none());
    type_keys(&mut app, "u");
    type_keys(&mut app, preview);
    assert!(rendered_text(&mut app, 100, 30).contains("Keep [0, 1, 3]"));
    assert_eq!(app.solver.descriptor().id, solver);
    type_keys(&mut app, "Pshortcut bad\n");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
}

#[test]
fn reroute_browses_named_orders_without_rewinding_or_painting_the_closure() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/mapf/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/starter-vertex-conflict\n\nA/cdfdb5f5\n\n");
    let links = app.world.assignment.resolved.clone();
    let solver = app.solver.descriptor().id;
    type_keys(&mut app, "Preroute ");
    assert!(rendered_text(&mut app, 40, 12).contains("fewest changed orders"));
    type_keys(&mut app, "4 1,1\n ");
    app.playback.tick(250.0);
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("2 hit · 2/2 changed") && view.contains("Issued SS.. →"),
        "{view}"
    );
    assert!(view.lines().nth(5).unwrap().contains('×'), "{view}");
    type_keys(&mut app, " >");
    assert_eq!(app.playback.turn, 1);
    let view = rendered_text(&mut app, 40, 12);
    assert!(
        view.contains("cdfdb5f5") && view.contains("wait →"),
        "{view}"
    );
    let timeline = app.playback.timeline.as_ref().unwrap();
    assert_eq!(timeline.agents.len(), 2);
    for route in &timeline.agents {
        assert_eq!(route.points.len(), 5);
        assert!(
            route
                .points
                .iter()
                .all(|p| p.as_grid_cell() != Some((1, 1)))
        );
    }
    app.focus_timeline();
    type_keys(&mut app, "$h");
    assert_eq!(app.playback.turn, 3);
    type_keys(&mut app, "R/56f722b2\n\n");
    assert!(rendered_text(&mut app, 48, 15).contains("Issued SS.. →"));
    assert_eq!(app.playback.turn, 3);
    type_keys(&mut app, "Preroute 4 0,0\n>");
    let view = rendered_text(&mut app, 100, 30);
    assert!(
        view.contains("0 hit · 0/2 changed") && view.contains("Issued .EE. → .EE."),
        "{view}"
    );
    let waits = &app.playback.timeline.as_ref().unwrap().agents[1].points;
    assert_eq!(waits[0].as_grid_cell(), waits[1].as_grid_cell());
    assert_eq!(waits[3].as_grid_cell(), waits[4].as_grid_cell());
    assert!(!app.world.is_dirty());
    for (input, status) in [
        ("3 1,1", "impossible"),
        ("2 1,1", "starter failed"),
        ("257 1,1", "refused"),
        ("4 1,0", "invalid closure"),
    ] {
        type_keys(&mut app, &format!("Preroute {input}\n"));
        assert!(rendered_text(&mut app, 40, 12).contains(status));
        assert!(app.playback.timeline.is_none());
    }
    // At the horizon limit, refusal still leaves the issued orders available.
    type_keys(&mut app, "Preroute 256 1,1\n");
    let view = rendered_text(&mut app, 40, 12);
    assert!(
        view.contains("refused") && view.contains("Issued SS · wait 254"),
        "{view}"
    );
    assert!(app.playback.timeline.is_none());
    type_keys(&mut app, "Preroute 4 1,1\ne");
    app.workspace.cursor = (1, 1);
    type_keys(&mut app, "x");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    type_keys(&mut app, "Preroute 4 1,1\n");
    assert!(rendered_text(&mut app, 40, 12).contains("invalid closure"));
    type_keys(&mut app, "u");
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Preroute 4 1,1\n");
    assert_eq!(app.playback.final_turn(), 4);
    type_keys(&mut app, "Pclear\n");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    assert_eq!(app.world.assignment.resolved, links);
    assert_eq!(app.solver.descriptor().id, solver);
}

#[test]
fn spawn_browsing_rewinds_fixed_traffic_and_never_draws_an_absent_courier() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/mapf/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/starter-wait-required\n\nA/f62044a8\n\n");
    let links = app.world.assignment.resolved.clone();
    let solver = app.solver.descriptor().id;
    let courier = "f62044a8-b245-4a87-a500-c3b29d18213d";
    let fixed = "5ed5fab0-a49f-4005-a365-c98f80586e0a";
    type_keys(&mut app, "Pdepart 4 0\n ");
    app.playback.tick(250.0);
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("@ wait") && view.contains("spawn 0/4 · arrive 2"),
        "{view}"
    );
    type_keys(&mut app, ">");
    assert_eq!(app.playback.turn, 0);
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("@ absent") && view.contains("1 fixed 5ed5fab0"),
        "{view}"
    );
    assert!(view.lines().nth(5).unwrap().contains("···"), "{view}");
    let shift = app.playback.timeline.as_ref().unwrap();
    assert_eq!(shift.final_turn, 4);
    assert_eq!(shift.position_at(courier, 0), None);
    for (iid, turn, cell) in [
        (courier, 1, (1, 1)),
        (courier, 4, (1, 0)),
        (fixed, 0, (0, 0)),
        (fixed, 4, (2, 0)),
    ] {
        assert_eq!(
            shift.position_at(iid, turn).unwrap().as_grid_cell(),
            Some(cell)
        );
    }
    type_keys(&mut app, " ");
    app.playback.tick(1000.0);
    assert!(rendered_text(&mut app, 100, 30).contains("@ parked"));
    type_keys(&mut app, "<<");
    let view = rendered_text(&mut app, 40, 12);
    assert!(view.contains("spawn 4/4 · miss"), "{view}");
    let shift = app.playback.timeline.as_ref().unwrap();
    assert_eq!(shift.positions_at(4).len(), 1);
    assert_eq!(shift.position_at(courier, 4), None);
    type_keys(&mut app, ">e");
    app.workspace.cursor = (2, 0);
    type_keys(&mut app, "x");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    type_keys(&mut app, "Pdepart 4 0\n");
    assert!(rendered_text(&mut app, 48, 15).contains("starter failed"));
    assert!(app.playback.timeline.is_none());
    type_keys(&mut app, "uPdepart 4 0\n");
    assert!(rendered_text(&mut app, 48, 15).contains("arrive 2"));
    assert_eq!(app.world.assignment.resolved, links);
    assert_eq!(app.solver.descriptor().id, solver);
    type_keys(&mut app, ":set budget 1\nPdepart 4 0\n");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    assert!(app.workspace.status.contains("budget"));
}

#[test]
fn joint_previews_replace_playback_without_replacing_named_orders() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/mapf/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/starter-wait-required\n\n");
    assert!(app.solver.select_by_id("grid-mapf-starter"));
    type_keys(&mut app, "r");
    let named = app.solver.last_report.as_ref().unwrap().mapf_sum_of_costs;
    assert_eq!(named, Some(4));
    let links = app.world.assignment.resolved.clone();
    type_keys(&mut app, "P");
    assert!(rendered_text(&mut app, 48, 15).contains("by Goal iid"));
    type_keys(&mut app, "assign any\n");
    assert!(app.playback.timeline.is_none());
    assert!(rendered_text(&mut app, 48, 15).contains("3 hop bound · no plan"));
    type_keys(&mut app, "Pdelays any 3 1,1\n");
    let view = rendered_text(&mut app, 48, 15);
    assert!(view.contains("B1 Goal ae625e93 (2,0) due 1 +1"), "{view}");
    let plan = app.playback.timeline.as_ref().unwrap();
    assert_eq!(plan.final_turn, 3);
    assert_eq!(plan.agents.len(), 2);
    for (row, start) in plan.agents.iter().zip([(0, 0), (1, 1)]) {
        assert_eq!(row.points.len(), 4);
        assert_eq!(row.points[0].as_grid_cell(), Some(start));
        assert_eq!(row.points[2].as_grid_cell(), row.points[3].as_grid_cell());
    }
    type_keys(&mut app, "< ");
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    assert!(rendered_text(&mut app, 48, 15).contains("B0 Goal 7ffa8d16"));
    type_keys(&mut app, "Pdelays any 3 1,0\n");
    assert!(app.playback.timeline.is_none());
    assert!(rendered_text(&mut app, 48, 15).contains("No rescue"));
    type_keys(&mut app, "Pdelays any 3 1,2\nPdelays any 3 1,x\n");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    type_keys(&mut app, "Pdelays any 3 1,1\ne");
    app.workspace.cursor = (2, 0);
    type_keys(&mut app, "x");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    type_keys(&mut app, "Passign any\n");
    assert!(app.workspace.status.contains("invalid endpoint"));
    type_keys(&mut app, "uPassign any\nr");
    assert_eq!(
        app.solver.last_report.as_ref().unwrap().mapf_sum_of_costs,
        named
    );
    assert_eq!(app.world.assignment.resolved, links);
}

#[test]
fn visit_edits_switch_only_returned_walks_and_leave_the_original_solver_intact() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/tiny-atlas-1\n\n:set budget 7\n");
    let solver = app.solver.descriptor().id;
    type_keys(&mut app, "Pvisits 4 2,0=x 0,1=1;2,0=x 0,1=x;2,0=1 0,1=1\n ");
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    type_keys(&mut app, "Pclear\x1b");
    assert_eq!(app.playback.final_turn(), 6);
    type_keys(&mut app, "<");
    assert!(app.playback.timeline.is_none());
    assert!(rendered_text(&mut app, 48, 15).contains("disconnected"));
    type_keys(&mut app, "<");
    let view = rendered_text(&mut app, 120, 32);
    assert!(
        view.contains("exhausted") && view.contains("#4/8 · V 0,2"),
        "{view}"
    );
    assert!(app.playback.timeline.is_none());
    type_keys(&mut app, "<");
    assert_eq!(app.playback.turn, 0);
    assert_eq!(app.playback.final_turn(), 6);
    type_keys(&mut app, &format!("Pvisits 4 1,0={} 0,1=1\n", usize::MAX));
    assert!(rendered_text(&mut app, 48, 15).contains("A* fallback"));
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points[1].as_grid_cell(),
        Some((0, 1))
    );
    type_keys(&mut app, "Pclear\nr");
    assert_eq!(app.solver.last_report.as_ref().unwrap().solver, solver);
    assert!(!app.world.is_dirty());
}

#[test]
fn proposed_edits_never_reach_saves_or_survive_authored_changes() {
    let selected = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
    let assert_route = |app: &App| {
        let timeline = app.playback.timeline.as_ref().unwrap();
        let route = timeline
            .agents
            .iter()
            .find(|a| a.agent_iid == selected)
            .unwrap();
        assert_eq!(
            route.points,
            [0, 1, 2, 3, 4, 5].map(|turn| condor_path_lab::RoutePoint::grid(turn, turn + 1, 1))
        );
    };
    let files = ["world.ldtk", "levels/level-0.ldtkl"];
    let save = |seed, preview: Option<&str>| {
        let (mut app, dir) = copied_fixture_app();
        app.world.assignment.seed = seed;
        app.world.refresh_assignments().unwrap();
        let read = || files.map(|file| std::fs::read(dir.join(file)).unwrap());
        app.apply_picker_selection(condor_path_lab::PickerKind::Assignment, selected);
        if let Some(input) = preview {
            let before = read();
            app.execute_command_text(input);
            match input {
                ":preview fares 0" => assert!(
                    app.playback.timeline.is_none()
                        && rendered_text(&mut app, 40, 10).contains("routes >0")
                ),
                ":preview count" => assert!(
                    app.playback.timeline.is_none()
                        && app.workspace.status.contains("Cheapest walks")
                ),
                ":preview walks 2"
                | ":preview classes 0"
                | ":preview turns 100"
                | ":preview backups"
                | ":preview clearance SSSEEEEENNN ESSSEEEENNN 8@2:1,3" => {
                    assert_eq!(app.playback.final_turn(), 11)
                }
                ":preview detours 0" => assert_eq!(app.playback.final_turn(), 13),
                _ => assert_route(&app),
            }
            assert!(!app.save() && app.workspace.status.contains("nothing to save"));
            assert_eq!(read(), before);
        }
        app.enter_edit();
        app.workspace.cursor = (3, 4);
        app.toggle_blocked();
        assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
        if let Some(input) = preview {
            app.execute_command_text(input);
            if input == ":preview backups" {
                assert!(
                    app.playback.timeline.is_none()
                        && app.workspace.status.contains("no backup pair")
                );
            } else if input.starts_with(":preview clearance") {
                assert!(
                    app.playback.timeline.is_none() && app.workspace.status.contains("invalid")
                );
            } else if matches!(
                input,
                ":preview classes 0"
                    | ":preview detours 0"
                    | ":preview fares 0"
                    | ":preview count"
                    | ":preview walks 2"
                    | ":preview turns 100"
            ) {
                assert!(app.playback.timeline.is_none() && app.workspace.status.contains("path"));
            } else {
                assert_route(&app);
                type_keys(&mut app, "<");
                assert!(app.playback.timeline.is_none());
                type_keys(&mut app, ">");
            }
        }
        assert!(app.save());
        let saved = read();
        std::fs::remove_dir_all(dir).unwrap();
        saved
    };
    // The unlinked Agent gets a different goal at seed 0 and joins repair at seed 2.
    for seed in [0, 2] {
        let authored_only = save(seed, None);
        for input in [
            ":preview repair 3,1=1",
            ":preview visits 3 3,1=1",
            ":preview classes 0",
            ":preview detours 0",
            ":preview fares 0",
            ":preview count",
            ":preview walks 2",
            ":preview turns 100",
            ":preview backups",
            ":preview clearance SSSEEEEENNN ESSSEEEENNN 8@2:1,3",
        ] {
            assert_eq!(save(seed, Some(input)), authored_only);
        }
    }
}

#[test]
fn shared_previews_follow_the_selected_goal_and_rebuild_after_edits() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/weighted-bands-48\n\nPfield\n");
    assert!(app.workspace.status.contains("different Goal cells"));
    let base = app.world.surface_key();
    let solver = app.solver.descriptor().id;
    type_keys(&mut app, "A/a2f6e758\n\nPfield\n");
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("2/2 routes → 47,0") && view.contains("price 136"),
        "{view}"
    );
    type_keys(&mut app, "Psplit 99,0\x1b");
    assert_eq!(app.playback.timeline.as_ref().unwrap().agents.len(), 2);
    type_keys(&mut app, "Prepair 46,0=x;47,0=x;47,0=1\n");
    assert_eq!(app.playback.timeline.as_ref().unwrap().agents.len(), 2);
    assert!(rendered_text(&mut app, 48, 15).contains("Repair 3/3 · 2/2 routes"));
    type_keys(&mut app, "<");
    assert!(app.playback.timeline.is_none());
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("Agent 99dc8491 · invalid goal 47,0"),
        "{view}"
    );
    type_keys(&mut app, "<");
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[1]
            .points
            .len(),
        50
    );
    type_keys(&mut app, "Prepair 0,47=x\n");
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("Agent 99dc8491 · invalid start 0,47"),
        "{view}"
    );
    type_keys(&mut app, "Psplit 46,0 47,1\n");
    let view = rendered_text(&mut app, 120, 32);
    assert!(
        view.contains("peak 1") && view.contains("46,0 · load 1"),
        "{view}"
    );
    assert!(view.lines().skip(4).take(2).all(|s| s.contains('X')));
    type_keys(&mut app, " >");
    assert!(rendered_text(&mut app, 48, 15).contains("47,1 · load 1"));
    assert_eq!(
        app.playback.clock,
        condor_path_lab::playback::TurnClock::Playing
    );
    type_keys(&mut app, " ");
    assert_eq!(app.world.surface_key(), base);
    assert!(!app.world.is_dirty());
    app.enter_edit();
    app.workspace.cursor = (0, 47);
    app.toggle_blocked();
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    type_keys(&mut app, "Pfield\n");
    assert!(app.workspace.status.contains("1/2 routes"));
    type_keys(&mut app, "Psplit 46,0 47,1\n");
    assert!(app.workspace.status.contains("invalid start: 99dc8491"));
    assert!(app.playback.timeline.is_none());
    assert!(app.world.is_dirty());
    type_keys(&mut app, "uPsplit 46,0 47,1\n");
    assert_eq!(app.playback.timeline.as_ref().unwrap().agents.len(), 2);
    type_keys(&mut app, "Pclear\n");
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    assert_eq!(app.solver.descriptor().id, solver);
}

#[test]
fn pins_preserve_a_non_default_side_but_never_rebind_a_replaced_post() {
    let mut app = sample_app();
    app.execute_command_text(":preview band 3,1=1");
    assert!(app.workspace.status.contains("select one Agent"));
    let agent = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
    app.apply_picker_selection(condor_path_lab::PickerKind::Assignment, agent);
    app.enter_edit();
    // Open both sides of (3,1) in the fixture wall. A* uses the north gap.
    for y in [0, 2] {
        app.workspace.cursor = (3, y);
        app.toggle_blocked();
    }
    let base = app.world.surface_key();
    let through = |app: &App, y| {
        app.playback.timeline.as_ref().unwrap().agents[0]
            .points
            .iter()
            .any(|p| p.as_grid_cell() == Some((3, y)))
    };
    app.run_selected_solver();
    assert!(through(&app, 0));
    app.execute_command_text(":preview pins 3,1=SEEEEEN 3,3=SEEEEEN");
    assert!(through(&app, 2));
    assert_eq!(app.world.surface_key(), base);
    for (width, height) in [(120, 32), (48, 14)] {
        let view = rendered_text(&mut app, width, height);
        assert!(
            view.contains("pins 3,1=SEEEEEN") && view.contains("price 7"),
            "{view}"
        );
    }
    app.execute_command_text(":preview toll 3,0=2");
    assert!(app.workspace.status.contains("replan"));
    assert!(app.playback.timeline.is_none());
    app.execute_command_text(":preview field");
    app.execute_command_text(":preview split 3,1");
    assert!(app.workspace.status.contains("invalid monitor"));
    app.execute_command_text(":preview pins");
    assert!(through(&app, 2));
    app.paint_cycle(false);
    assert!(app.playback.timeline.is_none());
    app.execute_command_text(":preview pins");
    assert!(app.workspace.status.contains("cannot be kept at price 7"));
    assert!(app.playback.timeline.is_none());
    let undo = KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE);
    handle_key(&mut app, undo);
    app.execute_command_text(":preview pins");
    assert!(through(&app, 2));
    app.workspace.cursor = (3, 1);
    app.toggle_blocked();
    handle_key(&mut app, undo);
    app.execute_command_text(":preview pins");
    assert!(app.workspace.status.contains("lost its post"));
    assert!(app.playback.timeline.is_none());
    app.execute_command_text(":preview clear");
    app.execute_command_text(":preview pins");
    assert!(app.workspace.status.contains("no saved pins"));
}

#[test]
fn inspecting_thresholds_keeps_the_walk_but_switching_backups_rewinds() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/weighted-detour-7x3\n\nPturns 36\n ");
    let solver = app.solver.descriptor().id;
    app.playback.tick(500.0);
    assert!(rendered_text(&mut app, 40, 10).contains("Threshold 2/2 · 36 → 0"));
    type_keys(&mut app, "<");
    let view = rendered_text(&mut app, 40, 10);
    assert!(
        view.contains("Wallet 36")
            && view.contains("fare 36 · bends 0")
            && view.contains("Threshold 1/2 · 8 → 2"),
        "{view}"
    );
    assert_eq!((app.playback.turn, app.playback.final_turn()), (2, 6));
    type_keys(&mut app, "Pturns 7\n");
    assert!(app.playback.timeline.is_none());
    assert!(rendered_text(&mut app, 40, 10).contains("below minimum fare"));

    type_keys(&mut app, "L/tiny-atlas-1\n\nPbackups 1,0 0,1\n ");
    let first = app.playback.timeline.as_ref().unwrap().agents[0]
        .points
        .clone();
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    type_keys(&mut app, ">");
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 0);
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("Backup 2/2 · total 12") && view.contains("Fares 1:6  2:6"),
        "{view}"
    );
    assert_ne!(
        app.playback.timeline.as_ref().unwrap().agents[0].points[1],
        first[1]
    );
    type_keys(&mut app, "<");
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points,
        first
    );
    app.enter_edit();
    app.workspace.cursor = (0, 1);
    app.toggle_blocked();
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    type_keys(&mut app, "Pbackups 1,0\n");
    assert!(app.workspace.status.contains("no backup pair"));
    type_keys(&mut app, "u");
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Pbackups 1,0\n");
    assert!(app.playback.timeline.is_some());
    type_keys(&mut app, "Pturns 10 0\n");
    assert!(app.playback.timeline.is_none() && app.workspace.status.contains("label limit"));
    type_keys(&mut app, "Pturns 10\nPbackups bad\n");
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    assert_eq!(app.solver.descriptor().id, solver);
}

#[test]
fn capped_cards_show_limits_and_clear_stale_walks_on_a_narrow_terminal() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/weighted-comb-trap-20x10\n\nPbackups ");
    assert!(rendered_text(&mut app, 40, 12).contains("backups cap"));
    let solver = app.solver.descriptor().id;
    type_keys(&mut app, "cap 76 8 1,8 10,9 19,9\n ");
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    let first = app.playback.final_turn();
    type_keys(&mut app, ">");
    assert_eq!(app.playback.turn, 0);
    assert_ne!(app.playback.final_turn(), first);
    let view = rendered_text(&mut app, 40, 12);
    for label in [
        "Backup 2/2",
        "total 127",
        "node limit 8",
        "Each ≤76",
        ":51",
        ":76",
    ] {
        assert!(view.contains(label), "{view}");
    }
    type_keys(&mut app, "<");
    assert_eq!(app.playback.final_turn(), first);
    assert!(app.workspace.status.contains("Card 1 uses"));
    assert_ne!(app.workspace.status.contains("10,9"), view.contains("10,9"));
    for (args, label) in [
        ("76 1 1,8 10,9 19,9", "Refused"),
        ("76 0 0,0", "Invalid input"),
        ("75 8 1,8 10,9 19,9", "No affordable pair"),
    ] {
        type_keys(&mut app, &format!("Pbackups cap {args}\n"));
        let view = rendered_text(&mut app, 40, 10);
        assert!(view.contains(label) && !view.contains("Fares 1:"), "{view}");
        assert!(app.playback.timeline.is_none());
    }
    type_keys(&mut app, &format!("Pbackups cap {} 256\n", u128::MAX));
    assert!(rendered_text(&mut app, 40, 10).contains(&u128::MAX.to_string()));
    type_keys(&mut app, "Pclear\n");
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    type_keys(&mut app, "Pbackups cap 76 8 1,8 10,9 19,9\ne");
    app.workspace.cursor = (1, 8);
    app.toggle_blocked();
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    type_keys(&mut app, "Pbackups cap 76 8 1,8 10,9 19,9\n");
    assert!(app.workspace.status.contains("blocked door"));
    assert_eq!(app.solver.descriptor().id, solver);
}

#[test]
fn fares_browse_all_nine_prices_without_playback_and_expire_on_edits() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/tiny-atlas-1\n\nPwalks 2\nPfares 8");
    let help = rendered_text(&mut app, 40, 12);
    assert!(
        help.contains("no repeats") && help.contains("fares 0"),
        "{help}"
    );
    type_keys(&mut app, "\n");
    for (i, count) in ["8", "0", ">8", "0", "8", "0", "6", "0", "0"]
        .iter()
        .enumerate()
    {
        let view = rendered_text(&mut app, 40, 10);
        assert!(
            view.starts_with(&format!("Fare {} · routes {count}", 6 + i)),
            "{view}"
        );
        assert!(app.playback.timeline.is_none());
        type_keys(&mut app, ">");
    }
    assert!(rendered_text(&mut app, 40, 10).starts_with("Fare 6 · routes 8"));
    type_keys(&mut app, "<Pfares 0\n");
    assert!(rendered_text(&mut app, 40, 10).starts_with("Fare 6 · routes >0"));
    app.enter_edit();
    app.workspace.cursor = (0, 1);
    app.toggle_blocked();
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Pfares 8\n");
    assert!(rendered_text(&mut app, 40, 10).starts_with("Fare 6 · routes 4"));
    type_keys(&mut app, "u");
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Pfares 8\n<");
    assert!(rendered_text(&mut app, 40, 10).starts_with("Fare 14 · routes 0"));
    type_keys(&mut app, "Pclear\n");
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Pfares 8\nPfares -1\n");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
}

#[test]
fn cheapest_walk_playback_wraps_and_never_survives_a_new_request_or_edit() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/tiny-atlas-1\n\nPwalks 3\n ");
    let solver = app.solver.descriptor().id;
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    let first = app.playback.timeline.as_ref().unwrap().agents[0]
        .points
        .clone();
    type_keys(&mut app, "<");
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("walk 3/3 · possibly more") && view.contains("cost 6 · cap 3 · 15 visits"),
        "{view}"
    );
    assert_eq!(app.playback.turn, 0);
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points[3].as_grid_cell(),
        Some((2, 1))
    );
    type_keys(&mut app, ">");
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points,
        first
    );
    type_keys(&mut app, "Pcount\n>");
    let view = rendered_text(&mut app, 40, 10);
    assert!(
        view.contains("Cheapest walks · 8") && view.contains("cost 6 · 15 visits"),
        "{view}"
    );
    assert!(app.playback.timeline.is_none());
    app.enter_edit();
    app.workspace.cursor = (0, 1);
    app.toggle_blocked();
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Pwalks 10\n");
    assert!(rendered_text(&mut app, 48, 15).contains("walk 1/4 · complete"));
    type_keys(&mut app, "u");
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    type_keys(&mut app, "Pwalks 10\n");
    assert!(rendered_text(&mut app, 48, 15).contains("walk 1/8 · complete"));
    type_keys(&mut app, ":set budget 14\nPwalks 3\n");
    assert!(rendered_text(&mut app, 48, 15).contains("budget exhausted"));
    assert!(app.playback.timeline.is_none());
    type_keys(&mut app, ":set budget off\nPwalks 1\nPwalks 0\n");
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    assert_eq!(app.solver.descriptor().id, solver);
}

#[test]
fn route_menus_cycle_only_the_selected_walk_and_rebuild_on_edit() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/tiny-atlas-1\n\nPclasses 0\n");
    let first = app.playback.timeline.as_ref().unwrap().agents[0]
        .points
        .clone();
    assert_eq!(first[1].as_grid_cell(), Some((0, 1)));
    type_keys(&mut app, " ");
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    type_keys(&mut app, "<");
    assert_eq!(app.playback.turn, 0);
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("Route Classes · 2") && view.contains("rank 1 · price 6"),
        "{view}"
    );
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points[1].as_grid_cell(),
        Some((1, 0))
    );
    type_keys(&mut app, ">");
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points,
        first
    );
    type_keys(&mut app, "Pdetours SSEENESS 6\n");
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("Two-Step Detours · >6") && view.contains("rank 5 · 6 + 2 steps"),
        "{view}"
    );
    type_keys(&mut app, "> ");
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    assert_eq!(app.playback.final_turn(), 8);
    assert!(rendered_text(&mut app, 48, 15).contains("rank 0"));
    type_keys(&mut app, "Pclear\x1b<");
    assert!(rendered_text(&mut app, 48, 15).contains("rank 5"));
    app.enter_edit();
    app.workspace.cursor = (0, 1);
    app.toggle_blocked();
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
    type_keys(&mut app, "Pdetours SSEENESS\n");
    assert!(app.playback.timeline.is_none());
    assert!(rendered_text(&mut app, 48, 15).contains("invalid detour walk"));
    type_keys(&mut app, "Pclasses 0\n");
    assert!(rendered_text(&mut app, 48, 15).contains("Route Classes · 1"));
    type_keys(&mut app, "u");
    assert!(app.solver.last_report.is_none());
    type_keys(&mut app, "Pclasses 0\n");
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points,
        first
    );
    type_keys(&mut app, "Pclear\n");
    assert!(app.playback.timeline.is_none() && app.solver.last_report.is_none());
}

#[test]
fn menu_picker_uses_the_agents_case_and_wraps_large_ranks() {
    let mut app =
        App::open(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk"))
            .unwrap();
    type_keys(&mut app, "L/warehouse-96x64-g0\n\nA/c6bbdffa\n\n");
    let case = app.solver.case_selection.clone();
    type_keys(&mut app, "Pcount\n");
    assert!(rendered_text(&mut app, 48, 15).contains("Cheapest walks · 373104284207716500"));
    type_keys(&mut app, "Pwalks 2\n");
    assert_eq!(app.playback.final_turn(), 103);
    assert_eq!(app.solver.case_selection, case);
    type_keys(&mut app, "Pclasses 0\n<");
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("Route Classes · 495") && view.contains("rank 494 · price 103"),
        "{view}"
    );
    type_keys(&mut app, "Pdetours 0\n<");
    assert!(rendered_text(&mut app, 48, 15).contains("rank 18446744073709551615"));
    type_keys(&mut app, ">");
    assert!(rendered_text(&mut app, 48, 15).contains("rank 0 · 103 + 2 steps"));
    type_keys(&mut app, "Pdetours 0 18446744073709551615\n<");
    assert!(rendered_text(&mut app, 48, 15).contains("rank 18446744073709551614"));
    assert_eq!(app.solver.case_selection, case);
}

#[test]
fn yen_cycles_real_walks_and_rewinds_playback() {
    let mut app = sample_app();
    let solver = app.solver.descriptor().id;
    let base = app.world.surface_key();
    let press =
        |app: &mut App, c| handle_key(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    app.execute_command_text(":preview yen 3");
    assert!(app.workspace.status.contains("select one Agent"));
    app.apply_picker_selection(
        condor_path_lab::PickerKind::Assignment,
        "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
    );
    app.execute_command_text(":preview yen 3");
    let first = app.playback.timeline.as_ref().unwrap().agents[0]
        .points
        .clone();
    press(&mut app, ' ');
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 2);
    press(&mut app, '>');
    app.playback.tick(500.0);
    assert_eq!(app.playback.turn, 0);
    assert_ne!(
        app.playback.timeline.as_ref().unwrap().agents[0].points,
        first
    );
    for (w, h) in [(48, 15), (120, 32)] {
        let view = rendered_text(&mut app, w, h);
        assert!(
            view.contains("rank 2/3") && view.contains("cost 11"),
            "{view}"
        );
    }
    press(&mut app, '<');
    assert_eq!(
        app.playback.timeline.as_ref().unwrap().agents[0].points,
        first
    );
    assert_eq!(app.world.surface_key(), base);
    assert!(!app.world.is_dirty());
    press(&mut app, 'r');
    let report = app.solver.last_report.as_ref().unwrap();
    assert_eq!((report.solver, report.agents.len()), (solver, 2));
    app.execute_command_text(":preview yen 2");
    app.enter_edit();
    app.workspace.cursor = (3, 4);
    app.toggle_blocked();
    press(&mut app, '>');
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    app.execute_command_text(":preview yen 2");
    assert!(app.workspace.status.contains("no representable path"));
    assert!(app.playback.timeline.is_none());
}

#[test]
fn cuts_replace_playback_until_the_next_edit() {
    let mut app = sample_app();
    let solver = app.solver.descriptor().id;
    let base = app.world.surface_key();
    let press =
        |app: &mut App, c| handle_key(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    app.execute_command_text(":preview cuts 1 3,4 1,2 2,1");
    assert!(app.workspace.status.contains("select one Agent"));
    app.apply_picker_selection(
        condor_path_lab::PickerKind::Assignment,
        "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
    );
    app.execute_command_text(":preview band 1,2=1");
    assert!(app.playback.timeline.is_some());
    app.execute_command_text(":preview cuts 1 3,4 1,2 2,1");
    for (w, h) in [(48, 15), (120, 32)] {
        let single = rendered_text(&mut app, w, h);
        assert!(
            single.contains("base 11")
                && single.contains("Single 1/1 · 3,4")
                && single.contains("Disconnected"),
            "{single}"
        );
        press(&mut app, '>');
        let pair = rendered_text(&mut app, w, h);
        assert!(
            pair.contains("1,2 + 2,1") && pair.contains("Cost increases to 13"),
            "{pair}"
        );
        press(&mut app, ' ');
        assert!(app.playback.timeline.is_none());
        press(&mut app, '<');
    }
    assert_eq!(app.world.surface_key(), base);
    assert!(!app.world.is_dirty());
    press(&mut app, 'r');
    let report = app.solver.last_report.as_ref().unwrap();
    assert_eq!((report.solver, report.agents.len()), (solver, 2));
    app.execute_command_text(":preview cuts 1 3,4 1,2 2,1");
    app.enter_edit();
    app.workspace.cursor = (3, 4);
    app.toggle_blocked();
    press(&mut app, '>');
    assert!(app.solver.last_report.is_none() && app.playback.timeline.is_none());
    app.execute_command_text(":preview cuts 1 1,2");
    assert!(app.workspace.status.contains("original trip disconnected"));
    assert!(app.playback.timeline.is_none());
    press(&mut app, 'u');
    assert!(app.solver.last_report.is_none());
}

#[test]
fn cut_prices_survive_a_trip_wider_than_u32() {
    let mut app = sample_app();
    app.apply_picker_selection(
        condor_path_lab::PickerKind::Assignment,
        "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
    );
    app.world
        .set_manual_int_grid_mapping(
            0,
            TerrainKind::Walkable {
                height: 0,
                cost: u32::MAX,
            },
        )
        .unwrap();
    app.execute_command_text(":preview cuts 1 3,4 1,2 2,1");
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('>'), KeyModifiers::NONE),
    );
    let view = rendered_text(&mut app, 48, 15);
    assert!(
        view.contains("base 47244640245") && view.contains("Cost increases to 55834574835"),
        "{view}"
    );
}

#[test]
fn preview_command_is_discoverable_and_does_not_change_the_next_solve() {
    let mut app = sample_app();
    let base = app.world.surface_key();
    let solver = app.solver.descriptor().id;
    app.apply_picker_selection(
        condor_path_lab::PickerKind::Assignment,
        "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
    );
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('P'), KeyModifiers::NONE),
    );
    let hints = rendered_text(&mut app, 48, 15);
    for label in [
        "fares 0",
        "count / walks 8",
        "Turn Budget",
        "Backup Routes",
        "Route Classes",
        "Two-Step Detours",
        "Yen",
        "Door Pairs",
        "Door Atlas",
        "Door Visits",
        "Repair A* Field",
        "Edit Band",
        "Route Pins",
        "Toll Windows",
        "A* Field",
        "Load Split",
        ":preview clear",
    ] {
        assert!(hints.contains(label), "{hints}");
    }
    let help = rendered_text(&mut app, 80, 24);
    for hint in ["8,388,608", "0–32 pairs", "Safe tolls can break pins"] {
        assert!(help.contains(hint), "{help}");
    }
    for key in "band 3,1=1"
        .chars()
        .map(KeyCode::Char)
        .chain([KeyCode::Enter])
    {
        handle_key(&mut app, KeyEvent::new(key, KeyModifiers::NONE));
    }
    assert_eq!(app.playback.final_turn(), 5);
    app.execute_command_text(":preview band 3,4=x");
    assert!(app.workspace.status.contains("no path"));
    assert!(app.playback.timeline.is_none());
    app.execute_command_text(":preview doors 3,1=1 3,4=x");
    assert_eq!(app.playback.final_turn(), 5);
    app.execute_command_text(":preview toll 3,1=2");
    assert!(app.workspace.status.contains("open cell"));
    assert!(app.playback.timeline.is_none());
    assert!(!app.world.is_dirty());
    assert_eq!(app.world.surface_key(), base);
    app.run_selected_solver();
    let report = app.solver.last_report.unwrap();
    assert_eq!(report.solver, solver);
    assert_eq!(report.agents.len(), 2);
    assert_eq!(
        report.agents["aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"]
            .route()
            .unwrap()
            .len(),
        12
    );
}

#[test]
fn command_parser_covers_handoff_verbs() {
    assert_eq!(parse_command(":reroll-goals"), Command::RerollGoals);
    assert_eq!(parse_command(":w"), Command::Write);
    assert_eq!(parse_command("q"), Command::Quit);
}

#[test]
fn dirty_quit_is_refused_in_normal_timeline_and_command_contexts() {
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
    app.focus_timeline();
    assert!(!handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)
    ));
    app.open_command();
    assert!(!app.execute_command_text("q"));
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
    // Trailing whitespace changes the on-disk revision without invalidating the JSON.
    let source = dir.join("levels/level-0.ldtkl");
    let mut bytes = std::fs::read(&source).expect("read external level");
    bytes.push(b' ');
    std::fs::write(&source, bytes).expect("external edit");
    assert!(!app.execute_command_text("wq"));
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
        assert!(!app.execute_command_text(command), "{command}");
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
        KeyEvent::new(KeyCode::Char('S'), KeyModifiers::SHIFT),
    );
    assert!(matches!(app.workspace.overlay, Some(Overlay::Picker(_))));
}

#[test]
fn timeline_focus_playback_controls() {
    let mut app = sample_app();
    app.run_selected_solver();
    assert_eq!(app.workspace.mode, Mode::Normal);
    assert_eq!(app.workspace.focus.current(), Some(&PathFocus::Timeline));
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
    let quit = app.execute_command_text("reroll-goals");
    assert!(!quit);
    assert_ne!(app.world.assignment.seed, seed);
    assert!(app.solver.last_report.is_none());
    assert!(!app.world.is_dirty());
}

#[test]
fn renders_on_narrow_and_wide_backends() {
    let mut app = sample_app();
    for (w, h) in [(40u16, 12u16), (120u16, 40u16)] {
        let backend = TestBackend::new(w, h);
        let mut terminal = Terminal::new(backend).expect("terminal");
        terminal
            .draw(|frame| render(frame, &mut app))
            .expect("draw");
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
    terminal
        .draw(|frame| render(frame, &mut app))
        .expect("draw");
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
    terminal
        .draw(|frame| render(frame, &mut app))
        .expect("draw");
    let start_cell = terminal
        .backend()
        .buffer()
        .cell((1 + start.0 as u16, 4 + start.1 as u16))
        .expect("start cell");
    assert_ne!(start_cell.symbol(), "A");
}

#[test]
fn picker_runs_terrain_skeleton_with_the_same_weighted_routes_as_default_astar() {
    assert_eq!(all_descriptors().len(), 27);
    let mut app = sample_app();
    assert_eq!(app.solver.descriptor().id.0, "grid-astar");
    // Replace the wall with a toll: crossing it and walking around it tie for the first Agent.
    app.world
        .set_manual_int_grid_mapping(1, TerrainKind::Walkable { height: 0, cost: 7 })
        .expect("weighted mapping");
    app.run_selected_solver();
    let astar = app.solver.last_report.take().expect("A* report");

    app.open_picker();
    type_keys(&mut app, "/skeleton\n\n");
    assert_eq!(app.solver.descriptor().title, "Terrain Skeleton");
    assert!(app.selected_solver_disabled_reason().is_none());
    app.run_selected_solver();
    let report = app.solver.last_report.as_ref().expect("skeleton report");
    assert_eq!(report.solver.0, "grid-terrain-skeleton");
    assert_eq!(report.agents.len(), 2);
    for (iid, result) in &report.agents {
        assert!(result.route().is_some());
        assert_eq!(result.route(), astar.agents[iid].route());
    }
    assert!(app.playback.final_turn() > 0);
}

#[test]
fn solver_picker_keeps_draft_separate_until_apply() {
    let mut app = sample_app();
    app.open_picker();
    let start = app.solver.selected;
    for _ in 0..3 {
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
        );
    }
    assert_eq!(app.solver.selected, start);
    let Some(Overlay::Picker(picker)) = &app.workspace.overlay else {
        panic!("solver picker");
    };
    assert_eq!(
        picker.selected_id.as_deref(),
        Some(all_descriptors()[start + 3].id.0)
    );
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(app.solver.selected, start + 3);
}

#[test]
fn incompatible_solver_stays_selected_with_status_reason() {
    use ratatui::style::Color;

    let mut app = sample_app();
    // Remap a value present on the level so the unit-cost check rejects BFS.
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

    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE),
    );
    assert_eq!(app.solver.selected, bfs_idx);
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
    );
    assert_eq!(app.solver.selected, bfs_idx);

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal
        .draw(|frame| render(frame, &mut app))
        .expect("draw");
    assert!(
        buffer_has_fg(&terminal, app.solver.descriptor().title, Color::LightRed),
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
    terminal
        .draw(|frame| render(frame, &mut app))
        .expect("draw");
    assert!(
        buffer_has_fg(&terminal, app.solver.descriptor().title, Color::LightGreen),
        "compatible solver name should render green (title was {})",
        app.solver.descriptor().title
    );
}

// Match by terminal cell, not byte offset: a preceding `·` occupies one cell.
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
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(
        app.workspace.selected_entity.as_deref(),
        Some(agent.iid.as_str())
    );
    app.workspace.cursor = goal.grid;
    app.apply_picker_selection(condor_path_lab::PickerKind::Goal, &goal.iid);
    assert!(app.world.is_dirty());
    let linked = condor_path_lab::ResolvedGoal::Explicit(goal.iid.clone());
    assert_eq!(app.world.assignment.resolved[&agent.iid], linked);

    let tiles = |app: &App| app.world.active_surface().unwrap().int_grid_csv;
    type_keys(&mut app, "elx");
    let edited = tiles(&app);
    assert_ne!(edited, surface.int_grid_csv);
    type_keys(&mut app, "u\x1be");
    assert_eq!(tiles(&app), surface.int_grid_csv);
    assert!(rendered_text(&mut app, 100, 30).contains("u/Ctrl-r undo/redo"));
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL),
    );
    assert_eq!(tiles(&app), edited);
    assert_eq!(app.world.assignment.resolved[&agent.iid], linked);
}

#[test]
fn goal_picker_stays_open_when_no_agent_is_selected() {
    let mut app = sample_app();
    let goal_iid = app
        .world
        .active_surface()
        .expect("surface")
        .goals(&app.world.assignment.config)[0]
        .iid
        .clone();
    app.open_picker_kind(condor_path_lab::PickerKind::Goal);
    app.apply_picker_selection(condor_path_lab::PickerKind::Goal, &goal_iid);
    assert!(matches!(app.workspace.overlay, Some(Overlay::Picker(_))));
    assert!(app.workspace.status.contains("select an Agent"));
}

#[test]
fn edit_mode_moves_selected_entity_and_relative_seeks_are_usable() {
    let mut app = sample_app();
    let surface = app.world.active_surface().expect("surface");
    let agent = surface.agents(&app.world.assignment.config)[0];
    app.workspace.cursor = agent.grid;
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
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
    app.execute_command_text("external-edit");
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
    let Some(Overlay::MappingEdit(edit)) = &mut app.workspace.overlay else {
        panic!("mapping editor");
    };
    edit.edit.clear();
    for character in "walkable 2 3".chars() {
        edit.edit.insert(character);
    }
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

#[test]
fn escape_pops_exactly_one_interaction_layer() {
    let mut app = sample_app();
    app.enter_edit();
    app.open_picker();
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.workspace.overlay.is_none());
    assert_eq!(app.workspace.mode, Mode::Edit);

    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert_eq!(app.workspace.mode, Mode::Normal);
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert_eq!(app.workspace.mode, Mode::Normal);
}

#[test]
fn picker_filter_escape_returns_to_picker_before_closing_it() {
    let mut app = sample_app();
    app.open_picker();
    for _ in 0..3 {
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
        );
    }
    let Some(Overlay::Picker(picker)) = &app.workspace.overlay else {
        panic!("picker open");
    };
    let original_selection = picker.selected_id.clone();
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
    );
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::NONE),
    );
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    let Some(Overlay::Picker(picker)) = &app.workspace.overlay else {
        panic!("picker remains open");
    };
    assert!(picker.filter_edit.is_none());
    assert!(picker.query.is_empty());
    assert_eq!(picker.selected_id, original_selection);
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.workspace.overlay.is_none());
}

#[test]
fn command_overlay_returns_to_the_invoking_edit_mode() {
    let mut app = sample_app();
    app.enter_edit();
    app.open_command();
    for character in "set budget 23".chars() {
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        );
    }
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(app.workspace.overlay.is_none());
    assert_eq!(app.workspace.mode, Mode::Edit);
    assert_eq!(app.solver.settings.budget_expansions, Some(23));
}

#[test]
fn invalid_mapping_keeps_the_editor_and_draft_visible() {
    let mut app = sample_app();
    app.enter_edit();
    app.begin_mapping_edit();
    let Some(Overlay::MappingEdit(edit)) = &mut app.workspace.overlay else {
        panic!("mapping editor");
    };
    edit.edit.clear();
    for character in "bogus".chars() {
        edit.edit.insert(character);
    }
    app.apply_mapping_edit();
    let Some(Overlay::MappingEdit(edit)) = &app.workspace.overlay else {
        panic!("invalid editor retained");
    };
    assert_eq!(edit.edit.text(), "bogus");
    assert!(app.workspace.status.contains("blocked") || app.workspace.status.contains("walkable"));
    let rendered = rendered_text(&mut app, 40, 10);
    assert!(rendered.contains("bogus"));
    assert!(rendered.contains("blocked") || rendered.contains("walkable"));
}

#[test]
fn responsive_size_matrix_and_compact_focus_are_reachable() {
    let mut app = sample_app();
    for (width, height) in [(20, 6), (40, 10), (80, 24), (120, 40)] {
        let rendered = rendered_text(&mut app, width, height);
        assert!(!rendered.is_empty());
    }
    handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    assert_eq!(app.workspace.focus.current(), Some(&PathFocus::Browser));
    let rendered = rendered_text(&mut app, 40, 10);
    assert!(rendered.contains("Browser"));
}

#[test]
fn browser_filter_preserves_an_excluded_stable_selection_until_navigation() {
    let mut app = sample_app();
    let selected = BrowserNodeId::Solver("grid-astar".into());
    app.workspace.browser.selected = Some(selected.clone());
    app.workspace.focus.next_focus();

    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
    );
    for character in "latest result".chars() {
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        );
    }
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(app.workspace.browser.selected, Some(selected.clone()));

    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE),
    );
    assert_eq!(app.workspace.browser.selected, Some(selected));
}

#[test]
fn complete_help_and_all_solver_picker_entries_are_keyboard_reachable() {
    let mut app = sample_app();
    app.open_help();
    let help = rendered_text(&mut app, 120, 100);
    for label in [
        "Global",
        "Pickers",
        "Canvas",
        "Browser",
        "Timeline",
        ":external-edit",
    ] {
        assert!(help.contains(label), "missing help label {label}");
    }
    app.workspace.overlay = None;
    app.open_picker();
    let picker = rendered_text(&mut app, 80, 24);
    assert!(picker.contains("/ filter"));
    handle_key(&mut app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
    let Some(Overlay::Picker(picker)) = &app.workspace.overlay else {
        panic!("solver picker");
    };
    assert_eq!(
        picker.selected_id.as_deref(),
        all_descriptors().last().map(|descriptor| descriptor.id.0)
    );
}

#[test]
fn cursor_auto_scrolls_inside_the_rendered_canvas_viewport() {
    let mut app = sample_app();
    rendered_text(&mut app, 20, 6);
    for _ in 0..100 {
        app.move_cursor(1, 1);
    }
    let (camera_x, camera_y) = app.workspace.camera;
    let (width, height) = app.workspace.canvas_viewport;
    assert!(app.workspace.cursor.0 >= camera_x);
    assert!(app.workspace.cursor.0 < camera_x + width as i64);
    assert!(app.workspace.cursor.1 >= camera_y);
    assert!(app.workspace.cursor.1 < camera_y + height as i64);
}

#[test]
fn selecting_a_path_step_seeks_playback_and_centers_the_cursor() {
    let mut app = sample_app();
    app.run_selected_solver();
    let (agent, expected_turn) = app
        .solver
        .last_report
        .as_ref()
        .and_then(|report| {
            report.agents.iter().find_map(|(agent, outcome)| {
                outcome
                    .route()
                    .and_then(|route| route.get(1))
                    .map(|point| (agent.clone(), point.turn()))
            })
        })
        .expect("fixture route with a second step");
    app.workspace.browser.selected_path_agent = Some(agent.clone());
    app.workspace.browser.selected = Some(BrowserNodeId::ResultPath(agent));
    app.workspace.browser.path_step_nav.set_page_len(4);
    app.move_path_step(1);
    assert_eq!(app.workspace.browser.path_step_nav.selected(), 1);
    assert_eq!(app.playback.turn, expected_turn);
}
