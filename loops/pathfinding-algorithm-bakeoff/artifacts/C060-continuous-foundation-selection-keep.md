# C060 Continuous Foundation Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C060`.

## Hypothesis

Once weighted grid work is honestly parked in selection mode after `C059`, the
highest-leverage autonomous refill may be to emit the deferred continuous
polygonal foundation packet instead of forcing another under-bounded weighted
packet or leaving the portfolio idle.

## Validation

- inspect `docs/pathfinding-program.md`
- inspect `docs/exp-algo.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C033-topological-fracture-search-intake-keep.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C059-post-c058-selection-keep.md`
- inspect `loops/map-corpus-excavation/ledger.md`
- inspect `loops/correctness-oracle-matrix/ledger.md`
- inspect `loops/benchmark-harness-foundation/ledger.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Benchmark/program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| another weighted provenance packet | medium | still local to one unresolved weighted slice | medium | deferred |
| reopen map corpus or harness immediately | low-to-medium | current frozen packs and harness still discriminate honestly | low | deferred |
| leave all loops idle | low | preserves cleanliness but does not expand the program frontier | low | rejected |
| `continuous-polygonal-foundation-v0` | high | opens the deferred continuous lane behind a stable API/corpus/oracle boundary without forcing TFS implementation | low-to-medium | selected |

Key evidence:

- `C059` records that the weighted warehouse failure shape is now sharp enough
  to stop, but still not bounded enough to justify another keepable weighted
  packet.
- `docs/exp-algo.md` remains a live intake, and the program doc already says
  no direct TFS implementation should happen before polygon-scene corpus,
  oracle, and API foundations exist.
- Corpus, correctness, and harness loops are currently stable enough that a
  bounded foundation packet now has higher leverage than another local grid
  tuning branch.

## Decision

- Keep the selection cycle.
- Emit `specs/continuous-polygonal-foundation-v0/` as the next bounded packet.
- Keep `topological-fracture-search-v0` deferred behind that foundation.
