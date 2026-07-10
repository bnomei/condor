# Condor Roadmap

This document is the **active product roadmap** after the public-readiness chain
and the first broader foundation wave (atlas, Condor Lab, prepared grid, MAPF
foundation, dynamic navmesh, progress tracker).

It does **not** replace:

- `docs/pathfinding-program.md` — program control plane and north star
- `docs/grand-plan-v2.md` — short position note after the last landed wave
- `docs/exp-algo.md` / `docs/continuous-competitor-portfolio-v0.md` — research intake
- `docs/synthetic-story-corpus-waves-v0.md` — synthetic map / story-corpus waves (S0–S5)
- `docs/story-family-contract.md` — story family schema + CI policy (S0)
- `docs/generator-inventory-v0.md` — grid generator params (S0)
- `docs/story-grid-lab-v0.md` / `docs/story-when-which-grid-algo-v0.md` — S1 grid story lab
- `docs/story-weighted-any-angle-lab-v0.md` — S2 weighted + any-angle lab
- `docs/story-continuous-tfs-v0.md` — S3 continuous TFS depth

It **does** answer: what should we build next, in what order, and which
algorithm groups must be signed off before implementation.

## 1. Strategy

Condor’s long-term shape remains:

1. **Benchmark authority** — honest packs, comparable reports, keep/revert evidence
2. **Reference implementation library** — stable surfaces per problem model
3. **Interactive pathfinding lab** — inspect traces, diffs, and paths

### What is exhausted

Narrow **micro-descendant selection** is exhausted as a default mode:

- further TRA* waypoint admission / promotion / demotion policy leaves
- another A* tie-break or neighbor-order experiment without new corpora
- family-level “maybe later” buckets without a concrete surface and pack

Those loops parked honestly. Reopen them only when a **signed-off group** plus a
**discriminating benchmark** forces a bounded packet.

### What is not exhausted

- Stress and portfolio benchmarks that can **measure** improvement
- Promoting capture-only lanes to Criterion-backed coverage
- Original continuous algorithms **behind packs that can crown or kill them**
- One major new capability lane at a time (prepared-grid acceleration, MAPF CBS,
  Lab inspection) once surfaces are signed off

### Operating rule

```text
sign off surface group
  → freeze intended public surface + pack expectations
  → implement / measure only inside that group
  → promote findings with keep/revert evidence
  → do not open the next algorithm-heavy group by inertia
```

No algorithm implementation packet should land without an approved group row in
§3 and a named intended surface.

## 2. Sign-off process

Each **surface group** below is a decision unit. Sign-off means:

| Field | Meaning |
| --- | --- |
| **Problem model** | Inputs and optimality / movement contract |
| **Intended surface** | Public trait, builder, or workflow type to own the group |
| **In scope** | Algorithms or infrastructure allowed in this group |
| **Out of scope** | Explicit non-goals so descendants do not leak in |
| **Evidence bar** | What pack / report / scorecard status counts as “done enough” |
| **Status** | `landed`, `partial`, `proposed`, `deferred` |
| **Sign-off** | `pending` until explicitly approved; then `approved` + date |

### How to sign off

1. Read the group row (problem model + intended surface + in/out of scope).
2. Approve or edit the intended surface **before** specs or loops emit work.
3. Mark `Sign-off: approved (YYYY-MM-DD)` in this file (or note rejection / defer).
4. Only then open a loop or `specs/` packet that cites the group id (e.g. `G-BENCH`).

Until sign-off is `approved`, research may sketch designs, but implementation
packets must not treat the group as committed.

### Priority of sign-offs

**Locked 2026-07-09** (see §5 checklist):

1. `G-BENCH` + `G-CONT-STRESS` + `G-CONT-PREP` — Wave A (active)
2. `G-CONT-EXACT` + `G-CONT-ORIG` — Wave B after packs exist
3. `G-PREP-GRID` — Wave C default (prepared-grid acceleration)
4. Deferred this cycle: `G-MAPF`, `G-LAB-V2`, `G-DYN-GRID` Criterion push,
   `G-DYN-NAV`, `G-STEER`, practical-navmesh micro-leaves

