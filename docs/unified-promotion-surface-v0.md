# Unified Promotion Surface v0

This document defines the **target documentation surface** after replacing the
current split between `docs/sol/` research prose and canonical product docs with
one co-located promotion system.

The goal is a single, full-surface structure where canonical and candidate
variants share the same lane docs, evidence model, and promotion lifecycle.

## Target outcomes

1. One system, not two parallel systems.
2. Canonical and candidate variants are co-located by lane.
3. Every candidate has explicit state and measurable promotion gates.
4. Public recommendation docs only list canonical `UseNow` surfaces.
5. Research intent remains visible without leaking into user-facing guidance.

## Final documentation map (repository root view)

```text
docs/
  promotion/
    README.md
    glossary.md
    lifecycle.md
    evidence-schema.md
    gate-taxonomy.md
    portfolio-policy.md
    migration-map-sol-to-lanes.md
  lanes/
    static-unweighted-grid/
      README.md
      lane.md
    weighted-grid/
      README.md
      lane.md
    dynamic-grid-replanning/
      README.md
      lane.md
      lane.toml
      candidates/
      evidence/
      promotion/
    any-angle-grid/
      README.md
      lane.md
      lane.toml
      candidates/
      evidence/
      promotion/
    exact-polygonal-scene/
      README.md
      lane.md
    repeated-polygonal-fixed-source/
      README.md
      lane.md
    exact-navmesh-routing/
      README.md
      lane.md
      lane.toml
      candidates/
      evidence/
      promotion/
    interpolated-dynamic-replanning/
      README.md
      lane.md
      lane.toml
      candidates/
      evidence/
      promotion/
  public-api-curation-v0.md
  quickstart-suite-v0.md
  consumer-surface-index-v0.md
  stability-matrix-v0.md
  solver-portfolio-integration-guide-v0.md
```

## Common lane package surface (applies to all 8 lanes)

Each lane directory under `docs/lanes/{lane-slug}/` uses this shape as the
target for active work. Lanes that are already solved/frozen may use the
lighter historical package described below.

### `README.md`

Short entrypoint for humans:
- what this lane solves,
- current canonical variant(s),
- link to `lane.md` and active candidates.

### `lane.md`

Single canonical spec page for the lane:
- problem contract (movement, legality, cost semantics),
- canonical variant list (publicly promoted),
- candidate variant list (not publicly recommended),
- promotion gates summary,
- dependency graph for candidates.

### `lane.toml`

Machine-readable lane status:
- canonical variants and status,
- candidate IDs and lifecycle state,
- gate IDs and thresholds,
- ownership and dependency edges.

For solved/frozen historical lanes, this file is optional.

### `candidates/`

One file pair per candidate:
- `C###-{slug}.md` (design and obligations),
- `C###-{slug}.toml` (state, dependencies, gate refs).

### `evidence/`

Structured evidence references:
- `baseline/` (current canonical captures),
- `trials/` (candidate run captures),
- `comparisons/` (baseline vs candidate),
- `gate-results/` (pass/fail snapshots by run).

### `promotion/`

Lane-local promotion ops docs:
- `checklist.md` (required steps),
- `decision-log.md` (promote/reject/defer decisions),
- optional `rollback.md` (fallback policy if a promoted variant regresses).

## Historical lane minimum package (solved/frozen work)

If a lane contains mostly completed historical work and does not need active
candidate tracking, do not backfill synthetic machine state just to satisfy the
full package.

Minimum required documentation is:

- `README.md` with current canonical result,
- `lane.md` with concise historical summary,
- references to retained failed-attempt records (if any),
- references to final evidence artifacts (if any).

`lane.toml`, full `candidates/`, and full `evidence/` trees are only required
once the lane re-enters active promotion work.

## Global promotion docs (`docs/promotion/`)

### `README.md`

Top-level map of promotion system concepts and links to each lane.

### `glossary.md`

Canonical definitions (`canonical`, `candidate`, `gate`, `evidence wave`,
`promoted`, `deferred`, `rejected`, `watch`).

### `lifecycle.md`

Shared state machine used in every lane:

