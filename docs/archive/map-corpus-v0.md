# Map Corpus v0

This document is the output artifact for `map-corpus-excavation/C001`.
It freezes the initial corpus taxonomy for `condor` and states what belongs in
the repo now versus what stays deferred until later loops or specs.

## 1. Usage Classes

Every map should belong to one primary usage class:

- `correctness`: small fixtures with explicit reachability and, when practical, explicit optimal cost
- `benchmark`: reproducible scenario packs used for performance comparisons
- `exploratory`: broader map families used to discover future benchmark or correctness candidates

A map can later graduate from `exploratory` to `benchmark` or `correctness`, but
it should not start in all three roles at once.

## 2. Tier Taxonomy

### Tier 0: Toy Fixtures

Purpose:

- tiny hand-authored cases for unit tests, debugging, and path-shape inspection

In-repo now:

- yes

Starter families:

- straight path
- single-gap wall
- unreachable split
- narrow corridor turn
- multiple-equal-shortest-path cases

Usage class:

- `correctness`

### Tier 1: Deterministic Synthetic Packs

Purpose:

- medium-sized generated maps for reproducible algorithm comparisons

In-repo now:

- yes

Starter families:

- random obstacle fields at fixed densities
- rooms-and-corridors generators
- maze and labyrinth generators
- open fields with forced choke points
- sparse islands with connected and disconnected variants

Usage class:

- `benchmark`
- `correctness` smoke coverage when a fixture is small enough to assert exactly

### Tier 2: Structured Human-Like Synthetic Maps

Purpose:

- maps that resemble streets, aisles, districts, or campus blocks without needing raw external data yet

In-repo now:

- yes, but only as deterministic generated fixtures

Starter families:

- city-block street grids
- warehouse aisle layouts
- campus-style block-and-courtyard layouts

Usage class:

- `benchmark`
- `exploratory`

### Tier 3: Derived Terrain or City Data

Purpose:

- weighted or blocked maps derived from real terrain, road, or land-cover style inputs

In-repo now:

- yes, through the external benchmark atlas ingest foundation
- Moving AI city and game-map subsets are now supported with explicit provenance

Starter families:

- `moving-ai-city`: canonical city-map subsets from Moving AI
- `moving-ai-tiny`: minimal external atlas ingest cases for foundation testing

Usage class:

- `exploratory`
- `benchmark`

### Tier 4: Adversarial Stress Maps

Purpose:

- intentionally difficult cases that expose heuristic traps, dead ends, or degenerate search behavior

In-repo now:

- partially
- hand-authored or generated adversarial fixtures are allowed
- large stress packs should wait until the benchmark harness is frozen

Starter families:

- dead-end combs
- long snake corridors
- disconnected island fields
- heuristic-trap mazes

Usage class:

- `exploratory`
- later `benchmark`

## 3. Starter v0 Family Shortlist

The first concrete `v0` shortlist should be:

- `toy-basic`: tiny hand-authored correctness fixtures
- `toy-blocked`: unreachable and split-map correctness fixtures
- `synthetic-density`: fixed-seed obstacle-density packs
- `synthetic-chokepoint`: fixed-seed choke-point and bottleneck maps
- `synthetic-rooms`: fixed-seed rooms-and-corridors packs
- `synthetic-maze`: fixed-seed maze and labyrinth packs
- `structured-city`: deterministic city-block generator output
- `structured-warehouse`: deterministic aisle-layout generator output
- `adversarial-comb`: dead-end and trap-heavy stress shapes

Everything else stays exploratory until the harness and correctness lanes can
judge it cleanly.

## 4. Minimum Manifest Fields

Every benchmarkable or correctness-eligible map should eventually carry at
least:

- `map_id`
- `family`
- `usage_class`
- `provenance_kind`
- `generator_or_source`
- `generator_version`
- `seed`
- `dimensions`
- `movement_model`
- `cost_model`
- `reachability_expectation`
- `tags`
- `notes`

Additional fields when applicable:

- `expected_optimal_cost`
- `expected_path_length`
- `license`
- `source_reference`
- `normalization_notes`

## 5. Provenance Rules

The `v0` rules are:

- Hand-authored fixtures may live in-repo directly.
- Generated fixtures may live in-repo if the generator, version, seed, and parameters are recorded.
- No benchmark claim should rely on a map that cannot be reproduced from tracked metadata.
- Raw external datasets do not belong in-repo during `v0`.
- Derived external maps may only enter after a later spec defines source reference, license handling, normalization steps, and size limits.
- Correctness fixtures should record reachability expectations and exact optimal cost whenever feasible.
- Benchmark fixtures should prefer deterministic regeneration over large checked-in blobs.

## 6. In-Repo Now vs Deferred

Put in-repo now:

- Tier 0 hand-authored correctness fixtures
- Tier 1 deterministic generated packs
- Tier 2 deterministic structured synthetic packs
- small adversarial maps that can be reproduced cheaply

Defer for later loops or specs:

- raw topographical datasets
- raw city or road-network exports
- large raster or mesh inputs
- heavyweight derived corpora without clear normalization rules
- any map family whose provenance or reproduction story is still vague

## 7. Next Questions

The next bounded decisions for this loop are:

- which deterministic generators make the `v0` cut for Tier 1 and Tier 2
- what concrete manifest file format should represent the fields above
- whether the first emitted spec should be a fixture-manifest implementation or a starter generated fixture pack
