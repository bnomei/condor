# Loop Ledger -- map-corpus-excavation

Meta:
- Loop: map-corpus-excavation -- map corpus excavation
- Kind: explore
- Status: ready
- Mutable surfaces:
  - `docs/`
  - `loops/map-corpus-excavation/`
  - `fixtures/`
  - `data/`
  - `scripts/`
- Resource locks:
  - none

## Current baseline
- `C001` defined the `v0` corpus taxonomy in `docs/map-corpus-v0.md`
- `C002` defined the first weighted-corpus expansion direction in `docs/weighted-corpus-v0.md`
- `C003` emits `weighted-benchmark-pack-expansion-v0` as the first bounded weighted corpus packet

## Best known result
- `C003`: the emitted weighted benchmark-pack expansion packet is now implemented and has widened the active evaluator from three to six weighted scenarios without reopening manifest generalization or external ingest

## Active hypothesis
- With the widened weighted evaluator now implemented, the corpus lane does not need another immediate packet unless the weighted algorithm loop proves that six scenarios are still too narrow to guide the next weighted selection step.

## In Flight
- none
  - Owner: unassigned
  - Target: none
  - Validation:
    - update docs and loop artifacts only
  - Started_at: pending

## Blocked
- (none)

## Next cycle
- Reopen only if future weighted diagnostics or selection work shows that the six-scenario weighted evaluator is still too narrow to guide the next weighted packet.

## Spec candidates
- `fixture-manifest-v0`: implement the manifest schema and first starter fixture pack
