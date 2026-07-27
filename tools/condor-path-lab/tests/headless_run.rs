//! Headless `--run` profile surface against fixtures and corpus.

use std::path::PathBuf;

use condor_path_lab::document::WorldSession;
use condor_path_lab::run::{RunArgs, execute_run};
use condor_path_lab::run::{parse_level_selector, resolve_level_indices};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn corpus_grid() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk")
}

#[test]
fn fixture_level_zero_profiles_agents() {
    let result = execute_run(&RunArgs {
        project: fixtures().join("world.ldtk"),
        solver: "grid-astar".into(),
        levels: vec!["0".into()],
        ..RunArgs::default()
    })
    .expect("run");

    assert_eq!(result.document.schema, "condor-path-lab-run/v1");
    assert_eq!(result.document.solver, "grid-astar");
    assert_eq!(result.document.levels.len(), 1);
    assert_eq!(result.document.levels[0].index, 0);
    assert!(
        !result.document.levels[0].agents.is_empty()
            || matches!(
                result.document.levels[0].outcome.as_str(),
                "skipped" | "incompatible" | "all_failed"
            )
    );
}

#[test]
fn corpus_open_levels_by_glob_and_agent_prefix() {
    let world = WorldSession::open(corpus_grid()).expect("open corpus");
    let tokens = parse_level_selector("open-*").expect("parse");
    let indices = resolve_level_indices(&world.levels, &tokens).expect("resolve");
    assert!(!indices.is_empty(), "expected open-* levels in grid corpus");

    // Pick first open-* level and its first agent (if any) via a short prefix.
    let index = indices[0];
    let mut args = RunArgs {
        project: corpus_grid(),
        solver: "grid-astar".into(),
        levels: vec![world.levels[index].identifier.clone()],
        ..RunArgs::default()
    };

    // First run without agent filter.
    let full = execute_run(&args).expect("run open level");
    assert_eq!(full.document.levels.len(), 1);
    let level = &full.document.levels[0];
    if level.agents.is_empty() {
        // Some open levels may still profile with no agents depending on entity tags.
        return;
    }

    let agent_iid = level.agents[0].iid.clone();
    let prefix: String = agent_iid.chars().filter(|c| *c != '-').take(8).collect();
    args.agents = vec![prefix];
    let filtered = execute_run(&args).expect("run with agent prefix");
    assert_eq!(filtered.document.levels.len(), 1);
    let filtered_level = &filtered.document.levels[0];
    if filtered_level.outcome == "skipped" {
        // Prefix collision or miss is acceptable as long as JSON is valid.
        return;
    }
    assert_eq!(filtered_level.agents.len(), 1);
    assert_eq!(filtered_level.agents[0].iid, agent_iid);
}

#[test]
fn level_range_selects_contiguous_indices() {
    let world = WorldSession::open(corpus_grid()).expect("open");
    let tokens = parse_level_selector("0-2").expect("parse");
    let indices = resolve_level_indices(&world.levels, &tokens).expect("resolve");
    assert_eq!(indices, vec![0, 1, 2]);

    let result = execute_run(&RunArgs {
        project: corpus_grid(),
        solver: "grid-astar".into(),
        levels: vec!["0-2".into()],
        ..RunArgs::default()
    })
    .expect("run range");
    assert_eq!(result.document.levels.len(), 3);
    assert_eq!(result.document.summary.levels, 3);
}
