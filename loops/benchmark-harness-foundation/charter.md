# Charter -- benchmark-harness-foundation

Meta:
- Loop: benchmark-harness-foundation -- benchmark harness foundation
- Kind: explore
- Status: ready
- Depends on: `map-corpus-excavation`, `correctness-oracle-matrix`
- Mutable surfaces:
  - `Cargo.toml`
  - `benches/`
  - `docs/`
  - `loops/benchmark-harness-foundation/`
  - `scripts/`
- Fixed surfaces:
  - `src/` algorithm semantics
- Resource locks:
  - none

## Objective
- Define a stable benchmark evaluator, metric set, and baseline-capture procedure so algorithm comparisons later move into prove waves instead of ad hoc timing.

## Success metric
- Primary metric: a frozen `v0` benchmark scenario pack and baseline procedure
- Secondary metrics:
  - rerun clarity
  - scenario stability
  - metric usefulness

## Baseline
- Source: the repo currently has one Criterion bench and no portfolio-wide benchmark policy
- Value: evaluator not yet frozen
- Comparison rule: keep changes that improve reproducibility, scenario clarity, or metric discipline

## Evaluator
- Command(s):
  - `cargo check --benches`
  - `cargo bench --bench baseline`
- Expected artifacts:
  - stable scenario-pack notes
  - documented metrics
  - rerun and capture policy
- Time budget: one benchmark-policy or scenario-pack refinement per cycle

## Keep / Revert Rule
- Keep if:
  - the cycle makes benchmark comparisons more reproducible or easier to interpret
- Revert if:
  - the cycle adds measurement surface area without improving stability or decision quality

## Promotion Gate
- Emit a spec once the benchmark harness, scenario pack, or result-capture format is bounded enough to implement directly.

## Stop Conditions
- the corpus or correctness lanes have not frozen a usable `v0` pack
- benchmark work drifts into algorithm selection instead of evaluator design
- noise policy cannot be stated clearly

## Emit spec if
- the first stable scenario-pack manifest is ready to implement
- the benchmark result format becomes stable enough for shared tooling
