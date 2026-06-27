DEVANA-FINDING: v1
DEVANA-STATE: fixed | P2 | high | security=no
DEVANA-KEY: src/atlas.rs:86-91 | atlas-map-unbounded-line

# Atlas map loader allocates unbounded row strings before width validation

## Finding

`AtlasMap::load` caps header `width`, `height`, and total cell count, but each map row is read fully into a `String` and then copied into a `Vec<char>` before checking `chars.len() < width`. An attacker can supply a valid small header with one row containing megabytes of characters; only the first `width` chars are used, but allocation happens for the entire line.

## Violated Invariant Or Contract

Untrusted `.map` input should be bounded before large allocations. Dimension caps alone do not limit per-line byte length.

## Oracle

`MAX_MAP_DIMENSION` and `MAX_MAP_CELLS` guards at `atlas.rs:16-27` bound grid size but not row length. Width validation at line 89 runs after `line.chars().collect()`.

## Counterexample

Valid header `height 1`, `width 2`, `map`, followed by one row of 50MB of `.` characters. Loader allocates ~50MB `String` plus ~200MB `Vec<char>`, then uses only two characters and returns `Ok`. Repeating with `height = MAX_MAP_DIMENSION` multiplies peak RSS.

## Why It Might Matter

Public `AtlasMap::load` and `load_atlas_request` are reachable from untrusted file paths. Memory amplification (~5× file size per row) enables denial-of-service without exceeding dimension caps.

## Proof

**Dataflow trace:** untrusted file → `lines.next()` unbounded `String` → `chars().collect()` full copy → `chars.len() < width` check (too late) → bounded grid write.

## Counterevidence Checked

- Header dimension and cell-count caps prevent huge grid vectors.
- Prior header-token panic is fixed.
- `condor-lab` does not accept filesystem paths.
- Strongest false-positive reason: only trusted benchmark maps are loaded — rejected because `AtlasMap::load` is a public API on arbitrary paths.

## Suggested Next Step

Reject rows exceeding a `MAX_MAP_LINE_BYTES` budget before collecting chars, or iterate only the first `width` bytes without full-line allocation. Mirror the fix on `AtlasScenario::load_line`.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `DEVANA-STATE: ...` and the final `DEVANA-SUMMARY:` status/priority/confidence prefix. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Keep `DEVANA-KEY:` stable unless the same finding moved. Add dated notes below with evidence checked.

## Status Notes

- 2026-06-27: confirmed and fixed. `BufRead::lines()` read each line into an unbounded `String`, then `line.chars().collect()` made a second ~4× allocation, both before the `chars.len() < width` check — so a small valid header plus one megabyte-scale row exhausted memory despite the dimension/cell caps. Replaced `lines()` with a new `read_capped_line` helper that grows the buffer incrementally via `fill_buf`/`consume` and errors the moment a per-line byte cap is exceeded (stripping a trailing `\r` to match `lines()` for CRLF). Applied it to both `AtlasMap::load` (header lines capped at `MAX_ATLAS_HEADER_LINE_BYTES`; map rows capped relative to the declared width, `4*width + slack`, so over-long rows are rejected before buffering) and `AtlasScenario::load_line` (capped at `MAX_ATLAS_SCENARIO_LINE_BYTES`), as the report suggested. Total bytes read across rows is now bounded by ~4×cell_count, removing the CPU/IO amplification too. Added regression tests `load_rejects_overlong_map_row_before_buffering_it` and `load_rejects_overlong_header_line`; existing atlas unit tests, the `atlas_benchmark_scenario_pack_v0` integration test (real tiny/large fixtures), and clippy all pass.

DEVANA-KEY: src/atlas.rs:86-91 | atlas-map-unbounded-line
DEVANA-SUMMARY: fixed | P2 | high | AtlasMap::load can exhaust memory on megabyte map rows because line length is not capped before String and Vec<char> allocation.