//! Capture Criterion estimates into Condor's benchmark report artifact format.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    condor_bench::capture_benchmark_report::run_capture_cli()
}
