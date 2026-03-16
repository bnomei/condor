# Charter -- partial-path-return-surface-selection

Objective:
- define one honest bounded packet boundary for partial-path or fallback
  return-surface work on the landed interpolated replanning lane

Loop kind:
- explore

Mutable surfaces:
- `docs/`
- `specs/`
- `loops/partial-path-return-surface-selection/`

Fixed surfaces:
- `src/`
- `tests/`
- `examples/`
- `fixtures/`

Evaluator:
- repo-grounded boundedness check across the current control-plane evidence

Success metric:
- one concrete bounded packet can be named without inventing semantics beyond
  what the current control plane already supports

Baseline source:
- `docs/grand-plan-v1.md`
- `loops/grand-plan-integration/`
- `specs/index.md`
- `specs/_handoff.md`

Keep/revert rule:
- keep the loop blocked if the repo still documents only a broader
  return-surface decision instead of one concrete packet boundary

Promotion gate:
- emit exactly one spec only if the packet boundary is concrete enough to
  write bounded requirements, design, and task scope without guessing

Stop conditions:
- one cycle only for this assignment
- stop immediately after either `emit-spec` or `blocked`

Resource locks:
- none

Emit-spec-if rules:
- emit a spec only if one concrete partial-path or fallback return-surface
  slice is explicitly defensible from current repo evidence
