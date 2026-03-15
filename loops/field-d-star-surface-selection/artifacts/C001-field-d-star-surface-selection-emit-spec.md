# C001 -- FieldDStar surface selection (emit-spec)

## Outcome

- Status: `emit-spec`
- Emitted packet: `specs/interpolated-replanning-foundation-v0/`
- First task: `T001`

## Ranked comparison (pre-FieldDStar widening only)

1. `interpolated-replanning-foundation-v0` (selected)
2. direct `field-d-star-v0` (deferred)
3. moving-goal or partial-path replanning variants (deferred)
4. broader replanning family rebundling (deferred)

## Why the selected packet is smallest and honest now

- It stays below direct algorithm work and isolates the actual blocker: the
  current replanning lane is integer-grid and integer-cost.
- It reuses the repo's precedent for sibling float-cost lanes instead of
  mutating the current replanning surface in place.
- It avoids reopening disallowed branches such as moving-goal policy,
  partial-path returns, or broad replanning rebundling.

## Explicit defers

- direct `field-d-star-v0` until this surface lands
- moving-goal replanning variants
- partial-path or fallback policy variants
- broad replanning family rebundling
