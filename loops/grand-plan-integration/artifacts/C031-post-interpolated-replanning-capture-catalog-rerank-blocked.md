# grand-plan-integration C031 -- post-interpolated-replanning-capture-catalog rerank

Status: `blocked`

Baseline reviewed:
- `interpolated-replanning-capture-catalog-v0`
- the landed fixed-goal, moving-goal, partial-path, and fallback replanning
  surfaces
- `tra-star-waypoint-database-policy-profile-v1`
- the landed solver-portfolio packet set
- the current grand-plan, spec, and loop handoff surfaces

Comparison outcome:
- replanning has now landed a stable capture/report catalog over the current
  interpolated lane
- practical-navmesh remains narrowed only to broader post-policy-profile
  families
- ecosystem/productization remains narrowed only to broader families beyond
  the landed solver-portfolio packet set

Decision:
- emit no new spec
- keep `grand-plan-integration` parked

Narrowest real next decision:
- choose which surviving branch should narrow next below family level:
  `practical-navmesh`, `replanning`, or broader `ecosystem/productization`