## 3. Surface groups (sign-off board)

Legend for **Status**:

- `landed` — public surface exists and is usable
- `partial` — foundation or subset exists; group goal not finished
- `proposed` — planned; needs sign-off before build
- `deferred` — intentionally not next

---

### G-GRID — Static and weighted grid search

| | |
| --- | --- |
| **Problem model** | Discrete grid; 4-way (and existing weighted) movement; one-shot query |
| **Intended surface** | `Pathfinder` + `SearchRequest` / `SearchResult` on `Grid` |
| **In scope (landed)** | `Bfs`, `AStar`, `BidirectionalBfs`, `Dijkstra`, `JumpPointSearch`, `RectangularSymmetryReduction` |
| **Out of scope** | Any-angle float paths; multi-agent; preprocess acceleration (see other groups) |
| **Evidence bar** | Scenario pack + weighted pack + community-derived pack covered |
| **Status** | `landed` |
| **Sign-off** | `approved` (baseline library — no new work unless a pack forces it) |
| **Roadmap action** | Maintain only; no new micro-variants without `G-BENCH` evidence |

---

### G-ANY-ANGLE — Any-angle grid paths

| | |
| --- | --- |
| **Problem model** | Grid occupancy; continuous path cost; line-of-sight parents |
| **Intended surface** | `AnyAnglePathfinder` + `AnyAngleSearchRequest` / result types |
| **In scope (landed)** | `ThetaStar`, `LazyThetaStar`, `Anya` |
| **Out of scope** | Exact polygonal scenes; navmesh; grid `Pathfinder` mutation |
| **Evidence bar** | Any-angle benchmark pack covered for primary solvers |
| **Status** | `landed` |
| **Sign-off** | `approved` (lane complete for v0) |
| **Roadmap action** | No new any-angle algorithm unless stress packs show a gap |

---

### G-CONT-EXACT — Exact continuous polygonal search

| | |
| --- | --- |
| **Problem model** | Continuous ℝ²; polygonal obstacles; exact Euclidean shortest path |
| **Intended surface** | `PolygonPathfinder` on `PolygonScene` |
| **In scope (landed)** | `VisibilityGraph` (reference), `TopologicalFractureSearch` (original) |
| **Out of scope** | Navmesh-only methods; rasterized grid A* as primary comparator |
| **Evidence bar** | Toy polygon pack proves cost consistency; **not** yet a discriminating stress suite |
| **Status** | `partial` (algorithms landed; evaluation too thin) |
| **Sign-off** | `approved` (2026-07-09) — `PolygonPathfinder` stays the home for exact online polygonal solvers |
| **Roadmap action** | After stress packs land, measure and optionally optimize TFS here |

---

### G-CONT-PREP — Repeated-query polygonal preprocess

| | |
| --- | --- |
| **Problem model** | Static polygonal domain; many queries after one build |
| **Intended surface** | `ContinuousShortestPathMap` / `PolygonShortestPathMapBuilder` (+ prepared map types) |
| **In scope (landed)** | Continuous shortest-path map preprocess + query |
| **Out of scope** | Dynamic obstacles; online single-query competition with VG/TFS without preprocess accounting |
| **Evidence bar** | Capture artifact exists; promote toward Criterion-backed pack when signed |
| **Status** | `partial` (capture-only on scorecard) |
| **Sign-off** | `approved` (2026-07-09) — promote under Benchmark Authority with repeated-query evidence |
| **Roadmap action** | Wave A: clearer scorecard standing + repeated-query stress pack |

---

### G-NAVMESH — Exact and practical navmesh routing

| | |
| --- | --- |
| **Problem model** | Deterministic navmesh cells/portals; one-shot or prepared query |
| **Intended surface** | `NavmeshPathfinder` / `PreparedNavmeshBuilder` (recommended: `TRAStarBuilder`) |
| **In scope (landed)** | `Polyanya`, `ChannelSearch`, `TAStar`, `TRAStarBuilder` + waypoint/cache descendants |
| **Out of scope** | Further waypoint policy micro-leaves by default; local steering |
| **Evidence bar** | Navmesh packs covered for primary solvers |
| **Status** | `landed` (practical leaf-chasing deferred) |
| **Sign-off** | `approved` for maintenance; **reject** new policy leaves unless a pack names a gap |
| **Roadmap action** | Park micro-descendants; reopen only with benchmark-named failure mode |

