//! Write a JSON report for one pack and algorithm (default: `uniform bfs`).
//! Timed captures pair existing Criterion estimates with fresh solver results.
//! A trailing output path overrides the default under `target/condor/reports/`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    condor_bench::capture_benchmark_report::run_capture_cli()
}
