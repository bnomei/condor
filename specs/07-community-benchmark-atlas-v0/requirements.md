# Requirements -- community-benchmark-atlas-v0

## Scope

This packet defines one bounded future-wave benchmark expansion over Condor's
current atlas foundation so the repo can ingest and describe community-standard
datasets without immediately mirroring whole upstream corpora.

## Requirements

R001. WHEN the community benchmark atlas is queried, THE SYSTEM SHALL expose
canonical atlas rows for at least one Moving AI benchmark family and one
cross-representation flagship benchmark family such as Iron Harvest.

R002. WHEN the atlas exposes an external family, THE SYSTEM SHALL record its
source URL, citation, license or usage note, supported problem models, and the
local Condor subset or manifest path used to stage that family.

R003. WHEN Condor stages community datasets, THE SYSTEM SHALL support a
repo-tracked starter subset or manifest-backed import description instead of
requiring the full upstream corpus to live in-tree.

R004. WHEN this packet lands, THE SYSTEM SHALL define one canonical layout for
community atlas manifests, fixture placement, and provenance docs so later
benchmark packets reuse the same substrate.

R005. WHEN this packet lands, THE SYSTEM SHALL provide one machine-readable
catalog or manifest export describing the currently staged community benchmark
families and their local availability.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT claim solver parity across
all staged community datasets, mirror entire upstream corpora by default, or
widen into hosted benchmark tracking.
