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

## Corpus trees

Committed LDtk under `corpus/<family>/` is the durable scenario input (no
regeneration pipeline). Layout:

```text
corpus/<family>/
  world.ldtk              # project root: defs + level headers (externalLevels)
  levels/<id>.ldtkl       # external level bodies (layerInstances, entities)
```

Families: `grid` | `any-angle` | `polygon` | `navmesh` | `mapf` | `replanning`.

There is no per-folder README; this guide is the agent contract for those files.
Types for optional level-field contracts live in `src/corpus/contract.rs`.

---

## LDtk document contract

Path Lab treats LDtk **1.5.3 JSON** as the only scenario document. It is plain
JSON (project `.ldtk` + optional external `.ldtkl`). Agents edit and inspect
files with normal JSON tools; Path Lab is the consumer that projects a subset
into Condor solvers. Extra layers, entities, enums, and fields are ignored.

Canonical load/edit code: `src/document/` (especially `ldtk.rs`, `assignment.rs`).
Projections: `src/projection/`. Contract field names: `src/corpus/contract.rs`.

### Document topology (where things live)

```text
world.ldtk                          # project root
├── jsonVersion = "1.5.3"           # required
├── iid, defs, levels | worlds      # structure
├── defs                            # definitions (schema of the project)
│   ├── layers[]                    # IntGrid, Entities, …
│   │   └── intGridValues[]         # value + identifier + color (terrain auto-map)
│   ├── entities[]                  # Agent, Goal, Obstacle, NavCell, …
│   │   └── fieldDefs[]             # Goal, CaseId, Vertices, …
│   ├── enums[]                     # optional; corpus often stores enum-like
│   │                               # values as plain strings on instances
│   └── levelFields[]               # optional level-field defs (contract names)
├── levels[]                        # implicit world: level headers at root
│   OR worlds[0].levels[]           # sole explicit world (Path Lab allows 0 or 1)
└── externalLevels / externalRelPath
    └── levels/<id>.ldtkl           # body: layerInstances + entityInstances

level header (in world.ldtk levels[])
├── identifier, iid, uid, pxWid, pxHei
├── externalRelPath                 # relative to project dir when external
├── fieldInstances[]                # level contract + soft meta (by __identifier)
└── layerInstances                  # null/empty when body is external

level body (embedded or .ldtkl)
├── identifier, iid, uid            # must match header when external
└── layerInstances[]
    ├── IntGrid: intGridCsv, __gridSize, __cWid, __cHei, pxOffset*
    └── Entities: entityInstances[]
        ├── __identifier, iid, px, __grid, fieldInstances[]
        └── fieldInstances: __identifier, __type, __value
```

**World cardinality:** Path Lab opens either root `levels` (implicit world) or
exactly one entry in `worlds[]` (sole explicit world). Multi-world projects are
rejected. Prefer one IntGrid + one Entities layer for planar work; decorative
layers are fine and ignored.

### What Path Lab reads (API surface)

| Source JSON | Path Lab use |
| --- | --- |
| `defs.layers` IntGrid `intGridValues` | Terrain class colors + auto identifiers |
| Active level IntGrid `intGridCsv` + grid size/offsets | Grid projection, canvas, paint |
| Entity instances by `__identifier` | Agents, goals, obstacles, nav cells/portals |
| Entity `px` / `__grid` | Start/goal cell or continuous endpoints |
| Entity `fieldInstances` | Goal refs, CaseId, PlanarX/Y, Vertices, Enabled, … |
| Level `fieldInstances` | Optional hard contract + soft meta |
| Everything else | Ignored (tiles, auto-layers, UI, extra entities) |

Session-only remaps (not LDtk keys): entity identifier names for Agent/Goal/
Obstacle/Nav*, Goal field name, IntGrid value→terrain overrides. Defaults below.

### Definitions vs instances

| Kind | Defined in | Instantiated in |
| --- | --- | --- |
| Layer types / IntGrid value ids | `defs.layers` | `layerInstances` on the level body |
| Entity types + field defs | `defs.entities` | `entityInstances` on Entities layers |
| Level field names | `defs.levelFields` (optional) | level header `fieldInstances` |
| Enum symbols | `defs.enums` (optional) | string/enum `__value` on fields |

