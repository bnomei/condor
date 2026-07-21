# C001: Exact Integer Incremental Core

## Hypothesis

An exact integer incremental core with generation-aware frontier handling can
preserve parity with restart exact search while reducing avoidable recomputation.

## Promotion obligations

- match restart-A* outcome and cost across update prefixes
- preserve invalid/no-path semantics
- publish queue/repair diagnostics to support measured evidence

## Failure memory retained

- avoid reintroducing float-label ambiguity for very large integer costs
- avoid no-path cold restart as hidden default behavior
