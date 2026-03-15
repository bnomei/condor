# Loop handoff — prepared-navmesh-selection / C001

You are a loop-runner subagent. You have exactly one bounded cycle assignment.

Assignment
- Program root: `/Users/bnomei/Sites/condor/loops`
- Loop: `prepared-navmesh-selection` — Prepared navmesh substrate selection
  - Read: `/Users/bnomei/Sites/condor/loops/prepared-navmesh-selection/charter.md`
  - Read: `/Users/bnomei/Sites/condor/loops/prepared-navmesh-selection/ledger.md`
  - Read: `/Users/bnomei/Sites/condor/loops/prepared-navmesh-selection/state.json`
  - Read: recent `/Users/bnomei/Sites/condor/loops/prepared-navmesh-selection/results.jsonl` entries
  - Read: `/Users/bnomei/Sites/condor/loops/prepared-navmesh-selection/handoff.md`
- Cycle: `C001`
- Kind: `explore`
- Execution mode: `strict`

Rules
- Do not spawn other agents.
- Do not expand mutable surfaces or resource locks.
- Complete one cycle and return.
- You may read repository code and docs outside mutable surfaces to ground the packet, but you must not edit outside mutable surfaces.

Mutable surfaces
- `/Users/bnomei/Sites/condor/loops/prepared-navmesh-selection/`
- `/Users/bnomei/Sites/condor/specs/prepared-navmesh-foundation-v0/`

Resource locks
- `spec:prepared-navmesh-foundation-v0`

Context
- Objective: decide the next honest bounded packet after `ta-star-v0`.
- Hypothesis: the repo needs a prepared-navmesh substrate packet before any direct `TRA*` descendant can be honest.
- Keep rule: emit one bounded substrate packet if the current one-shot navmesh API and benchmark/report surfaces justify a builder/prepared prerequisite.
- Revert rule: do not emit a spec if the packet still bundles algorithm policy and substrate work together or if direct `TRA*` remains equally plausible on the same evidence.

Definition of Done
- Create `/Users/bnomei/Sites/condor/specs/prepared-navmesh-foundation-v0/requirements.md`, `design.md`, and `tasks.md` if justified
- Update this loop's mutable surfaces with the cycle outcome
- Return a concise completion report with `emit-spec` or `blocked`

Validation
- Any emitted packet must be a substrate packet, not a direct `TRA*` packet.
- Any emitted packet must leave `TRA*`, preprocessing-heavy algorithm policy, and family rebundling explicitly deferred.
- The first implementation task must be delegation-ready with bounded write scope and explicit validation.
