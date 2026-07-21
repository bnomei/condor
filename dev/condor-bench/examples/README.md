# Developer Tools & Governance Examples

Infrastructure, measurement, and governance tools for CONDOR maintainers and contributors.

## Tool Categories

### Capture Tools (capture_*.rs)
Extract and record benchmarking data, performance metrics, and system state.
- Used by the CONDOR development team for measurement and analysis
- Typically integrated into CI/CD pipelines or manual measurement workflows

### Seed Tools (seed_*.rs)
Generate and populate test datasets, scenarios, and fixtures for reproducible benchmarking.

### Analysis Tools (compare_*.rs)
Compare benchmark results, performance baselines, and regression detection.

### Evaluation Tools (evaluate_*.rs)
Assess system behavior, correctness, and performance against criteria.

### Reporting Tools (summarize_*.rs)
Aggregate and present benchmarking results, progress summaries, and metrics.

## Usage

These tools are primarily used by the CONDOR maintainers. They integrate with:
- Automated benchmark runs in CI/CD
- Manual measurement campaigns
- Regression testing and performance tracking

For user-facing examples, see **examples/** in the repository root.

## Contributing

To add a new governance tool:
1. Create a new `.rs` file following the naming convention (capture_, seed_, compare_, etc.)
2. Ensure it integrates with the existing condor-bench infrastructure
3. Document its purpose in this README
4. Submit a PR with documentation
