# Synthetic Story Corpus Waves v0

How Condor gets **enough tests to tell a stronger algorithm story** using
mostly **free synthetic maps** (generators + subagent authoring), without
pretending we have publication-scale Moving AI parity.

Companion docs:

- `docs/ROADMAP.md` — signed surface groups and product waves
- `docs/map-corpus-v0.md` — tier taxonomy and provenance rules
- `docs/community-benchmark-derived-research-v0.md` — Moving AI / Iron Harvest inspiration

## 1. Goal

Move from:

> “these packs prove the code works and order a few solvers”

to:

> “for each major algorithm family, we can point at **named map families** that
> show its strength, weakness, and break condition.”

That is a **story corpus**, not a raw map dump.

## 2. Operating principles

### 2.1 Synthetic-first (cheap)

| Prefer | Avoid (for this program) |
| --- | --- |
| Deterministic generators + seeds in TOML | Huge vendored third-party map dumps |
| Condor-owned families with one-line inspiration | Claiming official Moving AI / Iron Harvest parity |
| Many **queries per map** (buckets) | One showcase S–G pair forever |
| Subagents to draft families, params, witnesses | Hand-crafting every cell |
| Expand existing harness packs | New report schemas unless forced |

Existing grid generators already in harness (extend, don’t reinvent):

- `density-scatter`
- `rooms-and-corridors`
- `warehouse-aisles`
- `gap-wall`
- `comb-teeth`
- (plus open-field / atlas loaders)

### 2.2 Story contract (every family must declare)

Each family row needs **candid intention**, not marketing:

| Field | Meaning |
| --- | --- |
| `story_id` | Stable id, e.g. `grid-jps-open-symmetry` |
| `thesis` | What we hope to show |
| `primary_algos` | Who should look good / be stressed |
| `counter_algos` | Who may look worse (or equal) |
| `fail_if` | When the family is *not* informative |
| `size_class` | `toy` / `lab` / `stress` / `scale` |
| `query_policy` | single / multi-bucket / fixed-source multi-goal |
| `provenance` | `condor-authored` \| `condor-inspired-mai` \| … |
| `success_metric` | nodes, time slope, path cost, prep+query, … |

If a family cannot fill that table honestly, do not ship it as “story.”

### 2.3 Size classes (so we stop guessing)

| Class | Typical grid | Polygon world | Role |
| --- | ---: | ---: | --- |
| `toy` | ≤ 32×32 | ≤ 20×20 | Correctness, CI smoke |
| `lab` | 64–128 | 30–80 | Default ranking today |
| `stress` | 128–256 | 80–200, more obstacles | Discriminate algos |
| `scale` | 256–512 (+ later larger) | 200+ / many verts | Prep wins, real latency |

**Current gap:** most packs are `toy`–`lab`. Story depth needs **stress** with multi-query, and selective **scale** for prepared-grid and JPS/HPA.

### 2.4 Subagent factory pattern (cheap labor)

Use subagents as a **map factory**, not as unsupervised truth:

```text
Wave charter (human / ROADMAP)
  → Subagent A: draft family TOML params + story contract table
  → Subagent B: implement/extend generator if missing
  → Subagent C: generate multi-query scenario sets + oracle checks
  → Orchestrator: run solvers, reject maps that don't discriminate
  → Keep only families with signal (scorecard + short family note)
```

Rules for free subagent work:

1. **Never** invent optimal costs by hand when VG/A* can freeze witnesses.
2. **Reject** maps where all target algos tie within noise.
3. Cap fixture count per family for CI (`lab` always; `stress` optional nightly).
4. Prefer **regenerate-from-seed** over huge checked-in grids when possible.

## 3. Story matrix (what we want to explain)

Rows = map families. Columns = algorithm intentions.

