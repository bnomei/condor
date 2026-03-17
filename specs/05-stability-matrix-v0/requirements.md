# Requirements -- stability-matrix-v0

## Scope

This packet defines one explicit readiness matrix over Condor's curated public
surfaces so external adopters can tell which surfaces are stable defaults,
which are watch-only or still expanding, and which are supporting reference
surfaces.

## Requirements

R001. WHEN consumers access the stability matrix, THE SYSTEM SHALL expose one
row for each curated public surface and supporting productization surface that
matters for adoption decisions.

R002. WHEN the matrix exposes a row, THE SYSTEM SHALL record a stability class,
the primary public entrypoint or doc path, and the current evidence sources
that justify that class.

R003. WHEN the matrix classifies a row, THE SYSTEM SHALL reuse current README
guidance, solver-portfolio status signals, and benchmark-scorecard coverage so
watch-only or expanding lanes are not overstated as settled defaults.

R004. WHEN the packet lands, THE SYSTEM SHALL provide one canonical export path
for the matrix at `artifacts/catalogs/stability-matrix-v0.json`.

R005. WHEN the packet lands, THE SYSTEM SHALL document how external adopters
should interpret the matrix for stable, watch-only, and supporting surfaces.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT redefine solver policy,
change algorithm semantics, or widen into automated release decisions beyond
the bounded classification surface.
