# Requirements: 001-condor-lab-tui

R001: WHEN users launch `condor-lab` without noninteractive flags THE SYSTEM SHALL present a read-only full-screen terminal UI over current solver, catalog, benchmark, stability, and atlas surfaces.

R002: WHEN the lab renders a surface row THE SYSTEM SHALL include concise metadata plus any available doc path, example command, artifact path, or provenance note.

R003: WHERE community benchmark atlas family and scenario rows are available THE SYSTEM SHALL expose local provenance and scenario metadata without requiring manual TOML or JSON inspection.

R004: WHEN the first implementation slice lands THE SYSTEM SHALL provide reusable model, adapter, and navigation-state foundations that the full-screen TUI can consume without redesign.

R005: WHEN noninteractive validation is needed THE SYSTEM SHALL provide a deterministic `--summary` mode over the same model used by the TUI.

R006: WHEN users navigate the TUI THE SYSTEM SHALL support keyboard movement across sections and rows while keeping details synchronized with the selected row.

R007: THE SYSTEM SHALL NOT execute benchmarks, mutate artifacts, download datasets, or perform graphical playback.
