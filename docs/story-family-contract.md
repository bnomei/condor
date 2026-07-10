# Story Family Contract v0

Corpus wave **S0**. Every story map family that claims to explain algorithm
strength or weakness must fill this contract. Orphan scenarios without a story
row are allowed only as `legacy-seed` until upgraded.

See also: `docs/synthetic-story-corpus-waves-v0.md`,
`docs/generator-inventory-v0.md`, `condor::story_family_catalog`.

## Schema

| Field | Type | Meaning |
| --- | --- | --- |
| `story_id` | string | Stable id, e.g. `grid-open-field-lab` |
| `thesis` | string | What we hope measurements show |
| `primary_algos` | comma-separated string | Algos expected to look strong or be the subject |
| `counter_algos` | comma-separated string | Algos expected weaker or different model |
| `fail_if` | string | When the family is uninformative (drop or retune) |
| `size_class` | enum | `toy` \| `lab` \| `stress` \| `scale` |
| `query_policy` | enum | `single` \| `multi-bucket` \| `fixed-source-multi-goal` |
| `provenance` | enum | `condor-authored` \| `condor-inspired-mai` \| `condor-inspired-ih` \| `legacy-seed` |
| `success_metric` | string | e.g. `visited_nodes`, `path_cost`, `inspect.fractures` |
| `pack_path` | string | Fixture or pack loader path |
| `ci_policy` | enum | `lab` \| `stress-nightly` |
| `status` | enum | `seed` \| `active` \| `blocked` \| `retired` |
| `doc_path` | optional string | Pointer to human docs for the family |

## CI policy (locked)

| `ci_policy` | Rule |
| --- | --- |
| `lab` | Included in default `cargo test` / CI |
| `stress-nightly` | Ignored by default (`#[ignore]`). Run with **both** `CONDOR_STORY_STRESS=1` **and** `cargo test … -- --ignored`. Env alone does not un-ignore; `--ignored` alone fails the explicit env assert. |

Executable as of G4: at least one stress-nightly family is wired —
`grid-story-open-field-stress` (`open-field-128`, 32 multi-query samples) gated by
`tests/story_grid_lab_pack_v0.rs::story_stress_open_field_128_astar_vs_bfs`.

```sh
CONDOR_STORY_STRESS=1 cargo test --test story_grid_lab_pack_v0 -- --ignored
```

Default Criterion `benches/baseline.rs` also **filters out**
`story-open-field-stress` unless `CONDOR_STORY_STRESS=1` is set, so laptop
baselines stay lab-sized.

Do not put `stress` or `scale` families into default CI without an explicit
budget decision.

## Discrimination gate (S1+)

A family with multi-query ranking intent should ship only if:

```text
On ≥ 50% of scenarios, the primary comparison pair differs by ≥ 15%
in success_metric (typically visited_nodes for grid search),
or the thesis is rewritten / family dropped.
```

Exact pairs are per-family (`primary_algos` vs `counter_algos`).

## Process

1. Fill contract row before mass scenario generation.
2. Generate scenarios (synthetic seeds preferred).
3. Run gate; keep or retune.
4. Export via `StoryFamilyCatalog` / capture example.
5. Link from story one-pagers when active.

## Non-claims

- Story families are **Condor lab** evidence, not official Moving AI parity.
- Seeded Criterion timings remain non-authoritative until wall-clock capture.
