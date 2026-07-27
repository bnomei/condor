# Condor Path Lab

## Mission

Provide a private, mutable Vim-style Ratatui Path Lab that loads one LDtk 1.5.3
project, resolves its implicit or sole explicit world, edits levels in place,
runs every runnable public planar Condor solver, and plays returned routes on
one top-down heat-tinted canvas. The same binary also supports headless
`--run` JSON profiles for batch probing without a terminal UI.

## Scope

Package-local LDtk document ownership, projections, public solver adapters,
returned-route playback, the Path Lab TUI, and the headless runner belong here.
Runtime algorithms remain in owner crates; read-only catalog/benchmark labels
may come from `condor-bench`.

## Do

- Depend directly on `condor-pathfinding-grid`, `condor-pathfinding-geometry`,
  and `condor-pathfinding-navmesh` (including the owner's `polyanya` feature).
- Keep LDtk as the only scenario document; preserve insertion-ordered JSON trees
  and patch only supported authored values.
- Expose every runnable public planar solver; normalize returned paths/plans into
  the common route timeline.
- Keep IntGrid mapping, assignment identifier remaps, and UI/solver session state
  in memory only (never as sidecars or Condor-only LDtk keys).

## Do not

- Do not depend on the public facade crate, private candidate modules, or an
  external checkout at runtime.
- Do not add ASCII/native JSON scenario formats, multi-world browsers, live
  Criterion execution, or internal search-expansion frame synthesis.
- Do not write algorithm heat/frontier results back into IntGrid or persist Path
  Lab UI/solver state.
- Do not depend on `condor-harness` (normal or dev). Architecture forbids a
  Path Lab → harness edge.
- Do not reintroduce a harness→Path Lab IR export pipeline; committed LDtk under
  `corpus/` is the durable scenario input.
- Do not dump keymaps or shortcut tables into this guide; the in-app help
  overlay and footer own operator bindings.

## Corpus input

Committed LDtk projects under `corpus/` (one world per family folder) are the
sole scenario handoff for demos and headless runs. Families:

`grid` | `any-angle` | `polygon` | `navmesh` | `mapf` | `replanning`

Level contract / meta field types live in `src/corpus/` for loader and solver
compatibility; they are not a second scenario format and are not a build-time
stream. Game maps work when they carry the right layers and entity types
(Agent/Goal by default, remappable); extra LDtk content is ignored.

---

## TUI

Interactive workbench: open one project, inspect and lightly author the active
level, run public planar solvers, and scrub returned multi-agent routes. Use
this when a human (or an agent explaining to a human) needs spatial context,
compatibility feedback, or document edits. Prefer the runner for batch stats.

### Launch

```bash
# Corpus family world (first level active)
just open-path-lab-corpus <family>

# Explicit project
cargo run -q -p condor-path-lab -- path/to/world.ldtk
```

Path resolution order: positional `WORLD.LDTK` → `CONDOR_PATH_LAB_WORLD` →
`./world.ldtk`. Level selection inside the TUI is in-session (cycle levels);
there is no CLI level filter on the interactive path.

### Layout surfaces

One shell, always the same regions:

| Surface | Role |
| --- | --- |
| **Title** | Project file, active level id, dirty flag, selected solver name (green = runnable on this surface, red = incompatible), mode label, playback speed |
| **Canvas** | Top-down heat-tinted view of the active level: IntGrid terrain, entities, optional numeric overlay, returned routes when a report exists |
| **Inspector** | Contextual readouts for the cursor cell, selected entity, Agent→Goal assignments, last solve result, and soft benchmark-catalog labels for the selected solver |
| **Footer** | Mode-sensitive short hints, or a **playback bar** once a route timeline exists |
| **Status** | Operation message plus assignment summary; colon-command buffer while typing |

Help mode replaces the inspector with the in-app binding/reference panel. That
panel is authoritative for shortcuts; do not restate it here.

### Modes (capabilities)

Modes change what the session is allowed to do; they are not separate apps.

| Mode | Capability |
| --- | --- |
| **Normal** | Browse the active level: move cursor/camera, switch levels, open picker/help/commands, trigger a solve with the current selection |
| **Edit** | Author supported LDtk values in place: IntGrid paint/toggle, session-only terrain remaps, entity select/move, scalar and point-array fields, Agent→Goal linking |
| **Picker** | Browse the full public planar solver registry; every entry is listed; green/red name shows compatibility with the active surface and case selection; confirm runs that solver |
| **Run** | Own returned-route playback: play/pause, step, jump ends, speed, reset, re-resolve |
| **Command** | Colon commands for save/quit/discard, goal reroll, session identifier remaps, and solver settings |
| **Help** | Read-only overlay of bindings and `:set` names; does not mutate the document |

### What the canvas and inspector make visible

- **Terrain** from the projected IntGrid: blocked vs walkable (height/cost),
  unmapped values, and session manual overrides (not written to LDtk).
- **Entities** relevant to planar solvers (Agent, Goal, Obstacle, NavCell,
  NavPortal, …) with selection and field editing for supported types.
- **Assignments**: each Agent → Goal as explicit EntityRef, sole-goal fallback,
  seeded multi-goal pick, or an invalid reason.
- **Last result**: batch outcome, instrumented solve time, optional MAPF
  makespan / failure notes, budget-unavailable disclosure when a setting cannot
  be enforced by that public adapter.
- **Routes**: after a successful/partial solve, polylines on the canvas and a
  timeline the Run mode can scrub. Heat is presentation only — never written
  back into the document as algorithm state.

### Session-only vs durable document

| Durable in LDtk | Session-only (process memory) |
| --- | --- |
| IntGrid cells, entity positions/fields, Goal EntityRefs when saved | Solver pick, case selection, budgets / MAPF / TRA settings |
| Project structure and external `.ldtkl` bodies on write | Manual IntGrid value→terrain remaps |
| | Agent/Goal/Obstacle/Nav* identifier remaps (`:set …`) |
| | Camera, cursor, UI mode, last report, playback clock |

### Solve surface (interactive)

- Registry is the frozen public planar set (grid, any-angle, prepared, replanning,
  MAPF starter, polygon, navmesh — see `all_descriptors`).
- Compatibility join considers projection, cost model, execution mode / case
  selection, endpoint space, and lifecycle prerequisites.
- Incompatible solvers stay selectable so the human can see *why* (status +
  red chrome); a run is refused until the surface matches.
- One active level at a time; switching levels invalidates the last report and
  playback.

### When to use the TUI

- Walk a human through a map, route quality, or assignment failure.
- Edit a level or remapped entity names before trusting a game LDtk.
- Compare solvers visually on the same canvas.
- Not for CI bulk scoring or piping stats — use **Runner**.

---

## Runner

Headless path: load the same LDtk loader and solvers, emit a **compact JSON
profile on stdout**, diagnostics on stderr. No TUI, no file write of the
profile (pipe or redirect if you need a file).

### Launch

```bash
condor-path-lab path/to/world.ldtk --run --solver grid-astar
condor-path-lab path/to/world.ldtk --run --solver grid-astar --level all
condor-path-lab path/to/world.ldtk --run --solver grid-astar --level 0-3,open-*
condor-path-lab path/to/world.ldtk --run --solver grid-astar --level open-64-g0 --agent 66a0506b
condor-path-lab path/to/world.ldtk --run --solver grid-astar --strict | jq '.summary'
condor-path-lab --list-solvers
```

Same project path resolution as the TUI. `--solver` is required with `--run`.

### Level selection (`--level`, repeatable / comma-separated)

Default when omitted: **all** levels in world order.

| Spec | Meaning |
| --- | --- |
| `all` / `*` | Every level |
| `0`, `3` | Zero-based index |
| `0-3`, `0..3`, `0..=3` | Inclusive index ranges |
| `open-64-g0` | Exact identifier, or unique identifier prefix |
| `open-*` | Identifier glob (`*` segments) |
| iid / short hex | Level iid or unique prefix (case-insensitive; dashes optional) |

Hyphenated identifiers such as `open-64-g0` are not parsed as ranges.

### Agent selection (`--agent`, repeatable / comma-separated)

Default: every Agent on each selected level. Filters use **LDtk entity iids**
only (full uuid or unique short prefix, git-style). Per-level misses or
ambiguous prefixes skip that level with a reason; other levels still run.

### Optional knobs

| Flag | Role |
| --- | --- |
| `--agent-id` / `--goal-id` / `--goal-field` | Entity and Goal-ref identifier remaps for game maps |
| `--budget N` | Expansion budget when the adapter supports it |
| `--seed N` | Multi-goal seeded assignment |
| `--strict` | Exit `1` unless every selected non-skipped level is `all_found` |

Exit `2` is reserved for bad args / open failures.

### Output contract

Schema id: `condor-path-lab-run/v1`.

- Root: `project`, `solver`, `levels[]`, `summary`.
- Per level: identifier, iid, index, `outcome`
  (`all_found` | `mixed` | `all_failed` | `skipped` | `incompatible`),
  optional `reason`, `solve_ms`, optional MAPF fields, `agents[]`.
- Per agent: full `iid`, `status` (`found` | `partial` | `fallback` |
  `no_path` | `error`), `steps` (polyline segments when a route exists),
  `cost`, optional `visits` / `error` text.
- **No** path polylines or IntGrid dumps — keep profiles small.

### When to use the runner

- Scripted smoke over a family or a production map.
- CI / gates with `--strict` and `jq` on `summary`.
- Probe “is this level solvable for these agents?” without opening the TUI.
- Not for authoring LDtk or visual route inspection — use **TUI**.

---

## Validation

Use `just test-condor-path-lab` and `just clippy-condor-path-lab`. Prefer
package-local integration tests over broad workspace validation during edit
loops.

## Related

`Cargo.toml`, `src/lib.rs`, `src/run/`, `src/tui/`, `tests/ldtk_roundtrip.rs`,
`tests/solver_surface.rs`, `tests/condor_path_lab_tui.rs`,
`tests/headless_run.rs`, and
`.orchid/spec-research/algorithm-workbench-tui/07-make-specs-handoff.md`.

## Escalate when

A change would require a non-public solver surface, a multi-world workspace, a
new scenario format, an owner-crate contract change, or a dependency edge outside
the architecture-check role for this package.
