//! Headless `--run` mode: load LDtk, solve selected levels, emit compact JSON.
//!
//! Diagnostics go to stderr; the profile document is written only to stdout so
//! callers can pipe or redirect cleanly. Selection lives in `select`; the
//! stable profile schema lives in `report`.

mod report;
mod select;

pub use report::{
    PROFILE_SCHEMA, RunDocument, RunSummary, incompatible_level, profile_from_report, skipped_level,
};
pub use select::{
    LevelToken, SelectError, parse_level_selector, resolve_agent_iids, resolve_level_indices,
};

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::document::{AssignmentConfig, WorldSession};
use crate::solver::preview::{Request, run_preview};
use crate::solver::{
    SelectionIntent, SolverSession, all_descriptors, default_case_selection_with_agent,
    descriptor_compatibility_with_case, ensure_legal_case_selection, run_solver_in_session,
};

use report::{LevelProfile, RunDocument as Doc};

/// Parsed headless run request from CLI flags.
#[derive(Debug, Clone)]
pub struct RunArgs {
    /// Path to the LDtk project root (`.ldtk`).
    pub project: PathBuf,
    /// Registry solver id (for example `grid-astar`).
    pub solver: String,
    /// Editor preview instead of a registry solve.
    pub preview: Option<String>,
    /// Raw `--level` values (each may be comma-separated). Empty means all.
    pub levels: Vec<String>,
    /// Raw `--agent` values (each may be comma-separated). Empty means all agents.
    pub agents: Vec<String>,
    /// Entity identifier treated as Agent (default `Agent`).
    pub agent_identifier: String,
    /// Entity identifier treated as Goal (default `Goal`).
    pub goal_identifier: String,
    /// Agent field holding a Goal EntityRef (default `Goal`).
    pub goal_field_identifier: String,
    /// Optional expansion budget forwarded into solver requests.
    pub budget_expansions: Option<usize>,
    /// Optional assignment seed for multi-goal fallback.
    pub seed: Option<u64>,
    /// Exit non-zero when any selected level is not fully solved.
    pub strict: bool,
}

impl Default for RunArgs {
    fn default() -> Self {
        Self {
            project: PathBuf::new(),
            solver: String::new(),
            preview: None,
            levels: Vec::new(),
            agents: Vec::new(),
            agent_identifier: "Agent".into(),
            goal_identifier: "Goal".into(),
            goal_field_identifier: "Goal".into(),
            budget_expansions: None,
            seed: None,
            strict: false,
        }
    }
}

/// Outcome of a headless run suitable for process exit codes.
#[derive(Debug)]
pub struct RunResult {
    pub document: Doc,
    /// True when `--strict` was set and not every selected level fully solved.
    pub strict_failed: bool,
}