| Story family | BFS | A* | JPS | RSR | Dijkstra | Theta/Anya | HPA/Subgoal | VG | TFS | TRA*/Poly | Replan | MAPF |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Open uniform | base | good | **best** | weak | n/a | shorter | prep helps | n/a | n/a | n/a | n/a | n/a |
| Rooms / doors | base | good | ok | **strong** | n/a | ok | prep helps | n/a | n/a | n/a | n/a | n/a |
| Warehouse aisles | base | good | ok | ok | n/a | ok | **prep** | n/a | n/a | n/a | n/a | n/a |
| Maze / long corridors | base | ok | ok | weak | n/a | ok | mixed | n/a | n/a | n/a | n/a | n/a |
| Comb / heuristic traps | base | **stressed** | stressed | weak | n/a | stressed | mixed | n/a | n/a | n/a | n/a | n/a |
| Weighted terrain | n/a | ok | n/a | n/a | **base** | n/a | later | n/a | n/a | n/a | n/a | n/a |
| Macro boulder poly | n/a | n/a | n/a | n/a | n/a | n/a | n/a | exact | **thesis** | n/a | n/a | n/a |
| Pillar forest poly | n/a | n/a | n/a | n/a | n/a | n/a | n/a | heavy | **anti** | n/a | n/a | n/a |
| U-trap poly | n/a | n/a | n/a | n/a | n/a | n/a | n/a | exact | thesis | n/a | n/a | n/a |
| Repeated-query poly | n/a | n/a | n/a | n/a | n/a | n/a | n/a | 1-shot | 1-shot | n/a | n/a | SPM |
| Navmesh corridors | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | **home** | n/a | n/a |
| Dynamic obstacles | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | later | dyn | **home** | n/a |
| Multi-agent | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | **home** |

**Candid note:** cells marked **best/strong/thesis** are *intentions*. Families ship only if measurements support the story or we rewrite the thesis.

## 4. Wave plan

Waves below are **corpus waves** (orthogonal to ROADMAP A/B/C solver waves).
They can run after current mainline or interleaved with Criterion promotion.

---

### Corpus Wave S0 — Story scaffolding (1–2 days)

**Status:** **landed (seed catalog)** — `docs/story-family-contract.md`,
`docs/generator-inventory-v0.md`, `StoryFamilyCatalog` with legacy-seed rows.

**Intent:** make “story packs” a first-class concept without flooding CI.

| Deliverable | Candid intention |
| --- | --- |
| `docs/story-family-contract.md` (or section below) | Freeze the story table schema |
| Scorecard/tracker optional `story_id` / family tags | Humans find “why this pack exists” |
| CI policy: `lab` always, `stress` feature or nightly | Cost control |
| Generator inventory doc | List params for each `GeneratorKind` |

**Success:** every new pack PR must fill the story contract; no more orphan scenarios.

**Not in S0:** hundreds of maps.

---

### Corpus Wave S1 — Grid story lab packs (multi-query) ★ highest ROI

**Status:** **complete (lab bar)** — `story-grid-lab-pack-v0-alpha` (120 lab + 8 stress
open-field-128), six lab families + stress-nightly dual size,
`docs/story-when-which-grid-algo-v0.md`. Open-field gate is A\* vs BFS (candid JPS rewrite).
Specs: `specs/011-story-grid-lab-v0/`.

**Intent:** stop one-query-per-map ranking noise; make grid algos comparable by family.

Build **Condor-owned** packs (extend generators + new seeds), size class `lab`→`stress`:

| Pack / family | Size class | Queries | Primary story | Counter story | Generator basis |
| --- | --- | ---: | --- | --- | --- |
| `story-open-field-v0` | lab + stress | 16–64 bucketed | A* expands less than BFS on open (JPS 4-way not assumed) | BFS baseline | open-field |
| `story-rooms-doors-v0` | lab + stress | 16–64 | RSR / hierarchical shine on rooms | JPS less dominant | rooms-and-corridors sweeps (room size, gap width) |
| `story-warehouse-v0` | lab + stress | 16–64 | long aisles; prep + A* baseline | random density not similar | warehouse-aisles spacing sweeps |
| `story-maze-v0` | lab | 16–32 | long forced paths; expansion cost | open-map methods don’t help | new maze generator or rooms with high partition |
| `story-comb-traps-v0` | lab | 8–16 | A* heuristic traps / dead ends | “all algos look equal on open” | comb-teeth + variants |
| `story-choke-v0` | lab | 8–16 | single gap forces corridor | any-angle later on same shape | gap-wall |

**Candid intentions (grid S1):**

