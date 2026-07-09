# Generator Inventory v0

Corpus wave **S0**. Documents grid generators embedded via
`src/benchmark_scenario_pack.rs` (`GeneratorKind`).

Synthetic generators build in-memory grids from TOML params. The `atlas`
generator reads Moving AI `.map` / `.scen` from disk.

## Generators

### `open-field`

- **Effect:** empty walkable rectangle (no blocks).
- **Params:** none beyond width/height/start/goal.
- **Story fit:** A\* vs BFS open-field expansion baseline (Condor 4-way). JPS open wins are not assumed on this generator.

### `density-scatter`

- **Effect:** pseudo-random blocked cells from seed hash.
- **Params:** `seed` (u64), `block_modulus` (u32 > 0), `block_threshold` (u32).
- **Preserves:** start, goal, top row, right column walkable.
- **Story fit:** open-ish with noise; density sweeps.

### `rooms-and-corridors`

- **Effect:** vertical partition walls with staggered door gaps.
- **Params:** `partition_spacing` (usize > 0), `gap_width` (usize).
- **Story fit:** rooms/doors local minima; RSR / hierarchical structure.

### `warehouse-aisles`

- **Effect:** vertical shelf walls with periodic cross-aisle openings.
- **Params:** `aisle_spacing` (usize > 0), `cross_aisle_spacing` (usize > 0).
- **Story fit:** long aisles; prep multi-query later (S4).

### `gap-wall`

- **Effect:** full vertical wall at `gap_x` with single opening at `gap_y`.
- **Params:** `gap_x`, `gap_y`.
- **Story fit:** choke / bottleneck.

### `comb-teeth`

- **Effect:** vertical “teeth” dead-ends at `tooth_spacing`.
- **Params:** `tooth_spacing` (usize > 0).
- **Story fit:** heuristic traps / expansion stress.

### `atlas`

- **Effect:** load external map + scenario line.
- **Params:** `source_map`, `source_scen`, `source_line`.
- **Story fit:** format smoke only at current tiny sizes.

## Shared scenario fields

Every grid scenario also declares:

- `scenario_id`, `family`, `slice`
- `width`, `height`, `start`, `goal`
- `movement_model` (`4-way`), `cost_model` (`uniform` \| `weighted`)
- `benchmark_reason`
- optional `cost_rectangles` when weighted
- optional `map_id` (shared layout identity for multi-query families)
- optional `difficulty_bucket` (e.g. short / medium / long expansion buckets)

Reachability is checked at load with BFS (uniform) or Dijkstra (weighted).

## Future generators (not yet implemented)

| Name | Planned wave | Note |
| --- | --- | --- |
| `maze-dfs` | S1 | Only if high-partition rooms fail discrimination |
| polygon layout generators | S3 | Vertex lists + VG witness freeze |
