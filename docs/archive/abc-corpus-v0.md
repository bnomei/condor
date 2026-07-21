# A/B/C Discriminating Corpus v0

Corpus contracts for ROADMAP post-S4 packets **A** (flow fields), **B** (JPS+),
and **C** (replan story). Packs are **separate** from `story-grid-lab-pack-v0`
so story wall-clock Covered (152) stays stable.

## Honesty rules

1. Every packet has a **thesis** family and at least one **anti-thesis** family.
2. Capture reports record baselines (online A\*, plain JPS, restart A\*) beside the
   new surface — no automatic acceleration claim without a measured win.
3. Prefer Condor generators (`open-field`, `warehouse-aisles`,
   `rooms-and-corridors`) with fixed seeds over hand megabyte maps.

## Packet A — Flow field (`flow-field-story-pack-v0-alpha`)

| Family | Role | Layout | Agents N | Goal |
| --- | --- | --- | ---: | --- |
| `flow-open` | Thesis: many agents, one goal | open 64×64 / 96×96 | 1, 10, 32 | shared |
| `flow-warehouse` | Thesis: structured aisles | warehouse 96×64 | 1, 10, 32 | shared |
| `flow-rooms` | Thesis: rooms/doors | rooms 84×60 | 1, 10, 32 | shared |
| `flow-open` N=1 rows | Anti-thesis: single agent | same | 1 | — |

**Measure:** one field build + N greedy samples vs N× online A\* (same starts→goal).  
**Not claimed:** multi-agent collision avoidance (not MAPF); greedy flow path
length need not equal A\*.

Fixture: `fixtures/flow_field_story_pack_v0.toml`  
Capture: `cargo run --example capture_flow_field_report`

## Packet B — JPS+ (`jps-plus-story-pack-v0-alpha`)

| Family / map | Role | Queries |
| --- | --- | ---: |
| open-field-96 | Thesis (long jumps) | ≥16 |
| open-field-128 | Thesis stress | ≥16 |
| warehouse-96x64 | Structured | ≥8 |
| maze-rooms-96x64 | Anti-thesis (short jumps) | ≥8 |

**Measure:** path cost match A\* and online JPS; expansions/time vs both.  
Fixture: `fixtures/jps_plus_story_pack_v0.toml`  
Capture: `cargo run --example capture_jps_plus_report`

## Packet C — Replan story (`replan-story-pack-v0-alpha`)

| Family | Role | Scale (v0) | Change |
| --- | --- | --- | --- |
| `replan-local-block` | Thesis | 64–128 open | **off-path** single cell (path unchanged) |
| `replan-local-onpath` | Thesis stress | 64–96 open | on-path single cell (cost match) |
| `replan-corridor-door` | Thesis | 64×64 | close one door; alternate gap remains |
| `replan-large-rewrite` | Anti-thesis | 48×48 | ≥15% cells over batches |
| `replan-tiny` | Anti-thesis | 32×32 | local block (cheap restart) |

**Measure:** incremental D\* Lite vs **restart A\*** — **costs always match**.
Expansion win gated on off-path `replan-local-block` (≥50% of those repairs:
D\* visited ≤50% of restart A\*). On-path open-field may expand more than A\*.

Fixture: `fixtures/replan_story_pack_v0.toml`  
Capture: `cargo run --example capture_replan_story_report`

## Out of scope for these packs

- MAPF / CBS, ORCA, CPD, 8-way JPS rewrite, hierarchical subgoal (ROADMAP D)
- Merging into story-grid-lab Criterion Covered row