---

### G-DYN-GRID — Dynamic grid replanning

| | |
| --- | --- |
| **Problem model** | Grid changes or moving goals; stateful replan |
| **Intended surface** | `GridReplanner` / interpolated replanner traits and result surfaces |
| **In scope (landed)** | `LifelongPlanningAStar`, `DStarLite`, `FieldDStar`, partial/fallback/moving-goal foundations |
| **Out of scope** | Multi-agent MAPF; continuous polygonal dynamics |
| **Evidence bar** | Replan trace packs / capture catalog; Criterion promotion optional later |
| **Status** | `partial` (capture-heavy) |
| **Sign-off** | `deferred` (2026-07-09) — stay capture-only for this cycle unless a later re-approval |
| **Roadmap action** | Keep capture catalogs honest; do not spend Wave A tokens on Criterion promotion |

---

### G-DYN-NAV — Dynamic navmesh availability

| | |
| --- | --- |
| **Problem model** | Known cell/portal availability changes on an existing navmesh |
| **Intended surface** | `DynamicNavmeshState` + update traces + prepared rebuild query path |
| **In scope (landed)** | Availability updates, rebuild-backed prepared queries |
| **Out of scope (for now)** | Incremental geometric repair, tactical threat fields, off-mesh links, ORCA |
| **Evidence bar** | Capture report exists; not full incremental-repair claims |
| **Status** | `partial` |
| **Sign-off** | `deferred` until a benchmark or product use case names a gap |
| **Roadmap action** | No incremental-repair packet without explicit re-approval |

---

### G-PREP-GRID — Prepared static grid acceleration

| | |
| --- | --- |
| **Problem model** | Static grid; build once, many queries; optional hierarchical abstraction |
| **Intended surface** | `PreprocessedGridBuilder` / `PreparedGridSearch` |
| **In scope (landed)** | `StaticPreparedGridBuilder` (pass-through baseline), `HPAStarBuilder` |
| **In scope (proposed)** | Subgoal-graph foundation; optional compressed path-database research slice |
| **Out of scope** | Dynamic map edits inside this surface; MAPF |
| **Evidence bar** | Atlas-sized or community-derived packs; query speed vs one-shot A*/JPS; build-cost reported |
| **Status** | `partial` (contract + HPA* + subgoal; **S4 multi-query scale still shows no acceleration claim**) |
| **Sign-off** | `approved` (2026-07-09) — Wave C default track; surface stays `PreprocessedGridBuilder` |
| **Roadmap action** | Wave A measurement landed. S4 capture (lab multi-query + open-field-128×32 + warehouse-128×96×64) is cost-correct but HPA* query stitch loses badly to online A*; subgoal is near-parity only. Keep scorecard CaptureOnly / correctness-first until a measured prep win (likely needs HPA abstract-graph/query engineering, not more 128-scale maps alone). |

---

### G-MAPF — Multi-agent pathfinding

| | |
| --- | --- |
| **Problem model** | N agents, shared grid, conflict-free plans, validation metrics |
| **Intended surface** | `mapf` module types: problem, plan, validator, planner trait/workflow |
| **In scope (landed)** | Model, fixtures, validator, fixed-order starter planner |
| **In scope (proposed)** | CBS baseline; later ECBS/ICBS only after CBS evidence; optional MAPF import shape |
| **Out of scope** | Claiming Moving AI MAPF parity before import + honest packs; local steering (ORCA) |
| **Evidence bar** | MAPF fixture pack + capture → real solve reports with conflicts/cost |
| **Status** | `partial` |
| **Sign-off** | `deferred` (2026-07-09) — not the Wave C pick this cycle; revisit after prep-grid or new goals |
| **Roadmap action** | Maintain foundation only; no CBS packet until explicit re-approval |

---

