# C007 Weighted Shared Fixture Classification -- Keep

Date: 2026-03-13
Loop: `map-corpus-excavation`
Cycle: `C007`
Recommendation: `keep`

## Question

Now that the weighted correctness lane reuses the frozen six-scenario weighted
manifest, what is the right corpus-policy classification for that pack between
correctness fixtures and benchmark fixtures?

## Branches reviewed

1. Leave the weighted pack classification implicit
2. Codify the six-scenario manifest as a shared benchmark plus smoke-correctness pack
3. Split weighted benchmark and weighted correctness manifests immediately

## Repo-local evidence

- `fixtures/weighted_benchmark_scenario_pack_v0.toml` still freezes one
  deterministic six-scenario weighted manifest, with `slice` values used for
  corpus-role tagging rather than fixture-tier tagging.
- `tests/weighted_benchmark_scenario_pack_v0.rs` treats the same frozen
  manifest as the benchmark-scale metadata and scenario surface.
- `tests/weighted_correctness_fixture_pack_v0.rs` now reuses that same manifest
  for exact-cost plus valid-path smoke assertions across weighted algorithms.
- `docs/correctness-oracle-v0.md` already says benchmark-scale fixtures should
  prefer exact-cost and valid-path assertions over brittle canonical-path
  expectations.
- `loops/correctness-oracle-matrix/artifacts/C003-weighted-correctness-fixture-selection-keep.md`
  explicitly kept the shared-manifest weighted correctness packet instead of a
  broader manifest split.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C050-post-c049-selection-keep.md`
  and `C059-post-c058-selection-keep.md` both treat the current weighted
  corpus and correctness surfaces as broad enough for the active weighted
  selection work.

## Decision

Keep one frozen six-scenario weighted manifest and codify its shared
classification in `docs/weighted-corpus-v0.md`.

Keep any later provenance reopen narrow:

- refine lineage, family, or usage-class notes on the current frozen scenarios
- do not combine that packet with new generators, broader packs, or external
  ingest

Why this branch wins:

- highest ambiguity reduction: it makes the benchmark-versus-correctness tier
  boundary explicit without inventing a new manifest split
- best reuse: it preserves one deterministic weighted corpus surface for both
  benchmark capture and benchmark-scale smoke correctness
- bounded scope: one documentation refinement closes the remaining policy gap
  while leaving toy no-path and canonical-path assertions in the smaller
  weighted correctness fixtures

Why the others were deferred:

- Leaving classification implicit would keep the misleading "benchmark-only"
  reading alive even though correctness now reuses the same pack.
- Splitting manifests immediately would duplicate the frozen six-scenario
  surface before any new weighted family actually requires a benchmark-only or
  correctness-only admission rule.

## Next move

Keep the shared weighted manifest policy unless a future weighted family is
useful for benchmark comparison but too unstable for exact-cost smoke
correctness, or unless a later lineage/usage-class clarification on the
current six scenarios becomes the minimum remaining discriminator.
