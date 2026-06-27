DEVANA-FINDING: v1
Priority: P2 | Confidence: high | Security-sensitive: no | Status: fixed
Location: src/atlas.rs:38-43 | Slug: atlas-header-missing-token-panic

# Atlas map header parsing panics on a value-less height/width token

## Finding

`AtlasMap::load` is a public API (`pub mod atlas` in src/lib.rs) that consumes an external Moving-AI `.map` file. The header loop splits each line on whitespace and matches `parts[0]`. The `"height"` and `"width"` arms index `parts[1]` unconditionally (src/atlas.rs:39, 42) after matching only `parts[0]`. If a header line is the bare token `height` (or `width`) with no value, `parts.len() == 1` and `parts[1]` panics with an index-out-of-bounds, instead of surfacing the structured `"invalid map dimensions"` error the code already returns for the missing case at line 49-50.

## Violated Invariant Or Contract

A parser over untrusted file input must return `Err` on malformed input, not panic. The sibling `"type"` arm (src/atlas.rs:34) explicitly guards `if parts.len() < 2`, and the map-body and scenario parsers are length-guarded (`chars.len() < width` at line 57; `parts.len() < 9` for scenarios), establishing that defensive length checks are the file's convention. The `height`/`width` arms omit it.

## Oracle

Neighboring implementation: the `"type"` arm in the same match guards `parts.len() < 2` before reading `parts[1]`; the author knows the guard is required. The missing-dimension case is also already handled gracefully at lines 49-50 (`return Err("invalid map dimensions")`), showing the intended outcome for malformed dimensions is an error, not a panic.

## Counterexample

A `.map` file whose header contains a line consisting solely of `height` (token present, value absent — e.g. a truncated or whitespace-mangled header), followed by the `map` marker. At line 39, `parts = ["height"]`, so `parts[1]` panics.

## Why It Might Matter

`AtlasMap::load` is reachable with caller-supplied file paths; a malformed map file crashes the process (a panic, reachable DoS) rather than returning a recoverable error. The crate is `#![forbid(unsafe_code)]`, so this is a denial-of-service panic, not memory unsafety or path traversal — hence P2, not P0. Distinct from the existing `atlas-unbounded-dimensions` finding (atlas.rs:38-53), which concerns the magnitude of a successfully parsed value; this concerns the missing-token panic before any value exists.

## Proof

- Control-flow / dataflow trace: `line.split_whitespace().collect()` (line 27) can yield a 1-element vec; the empty guard at line 28 only `continue`s on a fully empty line; the match reaches the `"height"`/`"width"` arm which unconditionally reads `parts[1]`.
- Counterexample value: header line `height` with no second token.

## Counterevidence Checked

- The empty-line `continue` (line 28) does not cover a single non-empty token. Repo fixtures are all well-formed, so this never fires in tests; but `AtlasMap::load` is public and accepts arbitrary external files. No upstream validation rejects single-token header lines before this point.

## Suggested Next Step

Guard the `"height"`/`"width"` arms with `parts.len() < 2` (mirroring the `"type"` arm) and fall through to the existing `"invalid map dimensions"` error, or `parts.get(1).ok_or(...)?` before parsing.

## Agent Handoff

After working this report, preserve the original finding body. Update line 2 `Status: ...` and the final `DEVANA-SUMMARY:` status. Use one of: `open`, `fixed`, `invalid`, `stale`, `duplicate`, `wontfix`. Add dated notes below with the evidence checked.

## Status Notes

- 2026-06-25: open by Devana. Confirmed unguarded `parts[1]` at lines 39/42 against guarded `"type"` arm at line 34; reachable from public `AtlasMap::load`. Distinct from atlas-unbounded-dimensions (value magnitude).
- 2026-06-27: fixed. Confirmed the `"height"`/`"width"` header arms indexed `parts[1]` unconditionally, panicking on a bare value-less token. Replaced both with `parts.get(1).ok_or("map {dimension} header is missing a value")?` so malformed headers return a structured `Err` instead of panicking, consistent with the length-guarded `"type"` arm and the rest of the parser. Added inline regression test `load_returns_error_on_value_less_dimension_header` covering bare `height` and bare `width` (passes); existing atlas tests unaffected.

DEVANA-KEY: src/atlas.rs:38-43 | P2 | atlas-header-missing-token-panic
DEVANA-SUMMARY: Status=fixed | P2 high src/atlas.rs:38-43 - AtlasMap::load indexes parts[1] without a length guard in the height/width header arms, panicking on a value-less token instead of returning the existing invalid-dimensions error.
