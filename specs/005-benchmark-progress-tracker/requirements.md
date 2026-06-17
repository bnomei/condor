# Requirements: 005-benchmark-progress-tracker

R001: WHEN users inspect benchmark progress THE SYSTEM SHALL expose a public tracker over benchmark domains, families, tracked surfaces, status classes, and evidence pointers.

R002: WHEN tracker rows report status THE SYSTEM SHALL distinguish covered, capture-only, and gap states using stable public labels.

R003: WHERE community-derived benchmark rows are tracked THE SYSTEM SHALL include atlas provenance without claiming official upstream parity.

R004: WHEN the tracker is exported THE SYSTEM SHALL write a machine-readable JSON artifact through a capture example.

R005: THE SYSTEM SHALL document how the tracker differs from the benchmark scorecard and how artifact packaging works.

R006: WHEN roadmap surfaces from this wave are represented THE SYSTEM SHALL include tracker rows or evidence pointers for `condor-lab`, preprocessed-grid, MAPF, and dynamic-navmesh surfaces as applicable.

R007: WHEN public discovery/readiness surfaces are generated THE SYSTEM SHALL expose the tracker command and artifact path without requiring a hosted service.

R008: WHEN tracker evidence is emitted THE SYSTEM SHALL use stable row ids, deterministic ordering, and structured artifact pointers without requiring Markdown parsing as source truth.

R009: THE SYSTEM SHALL NOT require a hosted service, online submissions, live benchmark runner, competitive leaderboard, third-party corpus download, or direct TUI-owned tracker data.
