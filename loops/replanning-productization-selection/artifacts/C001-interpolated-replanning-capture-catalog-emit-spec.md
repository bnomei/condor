# replanning-productization-selection C001 -- interpolated-replanning-capture-catalog

Status: `emit-spec`

Comparison outcome:
- the landed interpolated replanning lane now has canonical capture targets and
  artifacts for fixed-goal, moving-goal, partial-path, and fallback surfaces
- that matrix is still scattered across docs and `capture_replan_report`
  target strings rather than one stable user-facing catalog
- a capture/report catalog is thinner and more honest than reopening another
  descendant or broader rebundling family

Decision:
- emit `interpolated-replanning-capture-catalog-v0`

Smallest honest next move:
- implement `interpolated-replanning-capture-catalog-v0/T001`