`proposed -> implementing -> measured -> gate_failed|gate_passed -> promoted|rejected|deferred`

### `evidence-schema.md`

Normalized evidence contract used across lanes:
- required metadata,
- timing and correctness fields,
- retained-bytes and resource fields where applicable,
- provenance requirements.

### `gate-taxonomy.md`

Shared gate classes and naming conventions:
- correctness gates,
- performance gates,
- memory/resource gates,
- determinism/reproducibility gates,
- API/contract compatibility gates.

### `portfolio-policy.md`

Rules for updating public recommendation surfaces:
- when `SolverPortfolio` can switch canonical recommendation,
- when a candidate may remain specialist-only,
- how watch-only surfaces are represented.

### `migration-map-sol-to-lanes.md`

Explicit mapping of each `docs/sol/*.md` source into lane docs and candidate
files so migration is auditable.

## SOL migration filtering and retention policy

Migration is not a byte-for-byte copy. Move content by decision value:

1. **Keep** canonical contracts, active candidate definitions, gate logic,
   benchmark/correctness methodology, and dependency ordering.
2. **Drop** stale narration, superseded status notes, duplicated prose, and
   obsolete operational detail that no longer informs future decisions.
3. **Retain failed attempts** with enough specificity to prevent repeating them:
   hypothesis, setup/scope, failure mode, and rejection/defer rationale.
4. **Retain decisions** that explain why a branch was promoted, rejected, or
   deferred, linked to evidence where available.

Failed-attempt records are first-class migration artifacts, not optional notes.

## Public-facing surfaces after unification

The following remain user-facing and should stay concise:

1. `README.md` (repo root): canonical entrypoints only.
2. `docs/public-api-curation-v0.md`: canonical map of public APIs.
3. `docs/quickstart-suite-v0.md`: canonical onboarding flow.
4. `docs/stability-matrix-v0.md`: stable/watch/supporting status.
5. `docs/solver-portfolio-integration-guide-v0.md`: portfolio-to-API wiring.
6. `docs/consumer-surface-index-v0.md`: discoverability catalog.

They may link to lane specs, but should not require users to parse candidate
research to use the library correctly.

## Artifact surfaces expected to align with docs

Documentation above should map to machine outputs in `artifacts/`:

- lane catalogs/status exports (from `lane.toml` sources),
- promotion decision exports,
- gate result exports,
- existing portfolio/stability/consumer index exports.

No lane should require ad hoc document-only status interpretation.

## `src/` co-location expectation (documentation-facing contract)

For each lane, canonical and candidate variants should be co-located in code and
described by the corresponding lane docs. Naming should remain explicit, e.g.:

- canonical: `AStar`
- candidate/specialist: `AStarBounded`

Candidate existence is visible in lane docs even when it is not on the canonical
public recommendation list.

## SOL migration end state

`docs/sol/` is fully retired and removed. Its useful content is redistributed
into:

- lane canonical specs (`lane.md`),
- candidate docs (`candidates/C###-*.md`),
- global promotion policy (`docs/promotion/*.md`),
- migration record (`migration-map-sol-to-lanes.md`).

The migrated lane docs become the authoritative source for:

- what remains active,
- what is completed and settled,
- what failed and should not be retried without a new hypothesis.

After migration, no workflow, policy, or status decision should require reading
`docs/sol/` because that directory no longer exists.

## Definition of done for this documentation redesign

1. All 8 lanes exist under `docs/lanes/`; active lanes use the common package
   structure and solved/frozen lanes may use the historical minimum package.
2. Every active candidate has ID, state, gates, and evidence links.
3. Global lifecycle and gate taxonomy are documented once in `docs/promotion/`.
4. Public docs reference only canonical surfaces for normal users.
5. Promotion decisions are traceable from docs to artifacts without prose-only
   interpretation.
6. Migration includes explicit retained failed-attempt records and excludes
   stale/superseded noise.
7. Solved/frozen lanes meet at least the historical minimum package without
   requiring synthetic backfilled machine state.
8. `docs/sol/` is deleted after migration, with no canonical content left behind.
