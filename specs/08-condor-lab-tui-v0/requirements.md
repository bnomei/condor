# Requirements -- condor-lab-tui-v0

## Scope

This packet defines one bounded interactive terminal workspace over Condor's
current public-facing solver, fixture, capture, and benchmark surfaces.

## Requirements

R001. WHEN users launch Condor Lab, THE SYSTEM SHALL present one terminal UI for
browsing current solver recommendations, fixture or capture catalogs, and
benchmark-facing public surfaces from one place.

R002. WHEN users select an item in Condor Lab, THE SYSTEM SHALL display concise
metadata, the related doc path, and a suggested command or artifact path for
that surface.

R003. WHERE Condor already has capture or benchmark artifacts, THE SYSTEM SHALL
allow users to navigate those rows in the terminal without requiring manual file
inspection.

R004. WHEN this packet lands, THE SYSTEM SHALL keep Condor Lab read-only over
solver, fixture, and artifact data.

R005. WHEN this packet lands, THE SYSTEM SHALL document the keyboard model,
launch command, and current non-goals of the terminal workspace.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT yet require live benchmark
execution orchestration, animated search playback, or graphical rendering
outside the terminal.
