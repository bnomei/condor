# Community Benchmark Derived Research v0

This note stores the source-backed benchmark properties Condor can reuse when
building a broader internal stress suite without redistributing third-party map
or scenario assets.

Reviewed: 2026-04-06

## Source basis

- Moving AI Benchmarks: <https://www.movingai.com/benchmarks/>
- Benchmarks for Grid-Based Pathfinding (Sturtevant 2012):
  <https://www.cs.du.edu/~sturtevant/papers/benchmarks.pdf>
- Open Data Commons Attribution License (ODC-By) v1.0:
  <https://opendatacommons.org/licenses/by/1-0/index.html>
- ODC-By summary:
  <https://opendatacommons.org/licenses/by/summary/>
- Pathfinding Benchmarks grid-map index:
  <https://benchmarks.pathfinding.ai/2d-benchmarks/grid-maps/>
- Benchmarks for Pathfinding Search: Iron Harvest (Harabor, Hechenberger,
  Jahn, 2022):
  <https://benchmarks.pathfinding.ai/assets/pdf/Harabor2022.pdf>

## Moving AI takeaways

- Moving AI is valuable as a broad grid benchmark repository spanning
  synthetic and game-derived layout families rather than isolated smoke
  scenarios.
- The paper distinguishes RPG maps, RTS maps, room maps, mazes, and random
  maps and argues that algorithm quality depends on how closely the test maps
  match the intended application.
- RTS-style layouts are less linear than RPG layouts, which makes them a
  stronger next pressure surface for Condor than another narrow toy grid.
- The benchmark discipline separates map assets from problem sets, which fits
  Condor's current manifest-driven harness.
- The problem-set construction uses many random start-goal pairs and bucketed
  difficulty slices rather than one narrow band. Condor can reuse that shape
  for local derived scenario generation.
- The paper also tracks family-level metrics such as path length and sparsity,
  which is a useful reminder that Condor should preserve a short rationale for
  why each derived family is expected to be hard.

## Iron Harvest takeaways

- Iron Harvest is valuable because the same level is represented as grid,
  obstacle map, and navigation mesh.
- The benchmark uses co-feasible instances so representation changes do not
  also change the query set.
- The paper's generation flow is directly reusable without the original assets:
  sample many feasible start-goal pairs, rank them by A* expansion cost, bucket
  the range, and keep representative hard instances.
- The benchmark highlights rasterization effects, narrow passages, clustered
  obstacles, and large RTS-style enclosures. Those pressures are directly
  relevant to Condor's current and planned solver families.
- The benchmark is especially useful as a design reference for Condor because
  it stresses one authored environment through multiple pathfinding views
  without changing the underlying problem intent.

## Reuse boundary

- Moving AI data is explicitly published under ODC-By. Condor can adapt ideas
  from the benchmark and, if desired later, redistribute small attributed
  subsets while preserving notices and attribution.
- The public Iron Harvest pages and paper make the benchmark downloadable for
  research use, but this review did not find an equally explicit public
  redistribution license. Condor should therefore treat Iron Harvest as a
  design influence and citation source unless explicit redistribution
  permission is surfaced later.
- For Condor's current goal, the safer pattern is to create Condor-owned maps
  and scenario sets that cite their inspiration source in one line, while
  keeping official benchmark compatibility as a later optional follow-on rather
  than part of the first packet.

## Condor-native family ideas

- `mai-rts-frontier`: large low-linearity grid maps with obstacle islands and
  several long flank routes, influenced by the RTS-vs-RPG distinction in the
  Moving AI paper.
- `mai-room-local-minima`: room-and-door families with explicit room-size and
  doorway-width sweeps, keeping the "larger local minima" goal of the Moving AI
  room maps.
- `mai-maze-corridor-width`: long-path corridor families with corridor-width
  sweeps and bucketed scenario generation, influenced by the Moving AI maze
  sets.
- `ih-raster-choke`: paired local fixtures whose narrow passages sit near a
  rasterization threshold so Condor can study when grid and geometry views
  disagree without copying any Iron Harvest assets.
- `ih-rts-obstacle-fields`: Condor-owned RTS-style obstacle-field maps with
  representative clustered query sets rather than single showcase scenarios.

## Recommended packet shape for 07

- `07-community-benchmark-atlas-v0` should land a Condor-owned derived atlas,
  not an upstream mirror.
- The packet should export family rows, normalized scenario rows, and source
  reference metadata for derived families informed by Moving AI and Iron
  Harvest.
- The first packet should stage small but nontrivial local family slices rather
  than a single smoke scenario.
- `08-condor-lab-tui-v0` should browse the derived atlas and show provenance
  notes, not raw third-party corpus formats.
