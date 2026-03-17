# ecosystem-productization-selection C004 -- post-consumer-surface-index blocked

Status: `blocked`

Baseline reviewed:
- `consumer-surface-index-v0`
- `solver-portfolio-api-v0`
- `solver-portfolio-integration-guide-v0`
- `solver-portfolio-catalog-v0`
- `solver-portfolio-catalog-export-v0`
- `interpolated-replanning-capture-catalog-v0`
- `README.md`, `docs/grand-plan-v1.md`, `docs/pathfinding-program.md`,
  `specs/index.md`, `specs/_handoff.md`, and `loops/_handoff.md`

Comparison outcome:
- the landed ecosystem/productization lane already has a recommendation facade,
  integration guide, reusable catalog, canonical catalog export, and stable
  discovery index
- `README.md` already routes users to the guide, replanning capture catalog,
  and discovery index, so the previous thin consolidation gap is already
  consumed
- no repo artifact now names one thinner post-index user-facing packet
  strongly enough to promote without inventing a new packaging, abstraction,
  or dispatch family

Decision:
- emit no new spec
- keep `ecosystem-productization-selection` parked

Smallest honest next move:
- reopen only when one concrete post-index ecosystem/productization packet is
  documented below family level
