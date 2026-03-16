# C001 -- post-field-d-star selection blocked

Outcome: `blocked`

Candidates considered:
1. moving-goal `FieldDStar` follow-on
2. partial-path or fallback `FieldDStar` follow-on
3. broader replanning rebundling

Why blocked:
- moving-goal work would require start/goal-update semantics that the current
  landed interpolated contract does not expose yet
- partial-path or fallback work would require return-surface changes beyond
  the bounded descendant shape of `field-d-star-v0`
- broad rebundling is still a family packet, not one concrete descendant

Smallest honest next move:
- keep the loop parked until one concrete post-`FieldDStar` descendant is
  documented strongly enough to emit without inventing new contract or family
  surfaces
