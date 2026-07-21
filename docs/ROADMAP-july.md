# July 2026 roadmap: make any-angle research useful in Condor core

## Outcome

July turns the useful results of the any-angle SOL work into a small,
truthful core surface. Users should choose a solver based on one question:
whether they need an exact one-shot path, exact repeated paths on a static
grid, or a faster best-effort path. They should not need to understand
candidate numbers, prototype versions, or research datasets.

This roadmap does **not** promise a real interval-based Anya implementation.
That rewrite remains deferred until it has a complete successor kernel and can
pass the exact-oracle differential suite.

## Supported solver story

| User need | Supported core surface | Contract in July |
| --- | --- | --- |
| Exact one-shot any-angle route | Exact visibility-graph solver | Exact for Condor's frozen any-angle grid semantics; may be expensive on dense maps |
| Exact repeated routes on one static grid | `PreparedAnyAngleGrid` | Preprocess once, query repeatedly; explicit admission and resource limits |
| Fast one-shot route where global optimality is not required | `ThetaStar` or `LazyThetaStar` | Useful heuristic paths; not an exactness authority |
| Existing `Anya` callers | Compatibility surface | Supervisor-certified result today; not presented as an independent interval implementation |

No automatic portfolio dispatch ships in July. Callers choose preparation when
they know their grid is static and will be queried repeatedly. Automatic
routing waits for measured, reproducible break-even evidence.

## July work packages

### 1. Publish a clear exact one-shot surface

Introduce one public, plainly named exact any-angle entry point backed by the
existing visibility-graph implementation. Document its domain semantics,
endpoint contract, exactness guarantee, and dense-map cost limits. Keep the
current oracle name available where tests and diagnostics need it, but do not
make normal users discover correctness through an "oracle" API name.

Exit criteria:

- the quickstart and API docs name one exact one-shot choice;
- examples do not instruct users to select an experimental candidate;
- the public contract links to the independent legality/geometry rules.

### 2. Make prepared exact routing a first-class choice

Document `PreparedAnyAngleGridBuilder` and `PreparedAnyAngleGrid` as the
static-grid/repeated-query option. Explain preprocessing, explicit admission,
deferred-heavy graphs, unsupported graphs, and the distinction between
preprocess, warm-query, and batch evidence.

Exit criteria:

- a short example builds once and issues several queries;
- admission failures are actionable and typed;
- no caller is surprised by implicit preprocessing or automatic dispatch.

### 3. Quarantine research surfaces

Keep the raw row-interval prototype internal or inspect-only. Candidate labels
(0 through 6), bidirectional interval ideas, bounded beam ideas, and kernel
ablations belong in lane research specs under `docs/lanes/` and promotion policy
under `docs/promotion/`, not in user-facing solver selection docs.

`Anya` must remain honestly described as compatibility/supervisor-certified
until a replacement passes the exactness gates. Do not rename an experiment to
the stable public algorithm merely because it is faster on a small sample.

Exit criteria:

- public docs distinguish exact, heuristic, and experimental behavior;
- no public default selects the raw interval prototype;
- research diagnostics do not redefine generic result counters.

### 4. Establish one evidence path

Use the v2 any-angle corpus as the canonical comparison surface. The corpus,
tests, benchmarks, and captures have separate responsibilities:

| Asset | Purpose | Not for |
| --- | --- | --- |
| `fixtures/any_angle_baseline_corpus_v2.toml` | Deterministic comparable scenarios | Claiming performance without measurement |
| Exact-oracle differential tests | Validity, reachability, and optimal-cost authority | Routine benchmark timing |
| Criterion benches | Reproducible performance measurements | Correctness certification |
| Capture JSON | Provenance and recorded evidence | Inventing missing timing or environment data |
| `docs/lanes/` + `docs/promotion/` | Research decisions, rejected attempts, future candidates | Public solver-selection reference |

Capture reports must retain solver-specific counters, explicit timing phases,
and provenance. Do not compare `visited_nodes` across solver families without
its label. The exact oracle is correctness authority, not a performance winner.

Exit criteria:

- a maintainer can produce a small safe capture without running Criterion;
- a measured capture distinguishes cold one-shot, prepared preprocess,
  warm-repeated, and warm-batch-32 evidence;
- deferred and unsupported prepared scenarios stay visible rather than being
  silently omitted.

### 5. Decide whether a true interval rewrite is justified

Before resuming the row-interval Anya work, collect representative one-shot
and repeated-query evidence. Resume only if one-shot obstructed routing is a
material workload and prepared preprocessing cannot be amortized.

If resumed, it is a fresh correctness project:

1. rebuild the successor kernel with initial observable fans and complete
   obstacle-boundary interval splitting;
2. pass the complete exact-oracle differential suite before timing it;
3. add interval diagnostics and measured ablations only after exactness;
4. promote it only after it meets the keep/revert thresholds in the any-angle
   lane spec at [`docs/lanes/any-angle-grid/lane.md`](lanes/any-angle-grid/lane.md).

Local clipping, rounding, or termination patches to the deferred prototype are
not a promotion path.

## Explicit July non-goals

- no automatic exact-solver portfolio or hidden dispatch;
- no public promotion of the raw interval prototype;
- no bidirectional interval search or bounded angular-beam mode;
- no benchmark numbers without checked-in measurement artifacts;
- no broadening of the endpoint/geometry contract merely to make a prototype
  appear more capable.

## Definition of success

At the end of July, a Condor user can make a simple, correct choice:

1. use the exact one-shot surface when correctness matters for one route;
2. use prepared exact routing for repeated routes on an admitted static grid;
3. use Theta*/Lazy Theta* only when their heuristic trade-off is acceptable.

The research record remains available, but it no longer leaks into the core
product story.
