# Requirements -- practical-navmesh-foundation-v0

## Scope

Open the practical navmesh lane after `navmesh-exact-mesh-adapter-v0` by
adding shared corridor and funnel/string-pulling infrastructure on the current
deterministic navmesh contract. This packet must not yet implement Channel
Search, TA*, TRA*, off-mesh links, dynamic tile updates, or crowd/local
avoidance.

## Requirements

R001. WHEN `practical-navmesh-foundation-v0` lands after
`navmesh-exact-mesh-adapter-v0`, THE SYSTEM SHALL expose reusable
corridor/portal infrastructure on top of the current navmesh substrate instead
of leaving corridor logic hidden inside one exact algorithm.

R002. WHEN the shared funnel/string-pulling utility runs on a legal navmesh
corridor, THE SYSTEM SHALL return a taut walkable polyline on the current
navmesh contract instead of an algorithm-private post-pass.

R003. WHEN this packet validates, THE SYSTEM SHALL add deterministic starter
fixtures that exercise corridor bends, wide portals, and equal-cost crossing
choices relevant to later practical navmesh families.

R004. WHEN later practical or exact navmesh families reuse the new substrate,
THE SYSTEM SHALL keep the current exact-search and path-validity contracts
compatible with the shared corridor/funnel surface.

R005. THIS PACK SHALL not implement Channel Search, TA*, TRA*, off-mesh links,
dynamic navmesh updates, or crowd/local-avoidance behavior.

