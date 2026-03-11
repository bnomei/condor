# Pathfinding Benchmark Engine (Background Note)

This file remains the project ideation note.
The operational program document now lives at
`docs/pathfinding-program.md`.

Use this overview for the broad idea space.
Use `docs/pathfinding-program.md` when deciding what loops to run next, how to
promote work into specs, and how to keep the project from turning into a single
algorithm-only benchmark.

## Core idea

Build a benchmarkable pathfinding system that can compute shortest paths over
maps with explicit movement and cost rules.

Simple form:

```text
input: grid + start + goal
engine: pathfinding algorithm
output: shortest path
```

Example grid:

```text
S . . # .
# # . # .
. . . . .
. # # # .
. . . . G
```

## Why it is a good improvement problem

This space is a strong candidate for iterative work because it offers:

- deterministic behavior
- clear correctness criteria
- measurable runtime and search-effort metrics
- many algorithm families
- many data-structure and memory-layout choices

## Open design space

Areas worth exploring include:

- algorithms: BFS, Dijkstra, A*, Jump Point Search, hierarchical approaches
- representations: dense grids, flat buffers, chunking, bit-packing
- movement rules: 4-way, 8-way, weighted terrain
- corpora: toy fixtures, generated mazes, city-like maps, terrain-derived maps
- tooling: ASCII output, CSV exports, later visualization

## Important reminder

The project should not optimize around one anecdotal benchmark.
It needs:

- multiple map families
- explicit correctness rules
- reproducible benchmark artifacts
- a loop-to-spec workflow for promoting bounded findings

That workflow is defined in `docs/pathfinding-program.md`.
