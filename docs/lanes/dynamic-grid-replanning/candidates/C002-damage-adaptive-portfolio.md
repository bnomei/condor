# C002: Damage-Adaptive Incremental Portfolio

## Hypothesis

A deterministic policy that routes between incremental repair and restart exact
search can improve anti-thesis update batches while preserving exactness.

## Promotion obligations

- no correctness regressions vs exact oracle baseline
- deterministic dispatch criteria with held-out validation
- explicit total-work accounting including fallback path