1. **Not** “JPS always wins.” → “On Condor 4-way open lab, **A\* expands less than BFS**; JPS 4-way is **not** assumed to dominate A\*.”
2. **Not** “A* is obsolete.” → “A* is the honest baseline on all families.”
3. **Reject** maps where A*/JPS/BFS all visit almost the same nodes (shared gate: ≥50% queries, ≥15% relative).
4. Prefer **difficulty buckets** (short / medium / long path or high expansion) over random S–G only.
5. **Rooms:** RSR cost-correct vs A\* **and** RSR expands less than A\* on the lab multi-query set.

**Harness work:**

- Scenario pack schema: multiple queries per map **or** many scenarios sharing generator params
- Portfolio reports per family (already have pairwise tools)
- Optional: node-expansion as first-class metric in story summaries (time later)

**Subagent split:**

| Agent | Job |
| --- | --- |
| G1 | Param grids for rooms/warehouse/open (seed tables) |
| G2 | Multi-query sampling policy (reachable + bucket by A* expansions) |
| G3 | Discrimination gate: keep family only if top-2 algos differ ≥ threshold |

**Success metrics for S1:**

- ≥ 4 grid story families with multi-query
- Written one-pager: “when JPS vs A* vs RSR on Condor lab”
- CI stays under agreed time budget

---

### Corpus Wave S2 — Weighted + any-angle story (fill weak lanes)

**Status:** **complete (lab bar)** — `story-weighted-lab-pack-v0-alpha` + any-angle 64² families
in `any_angle_benchmark_pack_v0.toml`. See `docs/story-weighted-any-angle-lab-v0.md`
(spec: `specs/012-story-weighted-any-angle-v0/`).

**Intent:** stop explaining Dijkstra/Anya with toys only.

| Pack | Size | Queries | Candid intention |
| --- | --- | ---: | --- |
| `story-weighted-bands-v0` | 32–96 | 16–32 | Dijkstra necessary; A* still ok; BFS wrong model |
| `story-weighted-traps-v0` | 24–64 | 8–16 | Cheap-looking long paths vs short expensive |
| `story-any-angle-open-v0` | 64–128 | 16–32 | Theta/Anya shorter than 4-way A* by measurable % |
| `story-any-angle-diagonal-walls-v0` | 64–128 | 8–16 | LOS checks matter; corner-cutting policy visible |

**Candid note:** if any-angle pack still only 10×10, **do not** claim literature-style 8–13% gains.

**Success:** any-angle and weighted leave “toy-only” scorecard language.

---

### Corpus Wave S3 — Continuous / original-algo story depth

**Status:** **complete (lab bar)** — stress pack expanded to 17 scenes with denser
pillar anti-thesis, macro/slalom/repeated-query growth, and
`docs/story-continuous-tfs-v0.md` (spec: `specs/013-story-continuous-depth-v0/`).

**Intent:** make VG vs TFS (and SPM) explainable beyond smoke.

| Pack | Size | Scenes / queries | Candid intention |
| --- | --- | --- | --- |
| `poly-macro-boulder-v1` | stress | 8–16 maps × multi S–G | TFS thesis: few huge obstacles, long free space |
| `poly-u-trap-v1` | stress | 8–16 | Bottom-up empty-space pain vs fracture |
| `poly-pillar-forest-v1` | stress | 8–16 | **Anti-TFS / heavy VG**: many verts; honesty if TFS loses |
| `poly-slalom-v1` | lab–stress | 8–12 | Ordered detours; exact cost stability |
| `poly-repeated-query-v1` | lab–stress | 1 map × 32–128 goals | SPM preprocess wins on query batch; VG/TFS one-shot lose on total time |

**Generator approach (synthetic free):**

- Subagents emit obstacle layouts as TOML vertices
- Freeze `expected_cost` / `witness_path` via VisibilityGraph offline
- Scale obstacle count and world bounds systematically (parameter sweeps)

**Candid intentions:**

1. Stress pack **must** include an **anti-thesis** family (pillar forest), or TFS story is propaganda.
2. Seeded Criterion slopes stay non-authoritative until wall-clock capture.
3. Prefer path-cost identity + expansion/`inspect` first; latency second.

**Success:** a short public note “Where Condor TFS helps / hurts on synthetic continuous families.”

---

### Corpus Wave S4 — Prepared-grid scale story (HPA* / subgoal)

**Intent:** justify preprocess or admit “foundation only.”