### G-BENCH — Benchmark authority

| | |
| --- | --- |
| **Problem model** | Evaluation infrastructure (not a pathfinding algorithm) |
| **Intended surface** | Scenario packs + capture examples + report schema + scorecard/tracker/atlas; later standing/diff summaries |
| **In scope** | Promote capture-only → covered where justified; stress packs; portfolio / candidate-wave reports; provenance discipline |
| **Out of scope** | Hosted leaderboard, online submission service, scraping raw third-party dumps without Condor-owned subsets |
| **Evidence bar** | Scorecard rows honest; new packs machine-capturable; compare tools usable |
| **Status** | `partial` (Wave A wall-clock Covered for continuous stress, any-angle, story packs; SPM + prep multi-query capture exist; MAPF/dyn still open) |
| **Sign-off** | `approved` (2026-07-09) — **primary Wave A track** |
| **Roadmap action** | Prep S4 scale evidence landed without acceleration claim; next G-BENCH leverage is honest CaptureOnly promotions or new discriminating packs — not more tiny prep maps. No hosted leaderboard. |

#### G-BENCH intended deliverables (when approved)

1. Scenario-pack and report-schema expectations for the next wave (doc + examples).
2. Continuous stress pack(s) for polygonal scenes (see `G-CONT-STRESS`).
3. Promote selected capture-only rows (priority: ContinuousShortestPathMap, prepared grid / HPA*).
4. Portfolio / incumbent-vs-candidate summaries that can evolve toward standings.
5. Keep tracker/scorecard/stability matrix paths consistent after each pack lands.

---

### G-CONT-STRESS — Continuous and original-algo stress corpora

| | |
| --- | --- |
| **Problem model** | Same as `G-CONT-EXACT` / `G-CONT-PREP`, but **fixture design** as the product |
| **Intended surface** | Condor-owned polygon (and optional multi-view) fixture packs under `fixtures/` + capture pipeline |
| **In scope (proposed families)** | |
| | `macro-boulder-open` — few huge obstacles, long free space (TFS thesis) |
| | `u-trap-arena` — deep local minima for bottom-up search |
| | `pillar-forest` — dense vertex fields (expected VG/TFS pain) |
| | `repeated-query-static` — one build, many S–G pairs (SPM lane) |
| **Out of scope** | Redistributing third-party maps without license/provenance; mixing navmesh and raw polygons in one pack without adapters |
| **Evidence bar** | Packs discriminate algorithms (not all ties); path-cost consistency vs VG where exact |
| **Status** | `proposed` |
| **Sign-off** | `approved` (2026-07-09) — Condor-owned families + provenance line; family list as written |
| **Roadmap action** | Wave A companion to `G-BENCH`; required before declaring TFS wins/losses |

---

### G-CONT-ORIG — Original continuous algorithm program

| | |
| --- | --- |
| **Problem model** | Exact continuous polygonal; research-derived solvers on `PolygonPathfinder` |
| **Intended surface** | Stay on `PolygonPathfinder` (no new trait unless sign-off revises this) |
| **In scope (landed)** | `TopologicalFractureSearch` (TFS) |
| **In scope (proposed)** | TFS engineering loop driven by stress metrics; optional `SilhouetteDiffractionAStar` (SDA*) from `docs/exp-algo.md` |
| **Out of scope (for now)** | BIHR / harmonic boundary methods until continuous substrate + packs are mature |
| **Evidence bar** | On `G-CONT-STRESS` packs: cost match vs VG where claimed exact; nodes/time/memory proxy recorded; keep/revert logged |
| **Status** | `partial` (TFS landed; stress wall-clock portfolio published — keep algorithm, no eng packet) |
| **Sign-off** | `approved` (2026-07-09) — measure TFS on stress packs before any new original (SDA*/BIHR) |
| **Roadmap action** | See `docs/tfs-engineering-baseline-keep-v0.md`: keep TFS; VG default; no SDA*/BIHR until reopen conditions |

Known baseline fact to preserve honesty:

- On `polygon-scene-pack-v0-alpha` (6 starter scenes), VisibilityGraph is faster
  on 6/6 scenarios with matching path costs. That **does not** falsify TFS’s
  macro-obstacle thesis; it shows the current pack is not discriminating.

---

### G-LAB-V2 — Condor Lab inspection

| | |
| --- | --- |
| **Problem model** | Human inspection of catalogs, traces, paths, and diffs |
| **Intended surface** | `condor_lab` / `condor-lab` binary (extend existing TUI) |
| **In scope (landed)** | Read-only catalog browsing (scorecard, tracker, atlas, portfolio) |
| **In scope (proposed)** | Trace playback; benchmark diff; path/corridor views; regenerate-evidence commands |
| **Out of scope (for now)** | WASM/graphical lab before terminal workflow proves the data model |
| **Evidence bar** | Lab can show a Wave A pack result and a pairwise diff without editing artifacts by hand |
| **Status** | `partial` |
| **Sign-off** | `deferred` (2026-07-09) — not Wave C this cycle; small Lab tweaks only if Wave A needs them |
| **Roadmap action** | Revisit after prep-grid or when demos need trace playback |

---

### G-STEER — Local avoidance (adjacent layer)

| | |
| --- | --- |
| **Problem model** | Multi-agent local velocity adjustment (ORCA/RVO); not global pathfinding |
| **Intended surface** | **Not yet defined** — must not be stuffed into `Pathfinder` or MAPF CBS |
| **In scope** | Deferred research only |
| **Out of scope** | Implementation until MAPF or game integration demands it |
| **Status** | `deferred` |
| **Sign-off** | `deferred` |
| **Roadmap action** | Do not implement in this roadmap wave |

---

## 4. Execution waves (after sign-off)

Waves are **ordered delivery**, not parallel chaos. Start a wave only when its
required groups are `approved`.

### Wave A — Measure first (Benchmark Authority + stress)

**Status (2026-07-10):** continuous stress, any-angle, and story packs are **Covered**
with wall-clock Criterion where claimed; SPM and prepared-grid remain CaptureOnly.
Next work is tracked under **§4 Next recommended packets**, not another Wave A
synthetic-seed pass.

**Requires sign-off:** `G-BENCH`, `G-CONT-STRESS`, and preferably `G-CONT-PREP`

| Packet theme | Group | Outcome |
| --- | --- | --- |
| Scenario-pack / report expectations doc | `G-BENCH` | Next-wave schema honesty |
| Continuous stress packs | `G-CONT-STRESS` | **Landed** — `fixtures/polygon_scene_stress_pack_v0.toml` |
| VG vs TFS portfolio on stress packs | `G-BENCH` + `G-CONT-EXACT` | Path-cost + wall-clock portfolio; TFS keep note landed |
| Promote ContinuousShortestPathMap evidence | `G-CONT-PREP` | Capture + stress multi-goal; Criterion still deferred |
| Promote prepared-grid / HPA* evidence | `G-PREP-GRID` | Multi-query lab + S4 scale landed; **no acceleration claim** |
| Optional: atlas-scale grid portfolio (A*/JPS/HPA*) | `G-BENCH` + `G-GRID` + `G-PREP-GRID` | Still deferred |

**Do not** open new original algorithms or MAPF CBS mid-wave without a new
sign-off.

### Wave B — Original continuous proof

**Status (2026-07-09):** diagnostics landed; engineering **baseline keep**
(see `docs/tfs-engineering-baseline-keep-v0.md`).

**Requires sign-off:** `G-CONT-ORIG` (and Wave A packs available)

| Packet theme | Group | Outcome |
| --- | --- | --- |
| TFS metric surface (fractures, anchors, memory proxy) | `G-CONT-ORIG` | Keep/revert knobs |
| TFS engineering keep/revert cycles | `G-CONT-ORIG` | Only changes that win on stress families |
| Optional SDA* only if packs show an open niche | `G-CONT-ORIG` | Second original, still on `PolygonPathfinder` |
| Scorecard family: “where Condor originals win” | `G-BENCH` | Public honesty |

### Wave C — One major capability (pick after Wave A)

