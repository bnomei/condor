//! Condor Path Lab binary: mutable LDtk workbench and headless `--run` profiles.
//!
//! Resolves the project path (CLI arg, `CONDOR_PATH_LAB_WORLD`, or `./world.ldtk`),
//! then either enters the interactive TUI or runs a non-interactive solver profile
//! to stdout. Library logic lives in [`condor_path_lab`]; this file only owns CLI
//! dispatch and process exit codes.

use std::{env, error::Error, process::ExitCode};

use condor_path_lab::{
    App,
    document::resolve_project_path,
    run::{RunArgs, run_and_print},
    run_tui,
    solver::all_descriptors,
};

const HELP: &str = "\
condor-path-lab

USAGE:
    condor-path-lab [WORLD.LDTK]                 interactive TUI
    condor-path-lab [WORLD.LDTK] --run --solver <id> [options]
    condor-path-lab [WORLD.LDTK] --run --preview 'doors 1,1=2 1,0=x' [options]
    condor-path-lab --list-solvers
    condor-path-lab --help

Resolves the project path from, in order:
  1. positional WORLD.LDTK
  2. CONDOR_PATH_LAB_WORLD
  3. ./world.ldtk

HEADLESS RUN:
    --run                    solve without TUI; write compact JSON profile to stdout
    --solver <id>            registry solver id
    --preview 'KIND ARGS'    instead of --solver; one preview per level
                             levels[].preview uses exact decimal prices
                             clearance: original, replacement and required ticket IDs; edits = minimum
                             script: zero-based middle indexes to flip on the evolving walk
                             invalid, impossible and refused have no script or ticket lists
                             shortcut [x,y ...]: original includes both planar endpoints
                             kept_indices index original from zero; length in grid units, or reason
                             assign any / delays any H D0,D1: all Goals interchangeable
                             bays[] by ascending Goal iid; delayed = zero-based bay indices
                             assigned = hop bound only; scheduled walks use NESW and . for wait
                             depart H T: --agent selects the courier; fixed[] starts at 0
                             bands[] inclusive: arrival = max(floor, T + moves); gaps miss
                             walks end at first arrival (- stationary); hold through H
                             reroute H X,Y: orders[] by Agent iid with issued and repaired walks
                             direct_hits and changed_ids are Agent iids; . waits through H
                             results: repaired, impossible, issue_failed, invalid_closure, refused
                             fares CAP: unsigned decimal u128, one Agent on a four-way cell grid
                             fares[]: decimal price and count, cheapest through +8; no walk
                             exact includes equality; more_than means strictly above cap
                             no_path means disconnected; refused gives a reason and no fares
                             count: decimal count and price, bound exact or at_least, no steps
                             walks N: one-based alternatives, price and NESW walk (- stays put)
                             maybe_more means cap filled; compare count on the same trip
                             count / walks: --budget limits visits, not output size
                             turns WALLET [LABELS]: thresholds and selected fare, bends, NESW walk
                             backups [x,y ...]: total and two routes with fare, NESW walk and
                             uses (listed doors crossed). If a door shuts, pick a route omitting it.
                             backups cap CEILING NODES [x,y ...]: minimum total with both fares
                             at most CEILING (u128). NODES: 0–256, including root, not --budget.
                             Each node runs up to two shortest-path searches. Only no_pair rules
                             out a pair. Invalid input: invalid. Refused: no proof, no cards.
                             All capped decisions include decimal ceiling and numeric node_limit.
                             classes / detours: decimal count, rank and optional cap;
                             bound exact, at_least or more_than; selected walk in NESW
                             Yen: alternatives with rank, price and NESW walk
                             Door Pairs: base price, singles and pairs with effects
                             repair / visits: rounds[0] original, then one per ; batch
                             last round sets agents, outcome and --strict
                             visits: cap via --budget, rank against uncapped quote only
                             field / repair / split: filter Agents to one Goal cell, e.g.
                             --level weighted-bands-48 --agent a2f6e758,99dc8491
                             routes: iid, start, price, NESW walk. Split adds loads, peak and cut.
    --level <spec>           level filter (repeatable / comma-separated); default: all
                             specs: all | * | INDEX | START-END | START..END | START..=END
                                    | IDENTIFIER | IDENT*GLOB | level-iid-or-prefix
    --agent <iid>            agent filter (repeatable / comma-separated); full iid or
                             unique prefix (case-insensitive, dashes optional)
    --agent-id <name>        Agent entity identifier (default: Agent)
    --goal-id <name>         Goal entity identifier (default: Goal)
    --goal-field <name>      Goal EntityRef field on Agent (default: Goal)
    --budget <n>             optional expansion budget
    --seed <n>               assignment seed for multi-goal fallback
    --strict                 exit 1 unless every selected level is all_found (skips ok)

Diagnostics and progress go to stderr. Pipe stdout to save the JSON profile:
    condor-path-lab map.ldtk --run --solver grid-astar --level 0-3 > profile.json

OPTIONS:
    --list-solvers           print registry solver ids and exit
    -h, --help               print this help
