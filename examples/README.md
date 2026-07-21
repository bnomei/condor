# Examples

User-facing example programs demonstrating CONDOR pathfinding capabilities.

## Examples in This Directory

Each example is a complete, runnable demonstration of CONDOR features:

- **quickstart_suite.rs** — Quick start guide demonstrating basic API usage
- **inspect_*.rs** — Introspection examples showing how to analyze pathfinding internals
- **solver_portfolio_*.rs** — Portfolio examples demonstrating multi-solver selection strategies

## Developer Tools

Development and infrastructure tools (capture, seed, analysis, evaluation) have been moved to:

- **dev/condor-bench/examples/** — Governance, measurement, and analysis tools for CONDOR maintainers

## Running Examples

Each example can be run independently. Refer to the repository's main README for build and execution instructions.

## Contributing Examples

To add a new user example:

1. Create a new `.rs` file in this directory following the naming convention
2. Ensure it compiles and runs successfully
3. Document its purpose in this README
4. Submit a PR with the new example
