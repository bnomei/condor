//! Condor Lab presentation contracts: model sections, summary dump, TUI keys.
//!
//! Read-only productization browser over bench catalogs (solver picks, scorecard,
//! progress, stability, community atlas). Asserts frozen section order and
//! navigation without running benches or writing evidence under `target/condor/`.

use std::process::Command;

use condor_lab::{CondorLabApp, CondorLabModel, handle_tui_key, render_summary, render_tui};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn condor_lab_model_groups_current_catalog_surfaces() {
    let model = CondorLabModel::from_catalogs().expect("lab model should build");
    let sections = model.sections();

    assert_eq!(sections.len(), 7);
    assert_eq!(sections[0].id(), "solver-picks");
    assert_eq!(sections[1].id(), "consumer-surfaces");
    assert_eq!(sections[2].id(), "benchmark-coverage");
    assert_eq!(sections[3].id(), "benchmark-progress");
    assert_eq!(sections[4].id(), "stability");
    assert_eq!(sections[5].id(), "atlas-families");
    assert_eq!(sections[6].id(), "atlas-scenarios");
    assert_eq!(sections[0].rows().len(), 8);
    assert_eq!(sections[1].rows().len(), 30);

    assert!(sections[0].rows().iter().any(|row| {
        row.title() == "exact-navmesh-routing"
            && row
                .metadata()
                .iter()
                .any(|(label, value)| *label == "entrypoint" && value == "Polyanya")
    }));

    assert!(sections[1].rows().iter().any(|row| {
        row.metadata()
            .iter()
            .any(|(label, value)| *label == "doc" && value == "README.md")
    }));

    assert!(sections[2].rows().iter().any(|row| {
        row.metadata()
            .iter()
            .any(|(label, value)| *label == "status" && value == "capture-only")
            && row
                .metadata()
                .iter()
                .any(|(label, _)| *label == "capture_target")
    }));

    assert!(sections[3].rows().iter().any(|row| {
        row.title() == "condor-lab-readiness-browser"
            && row.metadata().iter().any(|(label, value)| {
                *label == "capture_target"
                    && value == "cargo run -p condor-lab --bin condor-lab -- --summary"
            })
    }));

    assert!(sections[5].rows().iter().all(|row| {
        row.metadata()
            .iter()
            .any(|(label, _)| *label == "provenance")
    }));
    assert!(sections[6].rows().iter().all(|row| {
        row.metadata()
            .iter()
            .any(|(label, _)| *label == "provenance")
    }));
}

#[test]
fn lab_model_builds_without_generated_evidence() {
    let model = CondorLabModel::from_catalogs()
        .expect("Lab should use runtime catalogs rather than generated evidence files");

    assert!(!model.is_empty());
}

#[test]
fn condor_lab_app_navigation_is_pure_and_clamped() {
    let model = CondorLabModel::from_catalogs().expect("lab model should build");
    let mut app = CondorLabApp::new(model);

    assert_eq!(app.selected_section_index(), 0);
    assert_eq!(app.selected_row_index(), 0);
    assert_eq!(
        app.selected_section().map(|section| section.id()),
        Some("solver-picks")
    );
    assert!(app.selected_detail().is_some());

    app.move_next_row();
    assert_eq!(app.selected_row_index(), 1);

    app.select_last_row();
    let last_solver_row = app.selected_row_index();
    app.move_next_row();
    assert_eq!(app.selected_row_index(), last_solver_row);

    app.move_next_section();
    assert_eq!(
        app.selected_section().map(|section| section.id()),
        Some("consumer-surfaces")
    );
    assert!(app.selected_row().is_some());

    app.select_first_row();
    app.move_previous_row();
    assert_eq!(app.selected_row_index(), 0);

    app.move_previous_section();
    assert_eq!(
        app.selected_section().map(|section| section.id()),
        Some("solver-picks")
    );
}

#[test]
fn condor_lab_summary_is_deterministic_and_read_only() {
    let model = CondorLabModel::from_catalogs().expect("lab model should build");
    let first = render_summary(&model);
    let second = render_summary(&model);

    assert_eq!(first, second);
    assert!(first.contains("Condor Lab Summary"));
    assert!(first.contains("Solver Picks"));
    assert!(first.contains("Consumer Surfaces"));
    assert!(first.contains("Benchmark Coverage"));
    assert!(first.contains("Benchmark Progress"));
    assert!(first.contains("Stability"));
    assert!(first.contains("Atlas Families"));
    assert!(first.contains("Atlas Scenarios"));
    assert!(first.contains("status: capture-only"));
    assert!(first.contains("status: covered"));
    assert!(first.contains("provenance:"));
    assert!(first.contains("evidence: benchmark-report:"));
    assert!(first.contains("command: cargo run --example"));
}

