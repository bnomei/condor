//! Emit Path Lab corpus IR v1 on stdout (build-time handoff only).

use std::env;
use std::io::{self, Write};

use condor_harness::path_lab_export::emit_path_lab_corpus;

fn main() {
    let selection: Vec<String> = env::args().skip(1).collect();
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();
    if let Err(e) = emit_path_lab_corpus(&selection, &mut out, &mut err) {
        let _ = writeln!(err, "emit_path_lab_corpus failed: {e}");
        std::process::exit(1);
    }
}
