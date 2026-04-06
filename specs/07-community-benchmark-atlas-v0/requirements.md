# Requirements -- community-benchmark-atlas-v0

## Scope

This packet defines one bounded future-wave benchmark expansion over Condor's
current atlas foundation so the repo can translate transferable benchmark
properties from community-standard datasets into Condor-owned stress families
without redistributing upstream corpora.

## Requirements

R001. WHEN the community benchmark atlas is queried, THE SYSTEM SHALL expose
canonical family rows for at least one Moving AI-derived family and one Iron
Harvest-inspired or cross-representation stress family, plus normalized
scenario rows for all Condor-owned starter scenarios in the packet.

R002. WHEN the atlas exposes a derived family, THE SYSTEM SHALL record its
source URL, citation, inspiration note, supported problem models, and the local
Condor manifest, fixture path, or scenario index used to realize that derived
family.

R003. WHEN Condor stages community benchmark ideas, THE SYSTEM SHALL support a
repo-tracked set of Condor-owned derived fixtures and scenario rows that
capture transferable topology or instance-generation properties instead of
requiring raw upstream maps or scenario files to live in-tree.

R004. WHEN this packet lands, THE SYSTEM SHALL define one canonical layout for
derived family manifests, normalized scenario indexes, fixture placement, and
provenance docs so later benchmark packets and Condor Lab reuse the same
substrate.

R005. WHEN this packet lands, THE SYSTEM SHALL provide one machine-readable
catalog or manifest export describing the Condor-owned derived families, their
provenance notes, and the normalized local starter scenarios that later tooling
can browse without family-specific parsing.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT claim official benchmark
parity with third-party datasets, redistribute upstream corpora without clear
permission, or widen into hosted benchmark tracking or require later tooling to
parse third-party raw formats directly.
