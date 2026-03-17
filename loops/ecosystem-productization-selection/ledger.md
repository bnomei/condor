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
- `solver-portfolio-catalog-export-v0` is landed.
- `interpolated-replanning-capture-catalog-v0` is landed as one adjacent
  productized catalog surface that broadens the current discovery set.
- `consumer-surface-index-v0` is landed as the stable discovery layer over the
  current user-facing ecosystem packet set.
- `grand-plan-integration/C032` is blocked because practical-navmesh,
  replanning, and broader ecosystem/productization follow-ons remain
  family-level.

## Best known result

- `C003` completed with `emit-spec` and emitted `consumer-surface-index-v0`.

## Latest cycle result

- `C004` completed with `blocked`.
- Emitted spec: none.
- The post-`consumer-surface-index-v0` ecosystem baseline still does not name
  one thinner repo-grounded user-facing packet below family level.

## Active hypothesis

- After the landed discovery index, one thinner post-index
  ecosystem/productization follow-on might exist; if not, keep the loop parked
  instead of inventing a new family.

## In Flight

- None.

## Blocked

- Broader ecosystem/productization follow-ons beyond the landed API, guide,
  catalog, export, and discovery-index packet set still collapse to
  family-level packets rather than one concrete bounded packet.

## Next cycle

- No immediate loop cycle is required.
- Reopen only if a narrower post-index ecosystem/productization packet becomes
  concrete enough to emit honestly.

## Spec candidates

- Ready:
  - none
- Pending narrowing:
  - broader ecosystem/productization follow-ons beyond the landed reusable
    solver portfolio API/guide/catalog/export and consumer-surface index packet
    set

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

## 2026-03-16 -- C003 emit-spec

- `C003` completed with `emit-spec`.
- Comparison outcome from the post-`C031` ecosystem baseline:
  - the repo now has multiple landed user-facing packet surfaces, but no
    single stable discovery layer over them
  - the adjacent replanning capture catalog makes the current consumer surface
    set broad enough that one packet-level discovery index is now concrete and
    bounded
  - a discovery index is thinner and more honest than a new dispatch layer or
    broader productization family bundle
- Emitted spec: `consumer-surface-index-v0`.
- Smallest honest next move after landing the packet: hand control back to
  `grand-plan-integration` for one fresh cross-branch rerank.

## 2026-03-17 -- C004 blocked

- `C004` completed with `blocked`.
- Comparison outcome from the post-`consumer-surface-index-v0` ecosystem
  baseline:
  - the lane already has a recommendation facade, integration guide, reusable
    catalog, canonical catalog export, and stable discovery index
  - `README.md` already routes users to the guide, replanning capture catalog,
    and discovery index, so the prior thin consolidation gap is already
    consumed
  - no repo artifact now names one thinner post-index user-facing packet
    strongly enough to promote without inventing a new packaging, abstraction,
    or dispatch family
- Emitted spec: none.
- Smallest honest next move: keep the ecosystem/productization lane parked
  until one concrete post-index user-facing packet is documented below family
  level.