";

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: impl IntoIterator<Item = String>) -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = args.into_iter().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "{HELP}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\nTUI: :preview KIND ARGS · :preview pins rechecks · :preview clear forgets.\nCLI: each invocation starts clear.",
            condor_path_lab::solver::preview::HELP,
            condor_path_lab::solver::preview::CLEARANCE_HELP,
            condor_path_lab::solver::preview::SHORTCUT_HELP,
            condor_path_lab::solver::preview::BAY_HELP,
            condor_path_lab::solver::preview::DEPART_HELP,
            condor_path_lab::solver::preview::REROUTE_HELP,
            condor_path_lab::solver::preview::FARE_HELP,
            condor_path_lab::solver::preview::WALK_HELP,
            condor_path_lab::solver::preview::TURN_HELP,
            condor_path_lab::solver::preview::BACKUP_HELP,
            condor_path_lab::solver::preview::MENU_HELP,
            condor_path_lab::solver::preview::SHARED_HELP,
            condor_path_lab::solver::preview::EDIT_HELP
        );
        return Ok(ExitCode::SUCCESS);
    }
    if args.iter().any(|a| a == "--list-solvers") {
        for desc in all_descriptors() {
            println!("{}  {}", desc.id.0, desc.title);
        }
        return Ok(ExitCode::SUCCESS);
    }

    if args.iter().any(|a| a == "--run") {
        let run_args = parse_run_args(&args)?;
        let ok = run_and_print(&run_args)?;
        return Ok(if ok {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        });
    }

    // Interactive TUI path (legacy positional-only parsing).
    match args.as_slice() {
        [] => {
            let path = resolve_project_path(None)?;
            let app = App::open(path)?;
            run_tui(app)?;
            Ok(ExitCode::SUCCESS)
        }
        [path] if !path.starts_with('-') => {
            let path = resolve_project_path(Some(path.as_str()))?;
            let app = App::open(path)?;
            run_tui(app)?;
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(format!("unknown arguments: {}\n\n{HELP}", args.join(" ")).into()),
    }
}

fn parse_run_args(args: &[String]) -> Result<RunArgs, Box<dyn Error>> {
    let mut project: Option<String> = None;
    let mut run = RunArgs::default();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "--run" => {}
            "--strict" => run.strict = true,
            flag if flag == "--preview" || flag.starts_with("--preview=") => {
                if run.preview.is_some() {
                    return Err("supply one --preview".into());
                }
                let value = if let Some(value) = arg.strip_prefix("--preview=") {
                    value
                } else {
                    i += 1;
                    args.get(i).ok_or("--preview requires a value")?
                };
                run.preview = Some(value.to_owned());
            }
            "--solver" => {
                i += 1;
                run.solver = args.get(i).ok_or("--solver requires a value")?.clone();
            }
            flag if flag.starts_with("--solver=") => {
                run.solver = flag.trim_start_matches("--solver=").to_string();
            }
            "--level" => {
                i += 1;
                run.levels
                    .push(args.get(i).ok_or("--level requires a value")?.clone());
            }
            flag if flag.starts_with("--level=") => {
                run.levels
                    .push(flag.trim_start_matches("--level=").to_string());
            }
            "--agent" => {
                i += 1;
                run.agents
                    .push(args.get(i).ok_or("--agent requires a value")?.clone());
            }
            flag if flag.starts_with("--agent=") => {
                run.agents
                    .push(flag.trim_start_matches("--agent=").to_string());
            }
            "--agent-id" => {
                i += 1;
                run.agent_identifier = args.get(i).ok_or("--agent-id requires a value")?.clone();
            }
            flag if flag.starts_with("--agent-id=") => {
                run.agent_identifier = flag.trim_start_matches("--agent-id=").to_string();
            }
            "--goal-id" => {
                i += 1;
                run.goal_identifier = args.get(i).ok_or("--goal-id requires a value")?.clone();
            }
            flag if flag.starts_with("--goal-id=") => {
                run.goal_identifier = flag.trim_start_matches("--goal-id=").to_string();
            }
            "--goal-field" => {
                i += 1;
                run.goal_field_identifier =
                    args.get(i).ok_or("--goal-field requires a value")?.clone();
            }
            flag if flag.starts_with("--goal-field=") => {
                run.goal_field_identifier = flag.trim_start_matches("--goal-field=").to_string();
            }
            "--budget" => {
                i += 1;
                let raw = args.get(i).ok_or("--budget requires a value")?;
                run.budget_expansions = Some(raw.parse()?);
            }
            flag if flag.starts_with("--budget=") => {
                run.budget_expansions = Some(flag.trim_start_matches("--budget=").parse()?);
            }
            "--seed" => {
                i += 1;
                let raw = args.get(i).ok_or("--seed requires a value")?;
                run.seed = Some(raw.parse()?);
            }
            flag if flag.starts_with("--seed=") => {
                run.seed = Some(flag.trim_start_matches("--seed=").parse()?);
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown flag: {flag}\n\n{HELP}").into());
            }
            path => {
                if project.is_some() {
                    return Err(format!("multiple project paths: {path}").into());
                }
                project = Some(path.to_string());
            }
        }
        i += 1;
    }

    if run.solver.is_empty() && run.preview.is_none() {
        return Err(
            format!("--run requires --solver <id> or --preview 'KIND ARGS'\n\n{HELP}").into(),
        );
    }

    run.project = resolve_project_path(project.as_deref())?;
    Ok(run)
}