| Pack | Size | Queries | Candid intention | Status (2026-07) |
| --- | --- | ---: | --- | --- |
| `prep-many-query-warehouse-v0` | stress–scale (128–256) | 64–256 | Build once, many queries: HPA/subgoal total time vs online A* | **Landed probe:** `fixtures/prep_grid_scale_pack_v0.toml` warehouse-128×96 × 64; multi-query stress capture |
| `prep-open-field-v0` | stress–scale | 64–256 | Prep overhead vs benefit in open maps | **Landed probe:** story open-field-128 × 32 in multi-query stress capture |
| `prep-rooms-v0` | stress | 64–128 | Hierarchical abstractions match structure | Open (optional; warehouse/open already enough for “no claim”) |

**Candid intentions:**

1. **No speed claim** until this wave’s packs exist and show win.
2. Measure **build_ns + sum(query_ns)** vs **sum(online A\*)**.
3. If no win by 256 with 128 queries, keep scorecard “correctness-first foundation.”

**Candid S4 standing (measured, single-shot release capture):**

- Costs: static / HPA\* (full-run entrances) / subgoal match online A\* on lab + stress maps.
- Open-field-128 × 32 and warehouse-128×96 × 64: HPA\* total ≫ online A\* (query stitch dominates; larger cluster sizes 16/32 worse).
- Subgoal near-parity / slight single-shot under online on warehouse 64q — **not** promoted as an acceleration claim (no Criterion multi-sample).
- **Admit foundation-only for now:** do not claim prepared-grid acceleration on scorecard.

Artifacts: `static-prepared-grid-story-multi-query-v0.json`,
`static-prepared-grid-story-multi-query-stress-v0.json`.

**Subagent role:** generate large deterministic grids via seeds (not hand maps); may stream regenerate in bench rather than commit megabyte TOMLs.

---

### Corpus Wave S5 — Navmesh / replan / MAPF story (later)

Only after S1–S3 are producing signal. Keep candid and small:

| Pack | Intention |
| --- | --- |
| `navmesh-corridor-fan-v0` | TRA*/Polyanya/Channel tradeoffs on longer corridors |
| `replan-local-block-v0` | D* Lite / Field D* fewer expansions than full restart |
| `mapf-corridor-swap-v0` | Conflicts force cooperation (CBS later); starter alone cannot tell this story |

**Candid note:** MAPF story **requires** a real solver wave (CBS). Maps alone do not.

---

## 5. Prepared packs — full candidate roster (intentions)

Use this as the backlog for subagents. Priority = wave order.

### Grid

| Candidate pack id | Wave | Thesis (candid) | Best-fit algos | Fail / weak |
| --- | --- | --- | --- | --- |
| `story-open-field-v0` | S1 | Symmetry → jump points | JPS, BiBFS | RSR, dense maze methods |
| `story-rooms-doors-v0` | S1 | Local minima at doors | A*, RSR, HPA | Naive BFS cost |
| `story-warehouse-v0` | S1 | Long aisles, periodic structure | A*, prep consumers | Random-field assumptions |
| `story-maze-v0` | S1 | Forced long paths | A*, BiBFS | “open space” optimizers |
| `story-comb-traps-v0` | S1 | Heuristic traps / dead ends | Exposes A* expansion | Looks random if too small |
| `story-choke-v0` | S1 | Single bottleneck | All expand until gap found | Multi-gap cities |
| `story-islands-v0` | S1 optional | Reachability early-out | Island index + A* | Always-connected packs |
| `story-density-sweep-v0` | S1 | Density as continuous parameter | Cross-algo ranking shifts | Single density only |
| `story-weighted-bands-v0` | S2 | Cost ≠ hop count | Dijkstra, weighted A* | BFS, JPS (uniform) |
| `story-weighted-traps-v0` | S2 | Cheap long vs expensive short | Weighted A* | Uniform solvers |
| `story-any-angle-open-v0` | S2 | Geometric shortcuts | Theta*, Anya | 4-way grid paths |
| `story-any-angle-walls-v0` | S2 | LOS / corner rules | Anya | Lazy methods if wrong LOS |

### Continuous

