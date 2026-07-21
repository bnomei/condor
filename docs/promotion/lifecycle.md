# Promotion Lifecycle

All active candidates use the same lifecycle:

`proposed -> implementing -> measured -> gate_failed|gate_passed -> promoted|rejected|deferred`

## Rules

1. `gate_passed` requires both correctness and contract compatibility gates.
2. Performance-only wins without correctness parity cannot promote.
3. `deferred` candidates may return to `implementing` only with a new hypothesis.
4. `rejected` candidates remain documented to prevent repeated failed attempts.
