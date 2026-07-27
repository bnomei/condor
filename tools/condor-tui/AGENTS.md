# Condor TUI

## Mission

Provide a private, publish=false Ratatui chrome kit shared by Condor lab tools:
theme tones, key-binding footers, list nav helpers, terminal session lifecycle,
and text truncation. Domain truth (LDtk, solvers, catalogs, canvas heat) stays
in the owning tool packages.

## Scope

`theme`, `keymap`, `nav`, `terminal`, and `text` modules only. Immediate-mode
helpers over ratatui + crossterm; no async runtime, no domain adapters.

## Do

- Keep zero local Condor package dependencies.
- Pin ratatui/crossterm/unicode-width with the lab tools.
- Prefer named ANSI colors for shared chrome; leave Color::Rgb heat to path-lab.
- Export suspend/resume on TerminalSession for path-lab external editor only.
- Leave poll Duration ownership to each tool's event loop.

## Do not

- Do not depend on path-lab, lab, bench, harness, or domain crates.
- Do not re-export domain widgets or own Frame layout shells for tools.
- Do not adopt ListNav as the source of truth for tool selection indices.
- Do not ship KeyedResource, search debounce, property browsers, or modal
  picker filter state in this package's current surface.
- Do not publish or place under crates/*.

## Validation

- `cargo test -p condor-tui`
- `cargo clippy -p condor-tui --all-targets --all-features -- -D warnings`
- `just architecture-check-package condor-tui`

## Related

Root `AGENTS.md`, `CONTRIBUTING.md`, `scripts/architecture-check.py`,
`tools/condor-lab`, `tools/condor-path-lab`.

## Escalate when

A change would add Condor domain deps, async chrome, a public crate surface,
lab↔path-lab edges, or move canvas/solver/catalog ownership into this kit.
