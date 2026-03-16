# Requirements -- consumer-surface-index-v0

## Scope

Expose one stable user-facing index over Condor's current productized consumer
surfaces so users and tooling can discover the landed solver-portfolio and
replanning catalog packets without reconstructing them from scattered docs.

## Requirements

R001. WHEN callers access the consumer surface index, THE SYSTEM SHALL expose
one row for each current landed consumer-facing packet in the solver-portfolio
and replanning catalog set.

R002. WHEN the index exposes a row, THE SYSTEM SHALL provide the packet id,
domain, surface kind, primary doc path, and any optional Rust entrypoint,
example command, or artifact path that belongs to that packet.

R003. WHEN the packet lands, THE SYSTEM SHALL provide one canonical export
example that writes the current index as pretty JSON to
`artifacts/catalogs/consumer-surface-index-v0.json`.

R004. WHEN the packet lands, THE SYSTEM SHALL document the index and position
it as the discovery surface above the current solver-portfolio and replanning
catalog packets.

R005. WHEN the packet is validated, THE SYSTEM SHALL prove that the index
covers the current landed packet set and that the exported JSON parses cleanly.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT change solver or
replanning algorithm semantics, introduce runtime dispatch, or widen into a new
generic abstraction layer.