| Candidate pack id | Wave | Thesis (candid) | Best-fit | Fail / weak |
| --- | --- | --- | --- | --- |
| `poly-macro-boulder-v1` | S3 | Macro obstacles, free space | TFS (hoped) | Dense verts |
| `poly-u-trap-v1` | S3 | Local minimum rubber-band | TFS vs VG | Tiny maps |
| `poly-pillar-forest-v1` | S3 | **Anti-TFS honesty** | VG may win | Claiming TFS always better |
| `poly-slalom-v1` | S3 | Ordered detours | Both exact | Non-exact methods |
| `poly-repeated-query-v1` | S3 | Preprocess amortizes | SPM | One-shot VG/TFS total time |
| `poly-dynamic-patch-v1` | S5 later | Local obstacle insert | Future continuous replan | Current static TFS |

### Prepared grid

| Candidate pack id | Wave | Thesis (candid) | Best-fit | Fail |
| --- | --- | --- | --- | --- |
| `prep-many-query-warehouse-v0` | S4 | Amortize prep | HPA*, subgoal | Online A* many queries |
| `prep-open-field-v0` | S4 | Prep may not pay | Online JPS/A* | Overclaiming subgoal |
| `prep-rooms-v0` | S4 | Abstraction matches structure | HPA* | Bad cluster size |

### Deferred story packs

| Pack | Why deferred |
| --- | --- |
| Full Moving AI city subsets | License + size + octile honesty work |
| Iron Harvest multi-rep co-feasible | License / redistribution |
| True MAPF warehouse | Needs CBS wave |
| Learning / ML heuristics | Explicitly out of ROADMAP |

## 6. Wave readiness checklist (per pack)

Before marking a pack “story-ready”:

- [ ] Story contract filled (thesis, primary, counter, fail_if)
- [ ] Size class declared (`lab` / `stress` / `scale`)
- [ ] ≥ N queries with documented sampling (N≥8 lab, N≥16 stress)
- [ ] Oracle / cost consistency for exact lanes
- [ ] Discrimination gate passed (not all algos tied)
- [ ] CI or nightly placement decided
- [ ] Scorecard/tracker row or family note
- [ ] One paragraph in a story summary doc

## 7. Suggested execution order (next 4 sessions)

1. **S0** story contract + CI policy (small PR)
2. **S1** open-field + rooms + warehouse multi-query lab packs (subagent factory)
3. **S1** comb + choke + discrimination gate
4. **S3** poly pillar-forest + macro expansion (while grid S1 runs) — continuous story honesty
5. **Criterion promotion** on continuous-stress (ROADMAP) once poly S3 lab is stable
6. **S4** only after prepared-grid has multi-query stress packs

## 8. Candid risks

| Risk | Mitigation |
| --- | --- |
| Synthetic maps don’t match games | Keep “Condor lab story” language; optional later Moving AI subset |
| Subagents spam similar maps | Discrimination gate + seed diversity requirements |
| CI timeout | lab in PR, stress nightly |
| Overfitting to favorite algo | Mandatory anti-thesis families (e.g. pillar forest for TFS) |
| Generator bugs = fake rankings | Oracle + cross-algo cost identity where required |
| Scale packs too heavy for laptops | Cap scale; document machine class for stress/scale |

## 9. Success picture (what “stronger story” looks like)

You can open the README or Lab and say:

1. **On open lab fields**, A\* reduces expansions vs BFS (table + pack link); JPS 4-way is not assumed.
2. **On rooms**, RSR stays cost-correct and often expands less than A\*.
3. **On weighted bands**, Dijkstra/A* disagree with hop-count BFS.
4. **On any-angle open**, Anya/Theta shorten paths vs 4-way grid.
5. **On macro polygons**, TFS matches VG cost; expansions favor X/Y.
6. **On pillar forests**, TFS does **not** win (honesty).
7. **On many-query warehouses**, prep pays / doesn’t pay (measured).

Until S1–S4 exist, keep saying: **“correctness + small lab ranking, not publication-scale characterization.”**

## 10. Relation to solver ROADMAP waves

| Solver ROADMAP | Corpus wave that feeds it |
| --- | --- |
| Benchmark Authority / Criterion | S1 timing on lab; S3 continuous wall-clock |
| TFS / G-CONT-ORIG | S3 anti-thesis + macro |
| Subgoal / HPA G-PREP-GRID | S4 many-query scale |
| MAPF | S5 after CBS exists |
| Lab v2 | Browse story families + diffs |

Corpus waves can proceed **even if** solver micro-leaves stay parked — maps create the signal that justifies the next solver packet.
