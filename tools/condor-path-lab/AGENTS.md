# Condor Path Lab

## Mission

Provide a private, mutable Vim-style Ratatui Path Lab that loads one LDtk 1.5.3
project, resolves its implicit or sole explicit world, edits levels in place,
runs every runnable public planar Condor solver, and plays returned routes on
one top-down heat-tinted canvas.

## Scope

Package-local LDtk document ownership, projections, public solver adapters,
returned-route playback, and the Path Lab TUI belong here. Runtime algorithms
remain in owner crates; read-only catalog/benchmark labels may come from
`condor-bench`.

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

## Corpus input

Committed LDtk projects under `corpus/` (one world per family folder) are the
sole scenario handoff. Level contract / meta field types live in `src/corpus/`
for loader and solver compatibility; they are not a second scenario format and
are not a build-time stream.

## Validation

Use `just test-condor-path-lab` and `just clippy-condor-path-lab`. Prefer
package-local integration tests over broad workspace validation during edit
loops.

Open a family: `just open-path-lab-corpus <family>`
(`grid` | `any-angle` | `polygon` | `navmesh` | `mapf` | `replanning`).

## Related

`Cargo.toml`, `src/lib.rs`, `tests/ldtk_roundtrip.rs`, `tests/solver_surface.rs`,
`tests/condor_path_lab_tui.rs`, and
`.orchid/spec-research/algorithm-workbench-tui/07-make-specs-handoff.md`.

## Escalate when

A change would require a non-public solver surface, a multi-world workspace, a
new scenario format, an owner-crate contract change, or a dependency edge outside
the architecture-check role for this package.
