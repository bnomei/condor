# Loop handoff — tra-star-selection / C001

You are a loop-runner subagent. You have exactly one bounded cycle assignment.

Assignment
- Program root: `/Users/bnomei/Sites/condor/loops`
- Loop: `tra-star-selection` — TRA* descendant selection
  - Read: `/Users/bnomei/Sites/condor/loops/tra-star-selection/charter.md`
  - Read: `/Users/bnomei/Sites/condor/loops/tra-star-selection/ledger.md`
  - Read: `/Users/bnomei/Sites/condor/loops/tra-star-selection/state.json`
  - Read: recent `/Users/bnomei/Sites/condor/loops/tra-star-selection/results.jsonl` entries
  - Read: `/Users/bnomei/Sites/condor/loops/tra-star-selection/handoff.md`
- Cycle: `C001`
- Kind: `explore`
- Execution mode: `strict`

Rules
- Do not spawn other agents.
- Do not expand mutable surfaces or resource locks.
- Complete one cycle and return.
- You may read repository code and docs outside mutable surfaces to ground the packet, but you must not edit outside mutable surfaces.

Mutable surfaces
- `/Users/bnomei/Sites/condor/loops/tra-star-selection/`
- `/Users/bnomei/Sites/condor/specs/tra-star-v0/`

Resource locks
- `spec:tra-star-v0`

Context
- Objective: decide the next honest bounded descendant after `prepared-navmesh-foundation-v0`.
- Hypothesis: the prepared substrate now makes one bounded `TRA*` packet implementation-ready.
- Keep rule: emit one bounded descendant packet if the new prepared substrate cleanly carries the preprocessing-aware requirements.
- Revert rule: do not emit a spec if direct `TRA*` still bundles multiple preprocessing-heavy policies together or if the repo still needs another substrate/policy narrowing step.

Definition of Done
- Create `/Users/bnomei/Sites/condor/specs/tra-star-v0/requirements.md`, `design.md`, and `tasks.md` if justified
- Update this loop's mutable surfaces with the cycle outcome
- Return a concise completion report with `emit-spec` or `blocked`

Validation
- Any emitted packet must sit on top of `prepared-navmesh-foundation-v0`, not replace it.
- Any emitted packet must leave family rebundling and unrelated preprocessing-heavy policy choices explicitly deferred.
- The first implementation task must be delegation-ready with bounded write scope and explicit validation.
