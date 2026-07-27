# Path Lab corpus LDtk trees

## Mission

Hold committed LDtk 1.5.3 projects used by the Path Lab TUI and headless
`--run` as durable scenario input (one folder per family).

## Scope

Only the checked-in `world.ldtk` + external `levels/*.ldtkl` trees under this
directory. Loader, projections, TUI, and runner live in the parent package.

## Do

- Treat files as ordinary LDtk JSON; edit with Path Lab or careful JSON patches.
- Keep external header/body identity aligned (`identifier`, `iid`, `uid`).
- Follow the package LDtk document contract for entity types, IntGrid terrain
  identifiers, and optional level contract fields.

## Do not

- Do not reintroduce a harness IR export pipeline or store a second scenario
  format beside these projects.
- Do not make runtime crates depend on paths under this tree; Path Lab owns
  open/load.

## Contract (read this)

Full primitives, defs vs instances, world/level topology, and game-map
checklist: **`../AGENTS.md`** section **LDtk document contract**.

Product surfaces: same file sections **TUI** and **Runner**.

## Families

| Folder | Typical projection |
| --- | --- |
| `grid/` | IntGrid + Agent/Goal (cell) |
| `any-angle/` | IntGrid + PlanarX/Y |
| `polygon/` | Obstacle Vertices |
| `navmesh/` | NavCell/NavPortal when present; contract may stamp Navmesh |
| `mapf/` | IntGrid + multi-agent JointMapf |
| `replanning/` | IntGrid + independent queries |

## Validation

Use parent package routes: `just test-condor-path-lab`,
`just open-path-lab-corpus <family>`, or
`condor-path-lab corpus/<family>/world.ldtk --run --solver …`.

## Escalate when

A change would require multi-world projects, non-1.5.3 LDtk, or a scenario
format other than LDtk under this tree.