#[test]
fn condor_lab_details_are_section_specific() {
    let model = CondorLabModel::from_catalogs().expect("lab model should build");

    let detail_for = |section_id: &str| {
        model
            .sections()
            .iter()
            .find(|section| section.id() == section_id)
            .and_then(|section| section.rows().first())
            .expect("section should have at least one row")
            .detail()
            .text()
            .to_owned()
    };

    assert!(detail_for("solver-picks").contains("Solver pick"));
    assert!(detail_for("consumer-surfaces").contains("Consumer surface"));
    assert!(detail_for("benchmark-coverage").contains("Benchmark coverage"));
    assert!(detail_for("benchmark-progress").contains("Benchmark progress"));
    assert!(detail_for("stability").contains("Stability row"));
    assert!(detail_for("atlas-families").contains("Atlas family"));
    assert!(detail_for("atlas-scenarios").contains("Atlas scenario"));
    assert!(detail_for("atlas-scenarios").contains("Provenance:"));
}

#[test]
fn condor_lab_binary_help_and_summary_work() {
    let binary = env!("CARGO_BIN_EXE_condor-lab");

    let help = Command::new(binary)
        .arg("--help")
        .output()
        .expect("condor-lab --help should run");
    assert!(help.status.success());
    let help_stdout = String::from_utf8(help.stdout).expect("help output should be utf8");
    assert!(help_stdout.contains("USAGE:"));
    assert!(help_stdout.contains("--summary"));

    let summary = Command::new(binary)
        .arg("--summary")
        .output()
        .expect("condor-lab --summary should run");
    assert!(summary.status.success());
    let summary_stdout = String::from_utf8(summary.stdout).expect("summary output should be utf8");
    assert!(summary_stdout.contains("Condor Lab Summary"));
    assert!(summary_stdout.contains("Atlas Scenarios"));
}

#[test]
fn condor_lab_tui_renders_80x24_shell() {
    let snapshot = render_lab_to_string(80, 24);

    assert!(snapshot.contains("Sections"));
    assert!(snapshot.contains("Solver Picks"));
    assert!(snapshot.contains("Title"));
    assert!(snapshot.contains("Summary"));
    assert!(snapshot.contains("Details"));
    assert!(snapshot.contains("Read-only"));
    assert!(snapshot.contains("q/Esc quit"));
    assert!(snapshot.contains("j/k rows"));
    assert!(snapshot.contains("h/l sections"));
}

#[test]
fn condor_lab_sidebar_and_table_use_the_shared_selection_background() {
    let model = CondorLabModel::from_catalogs().expect("lab model");
    let app = CondorLabApp::new(model);
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).expect("terminal");
    terminal
        .draw(|frame| render_tui(frame, &app))
        .expect("draw");

    let buffer = terminal.backend().buffer();
    for (x, y) in [(1, 1), (25, 2)] {
        assert_eq!(buffer[(x, y)].symbol(), ">");
        assert_eq!(buffer[(x, y)].bg, condor_tui::PALETTE.selected_bg);
        assert_ne!(buffer[(x, y + 1)].bg, condor_tui::PALETTE.selected_bg);
    }
}

#[test]
fn condor_lab_tui_renders_80x24_benchmark_statuses() {
    let mut app = app_with_section("benchmark-coverage");
    app.move_next_row();
    app.move_next_row();
    app.move_next_row();
    app.move_next_row();
    app.move_next_row();
    let snapshot = render_app_to_string(&app, 80, 24);

    assert!(snapshot.contains("Benchmark Coverage"));
    assert!(snapshot.contains("covered"));
    assert!(snapshot.contains("capture-only"));
    assert!(snapshot.contains("Benchmark coverage"));
}

#[test]
fn condor_lab_tui_renders_120x40_stability_statuses() {
    let snapshot = render_app_to_string(&app_with_section("stability"), 120, 40);

    assert!(snapshot.contains("Stability"));
    assert!(snapshot.contains("stable"));
    assert!(snapshot.contains("watch-only"));
    assert!(snapshot.contains("supporting"));
    assert!(snapshot.contains("Stability row"));
}

