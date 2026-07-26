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

## Corpus export boundary (D03)

Harness corpora reach Path Lab only through an **ephemeral, versioned JSONL IR
on stdout** (`condor-path-lab-corpus-ir` v1). That stream is build-time IR only:

- the Path Lab main binary and TUI never open it;
- it is not stored beside LDtk projects and is not a second scenario format;
- only the Path Lab exporter example (G5+) accepts it on stdin;
- generated LDtk under `corpus/` is the sole durable handoff.

Path Lab owns `schemas/corpus-ir-v1.schema.json`, the conversion registry under
`src/corpus/`, and LDtk materialization. Harness owns emission from public
loaders. Duplicate minimal IR types on each side; do not share a crate or
broaden `scripts/architecture-check.py`.

## Validation

Use `just test-condor-path-lab` and `just clippy-condor-path-lab`. Prefer
package-local integration tests over broad workspace validation during edit
loops.

Corpus export edit loop (G5+):

- `just test-path-lab-corpus-pipeline`
- `just generate-path-lab-corpus [selection]`
- `just check-path-lab-corpus [selection|all]`
- `just accept-path-lab-corpus <family>` (one family; no `all`)

## Related

`Cargo.toml`, `src/lib.rs`, `tests/ldtk_roundtrip.rs`, `tests/solver_surface.rs`,
`tests/condor_path_lab_tui.rs`, and
`.orchid/spec-research/algorithm-workbench-tui/07-make-specs-handoff.md`.

## Escalate when

A change would require a non-public solver surface, a multi-world workspace, a
new scenario format, an owner-crate contract change, or a dependency edge outside
the architecture-check role for this package.