**Chosen (2026-07-09):** **C1 Prepared-grid acceleration** (`G-PREP-GRID`).

**Status (2026-07-09):** **subgoal-graph foundation landed**
(`SubgoalGraphBuilder` / `PreparedSubgoalGraph`, capture lane, no acceleration claim).

| Option | Sign-off group | This cycle |
| --- | --- | --- |
| **C1 Prepared-grid acceleration** | `G-PREP-GRID` | **Landed foundation** — subgoal-graph on `PreprocessedGridBuilder` |
| **C2 MAPF CBS** | `G-MAPF` | Deferred |
| **C3 Lab v2** | `G-LAB-V2` | Deferred |

### Explicit non-goals for this roadmap cycle

- Hosted leaderboards or submission services
- TRA* waypoint policy leaf chains
- BIHR / exotic continuous methods before stress packs exist
- ORCA/local steering as part of shortest-path APIs
- Claiming upstream Moving AI / Iron Harvest parity without Condor-owned subsets
  and provenance

### Next recommended packets (post-S4 selection, 2026-07-10)

**Context:** Wave A wall-clock Covered rows and story multi-query / S4 prep-scale
captures are landed. HPA\* is **cost-correct** with full-run entrances but still
**no acceleration claim** at lab/S4 sizes (query stitch ≫ online A\*; further HPA
micro-engineering is low ROI). Tavily mini-research + Condor inventory selected
**new problem models / pack-backed upgrades** instead of more HPA polish.

**Implement in order A → B → C** unless a session explicitly re-ranks. Track
status here when packets land.

| Pri | Packet | Group(s) | Intended surface / outcome | Status |
| ---: | --- | --- | --- | --- |
| **A** | **Flow-field foundation** | new crowd/same-goal lane (not MAPF); capture under `G-BENCH` | `FlowFieldBuilder` / prepared cost + integration + direction field; build once per goal; N agents sample cells vs N×A\* capture; candid small-N honesty | **landed** (`docs/flow-field-foundation-v0.md`, `flow-field-story-v0.json`) |
| **B** | **JPS+ (4-way)** | `G-GRID` + optional light prep under `G-PREP-GRID` | Precomputed jump-length tables on existing 4-way JPS; open-field story packs as primary discrimination; A\*-matched costs | **landed** (`docs/jps-plus-v0.md`, `jps-plus-story-v0.json`) |
| **C** | **Replan story pack v0** | `G-DYN-GRID` + `G-BENCH` | Discriminating corpus (local-block vs large-rewrite/tiny); restart A\* baseline capture; D\* Lite expansion win deferred (LPA\* thrash on open lab maps) | **landed corpus** (`docs/replan-story-pack-v0.md`); incremental D\* win still open |
| **D** | Hierarchical or 8-way subgoal | `G-PREP-GRID` | Only after A/B show a clear win pattern, or as explicit Wave C depth | **optional later** |

**Suggested session order**

```text
1. Flow-field foundation + capture report
2. JPS+ on open-field-96/128 (reuse story fixtures)
3. Replan story pack + capture gates for D* Lite / Field D*
```

#### Deferred / do-not-stumble decisions (2026-07-10)

Recorded so agents do not re-open these by inertia:

| Decision | Why parked |
| --- | --- |
| **Deep HPA\* engineering** (sparser “exact” entrances, more multi-query micro-opts) | S4 open-field-128×32 + warehouse-128×96×64: costs match A\*, total still ≫ online A\*; break-even needs ~parity query **and** thousands of queries or much larger maps. Full-run entrances bought correctness; sparse sampling broke it. |
| **LPA\*/D\* Lite open-map incremental replan** | Story pack C landed with restart-A\* baseline; LPA\* thrashs (iteration cap) on open lab maps with obstacles even on cold init. Fix under `G-DYN-GRID` before claiming expansion wins vs restart A\*. |
| **More 128-scale prep multi-query maps alone** | Already enough to admit **correctness-first foundation**; acceleration claim needs a different scale or a different algo (JPS+ / flow / CPD). |
| **Compressed Path Databases (CPD)** | GPPC-class query wins exist, but APSP preprocess + memory dominate; keep as research bookmark under `G-PREP-GRID`, not next implement. |
| **MAPF / CBS** | `G-MAPF` deferred this cycle; user sessions may also explicitly exclude MAPF. Foundation only. |
| **ORCA / local steering** | `G-STEER` deferred; not part of shortest-path APIs. |
| **TFS micro-engineering / SDA\* / BIHR** | Wave B keep note: default continuous solver stays VG; TFS niche is pillar-forest latency only. See `docs/tfs-engineering-baseline-keep-v0.md`. |
| **TRA\* waypoint policy leaves** | Exhausted micro-descendant mode. |
| **Lab v2 / hosted leaderboards** | `G-LAB-V2` deferred; non-goal. |
| **Near-optimal HPA\* (drop exact cost identity)** | Only reopen with an explicit product decision + pack; Condor v0 HPA\* is exact vs unit-cost 4-way A\*. |