#[test]
fn condor_lab_tui_prioritizes_actionable_metadata() {
    let mut app = app_with_section("consumer-surfaces");
    let snapshot = render_app_to_string(&app, 160, 40);

    assert!(snapshot.contains("Consumer Surfaces"));
    assert!(snapshot.contains("command: cargo run"));
    assert!(snapshot.contains("doc:"));

    for _ in 0..4 {
        app.move_next_row();
    }
    let compact = render_app_to_string(&app, 80, 24);
    assert!(compact.contains("interpolated-replanning-capture-catalog-v0"));
    assert!(compact.contains("capture_interpolated_replanning_catalog"));
}

#[test]
fn grid_specialists_show_checkout_commands_and_limits_in_both_views() {
    let mut app = app_with_section("consumer-surfaces");
    let summary = render_summary(app.model());
    app.select_last_row();
    for (name, example, limit) in [
        ("TerrainSkeleton", "terrain_skeleton", "short gate trips"),
        (
            "RouteEdit",
            "route_clearance",
            "ranks, edits and raw bookings",
        ),
        (
            "reroute_after_closure",
            "reroute_after_closure",
            "≤64 couriers",
        ),
        ("shortcut_waypoints", "shortcut_waypoints", "4096 stops"),
        ("DepartureWindows", "departure_windows", "H ≤ 2^20"),
        ("BayDelays", "bay_delays", "256 couriers"),
        ("MapfTargetAssignment", "mapf_target_assignment", "2^24"),
        ("TwoStepDetours", "two_step_detours", "LRUD ranks from 0"),
        ("RouteClasses", "route_classes", "(x,y) ranks from 0"),
        ("AllOptimalPaths", "courier_walks", "Default cap 64"),
        ("FareMenu", "exact_fares", "AboveCap means > cap"),
        ("ShortestPathCount", "count_escapes", "lower bound"),
        ("DoorVisits", "door_visits", "Small caps"),
        ("RepairableAStarField", "repairable_astar_field", "rebuild"),
        ("LoadSplit", "load_split", "collision avoidance"),
        ("CanonicalAStarField", "canonical_astar_field", "Rebuild"),
        ("BackupRoutes", "backup_routes -- ferry", "NodeLimit"),
        ("TurnBudget", "turn_budget", "LabelLimit"),
        ("DoorCuts", "door_cuts", "PairLimit"),
        ("YenKShortest", "patrol_routes", "Shared budget"),
        ("TollWindows", "toll_windows", "replan"),
        ("RoutePins", "route_pins", "conflict"),
        ("EditBand", "route_previews", "u128"),
        ("DoorAtlas", "route_previews", "usize"),
    ] {
        let command =
            format!("cargo run --locked --no-default-features --features grid --example {example}");
        assert!(summary.contains(&command));
        assert!(summary.contains(limit));
        let detail = app.selected_detail().unwrap().text();
        if name == "ShortestPathCount" {
            assert!(detail.contains("corner swaps separately"));
            assert!(detail.contains("u64::MAX"));
        }
        if name == "AllOptimalPaths" {
            assert!(detail.contains("check ShortestPathCount"));
            assert!(detail.contains("dearer walks"));
        }
        if name == "MapfTargetAssignment" {
            assert!(detail.contains("no paths or prices"));
        }
        if name == "BayDelays" {
            assert!(detail.contains("final occupants"));
        }
        for (width, height) in [(80, 24), (160, 40)] {
            let screen = render_app_to_string(&app, width, height);
            assert!(screen.contains(&format!("condor::{name}")));
            assert!(screen.contains("Checkout only"));
            assert!(screen.contains(limit));
            assert!(screen.contains(&format!("--example {example}")));
            if name == "TerrainSkeleton" {
                for text in [
                    "repeated rows or columns",
                    "unlimited A* paths",
                    "fragmented maps",
                    "visit counts or budgets",
                    "grid-terrain-skeleton",
                ] {
                    assert!(screen.contains(text) && summary.contains(text), "{screen}");
                }
            }
            if name == "BackupRoutes" {
                for text in [
                    "Each fare ≤ cap",
                    "Only Ok(None)",
                    "13 + 26 uncapped",
                    "find_capped at 24 per route: 18 + 24 = 42",
                    "just bench-grid-lab specialists -- --test",
                ] {
                    assert!(screen.contains(text) && summary.contains(text), "{screen}");
                }
            }
            if name == "RouteEdit" {
                for text in [
                    "Which tickets must pause",
                    "Only DifferentClass",
                    "DDRR → RRDD",
                    "Both walks are clear",
                    "Pause 10, 20, 30",
                    "just bench-grid-lab specialists -- --test",
                ] {
                    assert!(screen.contains(text) && summary.contains(text), "{screen}");
                }
            }
            if name == "FareMenu" {
                for text in [
                    "Byte/work limit ≠ no route",
                    "Only Exact(0)",
                    "cheapest to +8",
                    "112/212/231→112/212/331",
                    "Fare 8: 1→0",
                    "just bench-grid-lab specialists -- --test",
                ] {
                    assert!(screen.contains(text) && summary.contains(text), "{screen}");
                }
            }
            if name == "reroute_after_closure" {
                for text in [
                    "Which couriers need new orders?",
                    "Refusal ≠ impossible",
                    "One hit forces three changes",
                    "045 211 322 → 015 221 332",
                    "just bench-grid-lab specialists -- --test",
                ] {
                    assert!(screen.contains(text) && summary.contains(text), "{screen}");
                }
            }
            if name == "shortcut_waypoints" {
                for text in [
                    "Which waypoints",
                    "Indeterminate",
                    "[0,3,6] (4.472)",
                    "[0,4,6] (5.162)",
                    "[0,6]",
                    "just bench-grid-lab specialists -- --test",
                ] {
                    assert!(screen.contains(text) && summary.contains(text), "{screen}");
                }
            }
            if name == "DepartureWindows" {
                for text in ["fixed traffic", "1 misses", "Budget is not a miss"] {
                    assert!(screen.contains(text) && summary.contains(text));
                }
            }
            if matches!(name, "RouteClasses" | "TwoStepDetours") {
                assert!(screen.contains("Use Yen"));
            }
            if width == 160 {
                assert!(screen.contains(&command));
                assert!(screen.contains(&format!(">> {name}")));
            }
        }
        app.move_previous_row();
    }
}

