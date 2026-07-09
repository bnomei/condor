# Design: 010-story-family-contract-v0

## Objective

Make story families a first-class Condor concept before multi-query map floods.

## Scope

- Docs: contract, generator inventory
- `src/story_family_catalog.rs` + capture example + tests
- Seed rows only for existing fixtures

## Out of scope

- New multi-query packs (S1+)
- Discrimination gate automation (S1)
- Scorecard row for every seed (catalog is enough)

## Reuse

- Scorecard / progress tracker export-first pattern
- Existing fixtures listed in seed rows
