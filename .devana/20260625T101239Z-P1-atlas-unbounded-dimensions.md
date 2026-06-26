DEVANA-FINDING: v1
Priority: P1 | Confidence: medium | Security-sensitive: no | Status: fixed
Location: src/atlas.rs:38-53 | Slug: atlas-unbounded-dimensions

# AtlasMap::load permits attacker-scale dimensions without cap

## Finding

`AtlasMap::load` parses `width` and `height` from an external `.map` file and passes them directly to `Grid::new` with no maximum dimension check. A file declaring very large but non-overflowing dimensions (e.g. 100000 × 100000) triggers allocation of billions of cells.

## Violated Invariant Or Contract

Untrusted map ingest should bound work and memory from file-declared dimensions. `Grid::new` only rejects zero dimensions and `width * height` overflow, not feasible-but-huge grids.

## Oracle

`AtlasMap::load` should fail fast or cap dimensions before attempting `Grid::new` and reading map body lines.

## Counterexample

Provide a `.map` file with `width 100000` and `height 100000`. Call `AtlasMap::load(path)`. `Grid::new` attempts `try_reserve_exact(10_000_000_000)` leading to OOM or prolonged hang.

## Why It Might Matter

`atlas` is a public module (`pub mod atlas` in `lib.rs`). Any integration loading user-supplied Moving AI map files can be driven to memory exhaustion.

## Proof

**Dataflow trace:** file header `width`/`height` parse → `Grid::new(width, height)` → `try_reserve_exact(width * height)` with no prior cap.

**Counterexample value:** `width = height = 100_000` (product fits in `usize` on 64-bit).

## Counterevidence Checked

Embedded atlas fixtures use small trusted maps. `resolve_repo_path` only affects relative paths; absolute attacker paths bypass repo joining. `Grid::new` overflow case is tested; dimension cap is not.

## Suggested Next Step

Add a documented maximum width/height constant and reject oversized headers before allocation.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Initial report written from static source inspection.
- 2026-06-26: fixed. Confirmed `AtlasMap::load` passed file-declared `width`/`height` to `Grid::new` with no cap; additionally found `.expect("grid dimensions are valid")` would panic on `Grid::new`'s graceful capacity error path. Added documented caps `AtlasMap::MAX_MAP_DIMENSION = 1 << 16` and `AtlasMap::MAX_MAP_CELLS = 1 << 24` (~150MB at ~9 bytes/cell), rejecting oversized headers before allocation, and replaced `.expect` with `?` so any remaining allocation failure returns a structured error. Added inline tests `load_rejects_oversized_dimensions_without_allocating` and `load_accepts_small_trusted_map` (both pass).

DEVANA-KEY: src/atlas.rs:38-53 | P1 | atlas-unbounded-dimensions
DEVANA-SUMMARY: Status=fixed | P1 medium src/atlas.rs:38-53 - Atlas map loader trusts file-declared width/height without caps, enabling memory exhaustion via huge but non-overflowing dimensions.