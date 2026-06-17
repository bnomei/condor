# Requirements -- benchmark-progress-tracker-v0

## Scope

This packet defines one bounded public benchmark progress tracker over Condor's
benchmark domains, coverage state, and best-known surfaced results.

## Requirements

R001. WHEN users inspect benchmark progress, THE SYSTEM SHALL expose one public
tracker view over Condor's benchmark families, domains, and current surfaced
standing or coverage state.

R002. WHEN the tracker exposes a row, THE SYSTEM SHALL record the family or
domain name, tracked solver or surface, status class, and the best current
artifact or doc pointer that supports that row.

R003. WHEN the tracker records status, THE SYSTEM SHALL distinguish covered,
capture-only, gap, or equivalent bounded progress classes rather than treating
all benchmark surfaces as equally complete.

R004. WHEN this packet lands, THE SYSTEM SHALL provide one machine-readable
tracker export for downstream tooling and public inspection.

R005. WHEN this packet lands, THE SYSTEM SHALL document how the tracker relates
to the benchmark scorecard and broader future benchmark atlas work.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT yet require a hosted web
service, online submissions, or live competitive leaderboards.