When adapting a game map, either rename game entity types to Path Lab defaults
or remap identifiers in the TUI / runner (`--agent-id`, etc.). Field names on
instances must match what Path Lab looks up (or the session remap).

### IntGrid terrain (grid / any-angle / MAPF / replan)

Require an **authored IntGrid layer** for grid-family solvers. Present CSV values
must resolve via:

1. Auto identifiers on `defs.layers[].intGridValues[].identifier`, or
2. Session manual mapping in the TUI (not saved to LDtk).

| Identifier pattern | Meaning |
| --- | --- |
| *(value `0`)* | Always empty walkable (cost 1) even without a def |
| `Blocked` | Impassable |
| `Walkable` | Walkable height 0, cost 1 |
| `Walkable_H{n}_C{m}` | Walkable height `n`, cost `m` (`m` ≥ 1) |

Unmapped non-zero values block grid projection. Unit-cost solvers require every
walkable present value to have cost 1.

### Entity primitives (defaults)

Identifiers are defaults; remappable in session.

#### Agent (query start)

| Field | Type | Role |
| --- | --- | --- |
| *(position)* | entity `px` | Start; snapped to IntGrid cell for cell-mode |
| `Goal` | EntityRef | Preferred Goal link (same level) |
| `CaseId` | String | Optional case grouping for batch/MAPF selection |
| `AgentId` | String | Soft label only (not used as solver key; iid is identity) |
| `PlanarX`, `PlanarY` | Float | Optional continuous start (any-angle / source-units) |

Assignment when `Goal` is null: sole Goal on the level, else seeded random among
Goals (session seed). Cross-level or wrong-role refs are invalid for that agent.

#### Goal (query end)

| Field | Type | Role |
| --- | --- | --- |
| *(position)* | entity `px` | Goal cell / continuous end |
| `PlanarX`, `PlanarY` | Float | Optional continuous goal |

#### Obstacle (polygon projection)

| Field | Type | Role |
| --- | --- | --- |
| `Vertices` | Array\<Point\> (`cx`/`cy`) | ≥3 vertices; converted to level pixels via grid size + layer offset |

Used when solvers need `ProjectionKind::Polygon` / polygon family.

#### NavCell / NavPortal (navmesh projection)

Defaults used by `project_navmesh` (often absent from older corpus trees; still
the interface for real navmesh maps):

| Entity | Field | Type | Role |
| --- | --- | --- | --- |
| `NavCell` | `Vertices` | Array\<Point\> | Convex cell polygon (≥3) |
| `NavCell` | `Enabled` | Bool | Optional; default enabled |
| `NavPortal` | `CellA`, `CellB` | EntityRef | Same-level NavCells |
| `NavPortal` | `Left`, `Right` | Point | Portal segment endpoints |
| `NavPortal` | `Enabled` | Bool | Optional; default enabled |

### Level field contract (optional hard + soft)

Corpus levels stamp these as level `fieldInstances` keyed by `__identifier`.
**Absence is fine** for game maps: Path Lab uses legacy inference (grid if IntGrid
authored, IndependentQueries, Cell endpoints).

#### Hard contract (when `CorpusSchemaVersion` is present)

Must be version `1` with all of:

| Field | Type | Values / notes |
| --- | --- | --- |
| `CorpusSchemaVersion` | Int | `1` |
| `ProjectionKind` | Enum/string | `Grid` \| `Polygon` \| `Navmesh` |
| `ExecutionMode` | Enum/string | `IndependentQueries` \| `SharedGoalBatch` \| `JointMapf` |
| `EndpointSpace` | Enum/string | `Cell` \| `GridContinuous` \| `SourceUnits` |
| `SourceUnitsPerPixel` | Float | Optional affine; needed for SourceUnits / continuous frames |
| `SourceOriginX`, `SourceOriginY` | Float | Optional affine origin |

Hard fields drive solver compatibility (not soft ranking).

#### Soft meta (never a hard gate)