#[test]
fn condor_lab_tui_renders_120x40_atlas_provenance() {
    let snapshot = render_app_to_string(&app_with_section("atlas-scenarios"), 120, 40);

    assert!(snapshot.contains("Atlas Scenarios"));
    assert!(snapshot.contains("Metadata"));
    assert!(snapshot.contains("Details"));
    assert!(snapshot.contains("Atlas scenario"));
    assert!(snapshot.contains("Provenance:"));
}

#[test]
fn condor_lab_tui_keyboard_navigation_updates_selected_details() {
    let model = CondorLabModel::from_catalogs().expect("lab model should build");
    let mut app = CondorLabApp::new(model);
    let initial_detail = app
        .selected_detail()
        .expect("initial detail should exist")
        .text()
        .to_owned();

    assert!(!handle_tui_key(&mut app, key(KeyCode::Down)));
    assert_eq!(app.selected_section_index(), 0);
    assert_eq!(app.selected_row_index(), 1);
    assert_ne!(
        app.selected_detail()
            .expect("moved row detail should exist")
            .text(),
        initial_detail
    );

    assert!(!handle_tui_key(&mut app, key(KeyCode::Right)));
    assert_eq!(app.selected_section_index(), 1);
    assert!(app.selected_row().is_some());

    assert!(!handle_tui_key(&mut app, key(KeyCode::Char('k'))));
    assert_eq!(app.selected_row_index(), 0);
    assert!(!handle_tui_key(&mut app, key(KeyCode::Char('h'))));
    assert_eq!(app.selected_section_index(), 0);
    assert!(handle_tui_key(&mut app, key(KeyCode::Esc)));
}

fn render_lab_to_string(width: u16, height: u16) -> String {
    let model = CondorLabModel::from_catalogs().expect("lab model should build");
    let app = CondorLabApp::new(model);
    render_app_to_string(&app, width, height)
}

fn render_app_to_string(app: &CondorLabApp, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("test backend should initialize");

    terminal
        .draw(|frame| render_tui(frame, app))
        .expect("test render should succeed");

    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>()
}

fn app_with_section(section_id: &str) -> CondorLabApp {
    let model = CondorLabModel::from_catalogs().expect("lab model should build");
    let mut app = CondorLabApp::new(model);

    while app.selected_section().map(|section| section.id()) != Some(section_id) {
        let before = app.selected_section_index();
        app.move_next_section();
        assert_ne!(app.selected_section_index(), before, "missing {section_id}");
    }

    app
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
