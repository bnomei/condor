# Requirements: 010-story-family-contract-v0

Corpus wave **S0** (`docs/synthetic-story-corpus-waves-v0.md`).

R001: THE SYSTEM SHALL document a story family contract schema including story_id, thesis, primary/counter algos, fail_if, size_class, query_policy, provenance, success_metric, pack_path, and ci_policy.

R002: THE SYSTEM SHALL expose a static export-first `StoryFamilyCatalog` with stable row ids and machine-readable JSON export.

R003: THE SYSTEM SHALL seed catalog rows for existing packs as `legacy-seed` / `seed` without claiming multi-query story readiness.

R004: THE SYSTEM SHALL document generator inventory for embedded grid `GeneratorKind` values.

R005: THE SYSTEM SHALL define CI policy: lab families in default tests; stress-nightly only under explicit opt-in.

R006: THE SYSTEM SHALL NOT claim official Moving AI or Iron Harvest parity from inspired families.

R007: THE SYSTEM SHALL NOT flood default CI with stress or scale story packs in this packet.