| Field | Type | Notes |
| --- | --- | --- |
| `PackId` | String | Provenance |
| `HarnessKind` | Enum/string | `Map` \| `Scenario` \| `Fixture` \| `Scene` \| `TraceInitial` |
| `PrimaryFamily` | String | `grid`, `any-angle`, `polygon`, `navmesh`, `mapf`, `replanning` |
| `RecommendedSolver` | String | Registry id (e.g. `grid-astar`); Auto soft-hint only |
| `Notes` | String | Free text |

### Projection families (what a level must carry)

| Family | Geometry source | Typical endpoints | Typical execution |
| --- | --- | --- | --- |
| Grid / MAPF / replan | Authored IntGrid + terrain map | Agent/Goal cell from `px` | IndependentQueries or JointMapf |
| Any-angle | Same IntGrid | Prefer `PlanarX`/`PlanarY`, else cell center | IndependentQueries, GridContinuous |
| Polygon | `Obstacle` + `Vertices` | Planar / source units | IndependentQueries |
| Navmesh | `NavCell` / `NavPortal` | Planar / source units | IndependentQueries |

A single project may mix levels of different families; each level is projected
independently from its body + fields.

### Editing rules for agents

- Preserve insertion-ordered JSON (`serde_json` preserve_order); do not re-sort
  object keys wholesale when patching.
- Prefer patching instance fields (`fieldInstances`, `intGridCsv`, entity `px`)
  over rewriting entire `defs` unless adding new entity/layer types.
- External levels: keep header `identifier` / `iid` / `uid` aligned with the
  `.ldtkl` body; paths in `externalRelPath` stay relative to the project dir.
- Entity identity for solvers and `--agent` filters is **`iid`**, not `AgentId`.
- EntityRef `__value` shape uses LDtk's object with at least `entityIid` (and
  usually `layerIid` / `levelIid`); Path Lab rejects cross-level Goal refs.
- Do not invent Condor-only keys inside LDtk; session state stays outside the file.
- Decorative content may remain; Path Lab never requires a “minimal only” map.

### Minimal game-map checklist

To make an existing full-game LDtk usable without rebuilding the whole project:

1. `jsonVersion` 1.5.3 (or export to 1.5.3).
2. Single world (root levels or one explicit world).
3. An IntGrid walkability layer **or** polygon/navmesh entity geometry for the
   solver family you will run.
4. Entity types (or remaps) for starts/goals: default `Agent` + `Goal`.
5. Optional `Goal` EntityRef on each Agent; else sole/seeded assignment.
6. Optional level contract fields if you want explicit ProjectionKind/mode.
7. Open in TUI or `condor-path-lab … --run --solver …` to verify.

### Worked identity example

From corpus grid `open-64-g0`:

- Level header: `identifier` = `open-64-g0`, `iid` = level uuid, body in
  `levels/open-64-g0.ldtkl`.
- Agents: entity `__identifier` = `Agent`, each with own `iid`, optional
  `CaseId` / `AgentId`, `Goal` → Goal entity iid on the same level.
- Terrain: IntGrid values `1`/`2`/`3` with identifiers `Blocked` / `Walkable` /
  `Walkable_H1_C2` in `defs.layers`.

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

One responsive shell. Wide terminals show the canvas beside the browser and
detail panes; compact terminals show the focused pane full-body. The focus
cycle contains only currently available panes, including Timeline only after a
result exists.

| Surface | Role |
| --- | --- |
| **Title** | Project file, active level id, dirty flag, selected solver (✓/green = runnable, ×/red = incompatible), base mode, focus, playback speed |
| **Canvas** | Top-down heat-tinted view of the active level: IntGrid terrain, entities, optional numeric overlay, returned routes when a report exists |
| **Browser** | Stable-ID tree for levels, terrain, entities/fields, cases/assignments, every solver/setting, and result Agents/paths |
| **Detail** | Context for the selected browser row; returned paths materialize only their visible step window |
| **Timeline** | Returned-route scrubber and metrics; remains separate from the contextual footer |
| **Footer** | Focus- and mode-sensitive hints generated from the same typed binding metadata as dispatch and help |
| **Status** | Toned operation message and assignment summary; active editor text while an overlay owns input |