/// Execute headless solve and return the profile document (does not print).
pub fn execute_run(args: &RunArgs) -> Result<RunResult, Box<dyn std::error::Error>> {
    let mut world = WorldSession::open(&args.project)?;
    world.assignment.config = AssignmentConfig {
        agent_identifier: args.agent_identifier.clone(),
        goal_identifier: args.goal_identifier.clone(),
        goal_field_identifier: args.goal_field_identifier.clone(),
    };
    if let Some(seed) = args.seed {
        world.assignment.seed = seed;
    }
    world.refresh_assignments()?;

    let mut session = SolverSession {
        selection_intent: SelectionIntent::UserPinned,
        ..Default::default()
    };
    session.settings.budget_expansions = args.budget_expansions;
    let id = if let Some(input) = &args.preview {
        if !args.solver.is_empty() {
            return Err("--preview cannot use --solver".into());
        }
        let request = Request::parse(input)?;
        if args.budget_expansions.is_some() && !matches!(request, Request::Visits(..)) {
            return Err("only the visits preview accepts --budget".into());
        }
        request.id()
    } else {
        if !session.select_by_id(&args.solver) {
            let known: Vec<_> = all_descriptors().iter().map(|d| d.id.0).collect();
            return Err(format!(
                "unknown solver `{}`; known: {}",
                args.solver,
                known.join(", ")
            )
            .into());
        }
        session.descriptor().id
    };

    let level_tokens = if args.levels.is_empty() {
        vec![select::LevelToken::All]
    } else {
        let mut tokens = Vec::new();
        for raw in &args.levels {
            tokens.extend(parse_level_selector(raw)?);
        }
        tokens
    };
    let level_indices = resolve_level_indices(&world.levels, &level_tokens)?;

    let mut levels_out: Vec<LevelProfile> = Vec::new();
    let mut summary = RunSummary::default();

    for index in level_indices {
        world.select_level(index)?;
        let handle = world.active_handle().clone();

        world.assignment.config = AssignmentConfig {
            agent_identifier: args.agent_identifier.clone(),
            goal_identifier: args.goal_identifier.clone(),
            goal_field_identifier: args.goal_field_identifier.clone(),
        };
        world.assignment.participant_filter = None;
        if let Err(err) = world.refresh_assignments() {
            let row = skipped_level(
                &handle.identifier,
                &handle.iid,
                index,
                format!("assignment: {err}"),
            );
            summary.absorb_level(&row);
            levels_out.push(row);
            continue;
        }

        let surface = match world.active_surface() {
            Ok(s) => s,
            Err(err) => {
                let row = skipped_level(
                    &handle.identifier,
                    &handle.iid,
                    index,
                    format!("surface: {err}"),
                );
                summary.absorb_level(&row);
                levels_out.push(row);
                continue;
            }
        };

        let agent_candidates: Vec<String> = surface
            .agents(&world.assignment.config)
            .into_iter()
            .map(|e| e.iid.clone())
            .collect();

        if agent_candidates.is_empty() {
            let row = skipped_level(
                &handle.identifier,
                &handle.iid,
                index,
                "no Agent entities on level",
            );
            summary.absorb_level(&row);
            levels_out.push(row);
            continue;
        }

        match resolve_agent_iids(&agent_candidates, &args.agents) {
            Ok(None) => {
                world.assignment.participant_filter = None;
            }
            Ok(Some(filter)) => {
                world.assignment.participant_filter = Some(filter);
            }
            Err(err) => {
                // Per-level miss (agent only exists on some levels) → skip that level.
                // Ambiguous prefixes are still surfaced as skip reasons so the JSON
                // remains complete for the rest of the selection.
                let row = skipped_level(&handle.identifier, &handle.iid, index, err.to_string());
                summary.absorb_level(&row);
                levels_out.push(row);
                continue;
            }
        }

        session.case_selection =
            default_case_selection_with_agent(&surface, &world.assignment.config.agent_identifier);
        ensure_legal_case_selection(
            &surface,
            &world.assignment.config.agent_identifier,
            &mut session.case_selection,
        );

        let report = if let Some(input) = &args.preview {
            run_preview(&world, &surface, &session, None, input, &mut None)
        } else {
            let desc = session.descriptor();
            descriptor_compatibility_with_case(
                desc,
                &surface,
                &session.projection_ids,
                &session.case_selection,
            )
            .map(|()| {
                run_solver_in_session(
                    &mut session,
                    desc,
                    &surface,
                    &world.assignment,
                    world.surface_key(),
                )
            })
        };
        let row = match report {
            Ok(report) => profile_from_report(&report, &handle.identifier, &handle.iid, index),
            Err(reason) => incompatible_level(&handle.identifier, &handle.iid, index, reason),
        };
        eprintln!(
            "run: level {} ({}) · {} · agents={} · {:.2} ms",
            handle.identifier,
            index,
            row.outcome,
            row.agents.len(),
            row.solve_ms
        );
        summary.absorb_level(&row);
        levels_out.push(row);
    }

    let project_label = display_project(&args.project);
    let document = Doc {
        schema: PROFILE_SCHEMA,
        project: project_label,
        solver: id.0.to_string(),
        levels: levels_out,
        summary: summary.clone(),
    };
    let strict_failed = args.strict && !summary.all_selected_solved();
    Ok(RunResult {
        document,
        strict_failed,
    })
}

/// Write the run document as pretty JSON to `out` (normally stdout).
pub fn write_run_document(doc: &Doc, out: &mut dyn Write) -> io::Result<()> {
    serde_json::to_writer_pretty(&mut *out, doc)?;
    out.write_all(b"\n")?;
    Ok(())
}

/// Run and print to stdout; returns process-oriented success flag for strict mode.
pub fn run_and_print(args: &RunArgs) -> Result<bool, Box<dyn std::error::Error>> {
    let result = execute_run(args)?;
    write_run_document(&result.document, &mut io::stdout().lock())?;
    Ok(!result.strict_failed)
}

fn display_project(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixtures() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
    }

    #[test]
    fn headless_run_fixture_astar() {
        let args = RunArgs {
            project: fixtures().join("world.ldtk"),
            solver: "grid-astar".into(),
            levels: vec!["0".into()],
            ..RunArgs::default()
        };
        let result = execute_run(&args).expect("run");
        assert_eq!(result.document.solver, "grid-astar");
        assert_eq!(result.document.levels.len(), 1);
        assert_eq!(result.document.summary.levels, 1);
        // Fixture should produce some agent outcomes (found or not).
        assert!(
            !result.document.levels[0].agents.is_empty()
                || result.document.levels[0].outcome == "skipped"
                || result.document.levels[0].outcome == "all_failed"
                || result.document.levels[0].outcome == "all_found"
                || result.document.levels[0].outcome == "mixed"
        );
    }
}
