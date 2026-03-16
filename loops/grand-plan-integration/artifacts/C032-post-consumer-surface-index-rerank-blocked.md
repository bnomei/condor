# grand-plan-integration C032 -- post-consumer-surface-index rerank

Status: `blocked`

Baseline reviewed:
- `consumer-surface-index-v0`
- the landed solver-portfolio packet set
- `interpolated-replanning-capture-catalog-v0`
- `tra-star-waypoint-database-policy-profile-v1`
- the current grand-plan, spec, and loop handoff surfaces

Comparison outcome:
- ecosystem/productization now has a stable discovery index over the current
  solver-portfolio and replanning consumer packet set
- practical-navmesh remains narrowed only to broader post-policy-profile
  families
- replanning remains narrowed only to broader family follow-ons beyond the
  landed capture/report catalog

Decision:
- emit no new spec
- keep `grand-plan-integration` parked

Narrowest real next decision:
- choose which surviving branch should narrow next below family level:
  `practical-navmesh`, `replanning`, or broader `ecosystem/productization`
