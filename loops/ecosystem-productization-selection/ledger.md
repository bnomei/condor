# Loop Ledger -- ecosystem-productization-selection

Meta:
- Loop: ecosystem-productization-selection -- narrow the post-integration-guide ecosystem branch below family level
- Kind: explore
- Status: completed
- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/ecosystem-productization-selection/`
  - `loops/grand-plan-integration/`
- Resource locks:
  - none

## Current baseline

- `solver-portfolio-api-v0` is landed.
- `solver-portfolio-integration-guide-v0` is landed.
- `solver-portfolio-catalog-v0` is landed.
- `grand-plan-integration/C029` is blocked because practical-navmesh,
  replanning, and broader ecosystem/productization follow-ons remain
  family-level.

## Best known result

- `C002` completed with `emit-spec` and emitted
  `solver-portfolio-catalog-export-v0`.

## Latest cycle result

- `C002` completed with `emit-spec`.
- Emitted spec: `solver-portfolio-catalog-export-v0`.
- The emitted packet is now landed as the canonical machine-readable export
  surface for the current `SolverPortfolio` catalog.

## Active hypothesis

- After the landed catalog packet, the narrowest honest ecosystem/
  productization follow-on is one canonical export packet that lets
  docs/tooling consume the current recommendation matrix without linking
  directly against Rust code.

## In Flight

- None.

## Blocked

- Broader ecosystem/productization follow-ons beyond the landed API, guide,
  catalog, and export packet set still collapse to family-level packets rather
  than one concrete bounded packet.

## Next cycle

- No immediate loop cycle is required.
- Reopen only if a narrower post-export ecosystem/productization packet
  becomes concrete enough to emit honestly.

## Spec candidates

- Ready:
  - none
- Pending narrowing:
  - broader ecosystem/productization follow-ons beyond the landed reusable
    solver portfolio API/guide/catalog/export packet set

## 2026-03-16 -- C001 emit-spec

- `C001` completed with `emit-spec`.
- Comparison outcome from the post-integration-guide baseline:
  - the same recommendation matrix and next-step guidance appeared in the
    public API, the integration guide, and examples
  - that made a reusable catalog surface the smallest honest consolidation
    packet on the ecosystem/productization branch
- Emitted spec: `solver-portfolio-catalog-v0`.
- Smallest honest next move after landing the packet: hand control back to
  `grand-plan-integration` for one fresh cross-branch rerank.

## 2026-03-16 -- C002 emit-spec

- `C002` completed with `emit-spec`.
- Comparison outcome from the post-catalog baseline:
  - the landed catalog packet centralizes the matrix for Rust callers, but a
    canonical machine-readable export is still missing for broader docs/tooling
    reuse
  - the repo already uses example-driven JSON artifact captures as thin
    user-facing tooling surfaces, which makes export the smallest honest next
    packet
- Emitted spec: `solver-portfolio-catalog-export-v0`.
- Smallest honest next move after landing the packet: hand control back to
  `grand-plan-integration` for one fresh cross-branch rerank.
