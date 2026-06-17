# Design -- field-d-star-v0

## Summary

The replanning lane now has the exact substrate that `FieldDStar` needed:

- `dynamic-replanning-foundation-v0` opened the stateful replanning lane
- `d-star-lite-v0` proved descendant reuse on the integer contract
- `interpolated-replanning-foundation-v0` landed the sibling interpolated
  request/result/path contract plus deterministic trace/report surfaces

The next honest packet is therefore no longer another surface-widening step.
It is the first descendant on the interpolated replanning lane:
`FieldDStar`.

This packet should stay tight:

- reuse the existing interpolated replanning contract
- keep the current deterministic continuous-endpoint float-cost model
- reuse the interpolated trace-pack and report shape
- defer moving-goal policy, partial-path behavior, and broader replanning
  rebundling

## Research basis

- Field D*:
  `http://robots.stanford.edu/isrr-papers/final/final-23.pdf`
- D* Lite:
  `https://aaai.org/papers/00476-aaai02-072-d-lite/`
- Local discovery:
  `src/replanning.rs`, `examples/capture_replan_report.rs`,
  `tests/interpolated_replanning_foundation_v0.rs`,
  `fixtures/interpolated_replan_trace_pack_v0.toml`,
  `docs/correctness-oracle-v0.md`, and
  `specs/interpolated-replanning-foundation-v0/`

Planning implication:

- treat `FieldDStar` as a descendant on the landed interpolated replanning
  contract
- preserve the current fixed-goal deterministic trace semantics for the first
  packet
- reuse the distinct interpolated capture/report surface instead of reopening
  the integer trace lane

## Proposed shape

- Add `FieldDStar` as the first concrete interpolated replanner on the public
  interpolated replanning contract in `src/`.
- Reuse the existing interpolated update-trace pack and explicit expected
  outcomes for starter validation.
- Extend deterministic interpolated replanning coverage so `FieldDStar` runs
  on the same traces already used by the foundation packet.
- Extend the interpolated capture/report surface so it can emit a canonical
  `FieldDStar` artifact without changing the interpolated trace schema.
- Keep docs explicit that moving-goal variants and broader replanning family
  rebundling remain deferred.

## Key design choices

Reuse the landed interpolated replanning contract.

Why:

- the control-plane blocker was the missing float/interpolated surface, and
  that blocker is now resolved
- a second contract redesign would blur the line between foundation and
  descendant work
- the repo already has precedent for descendants reusing stable lane-specific
  contracts

Keep the first `FieldDStar` packet on the current deterministic interpolated
model.

Why:

- the new lane already defines one explicit continuous-endpoint cost model
- the current trace fixtures and correctness notes can judge that model
  honestly
- adding another interpolated model now would reopen the same surface question

Reuse the interpolated trace/report shape instead of inventing another one.

Why:

- the foundation packet already introduced distinct interpolated trace packs
  and capture output
- the first descendant should preserve comparison continuity on that lane
- a new trace schema would create a second control-plane gap immediately after
  the foundation landed

## Deferred work

The following items remain explicitly deferred after this packet:

- moving-goal `FieldDStar` variants
- partial-path or fallback policy variants
- multiple competing interpolated cost models
- broad replanning family rebundling
- post-`field-d-star-v0` reranks across other lanes

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