Help, search, pickers, command entry, and value editors are modal overlays.
Below `50×12` they use the whole terminal. The in-app help panel is
authoritative for shortcuts; do not restate it here.

### Modes and interaction layers

Only Normal and Edit are persistent capabilities. Temporary interactions are
overlays so closing one restores the invoking base mode and pane focus.

| Mode | Capability |
| --- | --- |
| **Normal** | Browse the active level and stable project/result tree, open mnemonic pickers/help/commands, and run the selected solver |
| **Edit** | Author supported LDtk values in place: IntGrid paint/toggle, session-only terrain remaps, entity select/move, scalar and point-array fields, Agent→Goal linking |
| **Overlays** | Help, picker/filter, browser search, command, field edit, and terrain mapping route input before base commands; `Esc` pops exactly one layer |
| **Timeline focus** | Play/pause, step, jump, seek, speed, and rerun without introducing a separate Run mode |

Base-mode `Esc` leaves Edit or is a no-op in Normal; `q` is the explicit quit
command. Selection is preserved by stable domain identity rather than row
index across filter, expansion, level, and result projections.

### What the canvas, browser, and detail panes make visible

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
  focused timeline the operator can scrub. Heat is presentation only — never written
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
- Incompatible solvers stay selectable so the human can see *why* (status,
  × marker, and error tone); a run is refused until the surface matches.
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

Use the TUI project path rules. Pair `--run` with either `--solver` or `--preview 'KIND ARGS'`. Keep previews separate from Auto and the solver registry. The runner starts without saved pins. See `src/solver/preview.rs` and `src/solver/preview/rounds.rs`.

- `field`, `repair` and `split` accept multiple Agents sharing one Goal cell, even when Goal iids differ. Respect case boundaries.
- `assign any` and `delays any H D0,D1,…` require a complete, single-case JointMapf level. Only these previews treat all Goal entities as interchangeable. Keep named links unchanged. Index inclusive dates and delayed bays from zero by ascending Goal iid. Assignment supplies no walk; play every returned delay tick, including waits. See `src/solver/preview/bays.rs`.
- `repair` and `visits` apply semicolon-separated batches to one owned session per level. Treat round zero as the original and the last round as the level outcome for `--strict`.
- Only `count`, `walks` and `visits` accept preview budgets. For `visits`, select the one-based rank on the uncapped quote. If the session declines, run A* on its edited grid with the requested budget and leave rank evidence absent.
- `count` reports cheapest point sequences without playback. `walks N` plays a prefix of 1–16 such walks for one Agent. Keep corner swaps distinct. A full prefix may omit ties: compare with `count` on the same trip. See `src/solver/preview/menus.rs`.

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
- Keep exact decimal prices under `levels[].preview`, per successful route for shared goals. Field queries can fail individually. A refused split returns no routes, peak or cut. Leave agent `cost` null for previews. Report actual `visits` for budget-aware previews. Only `visits` provides `total_visits` for an uncapped quote.
- Per agent: full `iid`, `status` (`found` | `partial` | `fallback` |
  `no_path` | `error` | `replan` | `refused` | `exhausted` | `assigned` | `no_rescue` | `report`), `steps` (polyline segments when a route exists),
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

`Cargo.toml`, `src/lib.rs`, `src/document/ldtk.rs`, `src/corpus/contract.rs`,
`src/projection/`, `src/run/`, `src/tui/`, `corpus/`, `schemas/ldtk-1.5.3.json`,
`tests/ldtk_roundtrip.rs`, `tests/solver_surface.rs`,
`tests/condor_path_lab_tui.rs`, `tests/headless_run.rs`, shared chrome in
`tools/condor-tui`, and
`.orchid/spec-research/algorithm-workbench-tui/07-make-specs-handoff.md`.

## Escalate when

A change would require a non-public solver surface, a multi-world workspace, a
new scenario format, an owner-crate contract change, or a dependency edge outside
the architecture-check role for this package.