**Selection sources (non-binding research):** Tavily mini-researches 2026-07-10 on
JPS+/JPS-W, flow fields, CPD, subgoal graphs, replan discrimination, and library
gaps; Condor S4 multi-query artifacts; `docs/suggestions_2.md` (flow fields).

## 5. Sign-off checklist (session 2026-07-09)

```text
[x] G-BENCH        Benchmark Authority            approved 2026-07-09  (Wave A)
[x] G-CONT-STRESS  Continuous stress corpora      approved 2026-07-09  (Wave A)
[x] G-CONT-PREP    Repeated-query polygonal       approved 2026-07-09  (Wave A)
[x] G-CONT-EXACT   Exact polygonal surface home   approved 2026-07-09
[x] G-CONT-ORIG    Original continuous program    approved 2026-07-09  (Wave B)
[x] G-PREP-GRID    Prepared-grid acceleration     approved 2026-07-09  (Wave C default)
[ ] G-MAPF         MAPF CBS lane                  deferred this cycle
[ ] G-LAB-V2       Condor Lab inspection          deferred this cycle
[ ] G-DYN-GRID     Replanning Criterion promotion deferred this cycle
[ ] G-DYN-NAV      Dynamic navmesh extensions     deferred
[ ] G-STEER        Local avoidance                deferred
```

**Session decisions (plain language):**

- Goal: prove solvers honestly (measurement first).
- TFS: measure fairly on stress packs before new originals.
- After measurement: faster static grid queries (prepared-grid / subgoal), not MAPF or Lab v2.

Landed baselines (no re-approval needed unless scope changes):

- `G-GRID`, `G-ANY-ANGLE`, `G-NAVMESH` (maintenance only)

## 6. First implementation session (now unblocked)

1. ~~Sign off Wave A / B / C defaults~~ done 2026-07-09.
2. Emit bounded specs only for **Wave A**: stress packs + portfolio capture +
   SPM/prepared-grid evidence promotion (`G-BENCH`, `G-CONT-STRESS`, `G-CONT-PREP`).
3. Do **not** open MAPF CBS, Lab v2, subgoal-graph, or SDA* until their wave.
4. Keep `loops/` and `specs/` packets citing group ids (`G-BENCH`, …).

## 7. Relation to earlier plans

| Document | Role vs this roadmap |
| --- | --- |
| `docs/grand-plan-v0.md` | Historical first post-adapter wave (landed) |
| `docs/grand-plan-v1.md` | Historical any-angle / Field D* / TRA* leaf chain |
| `docs/grand-plan-v2.md` | Immediate position after foundations; this file expands it |
| `docs/suggestions_1.md` / `suggestions_2.md` | Product ideas; not binding without group sign-off |
| `docs/exp-algo.md` | TFS / SDA* / BIHR research intake for `G-CONT-ORIG` |
| `docs/continuous-competitor-portfolio-v0.md` | Continuous comparator staging for `G-CONT-*` |
| `docs/community-benchmark-derived-research-v0.md` | Stress-family design notes for `G-BENCH` / corpus |

When this roadmap and an older grand-plan delta disagree, **this file wins**
for “what we build next,” provided the sign-off board is kept current.
