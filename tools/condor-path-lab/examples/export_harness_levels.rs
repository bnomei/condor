//! Path Lab corpus consumer: stage/check only (no publish).
//!
//! Reads IR v1 JSONL from stdin. Never opens IR as a TUI scenario document.

use std::env;
use std::io::{self, BufReader};
use std::path::PathBuf;
use std::process;

use condor_path_lab::corpus::{
    PrimaryFamily, accept_family, corpus_root, parse_stream, stage_from_stream, trees_equal,
};

fn main() {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "stage".into());
    match cmd.as_str() {
        "stage" => {
            let staging = args.next().map(PathBuf::from);
            let mut stdin = BufReader::new(io::stdin().lock());
            let stream = match parse_stream(&mut stdin) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("export_harness_levels stage: stream error: {e}");
                    process::exit(1);
                }
            };
            match stage_from_stream(&stream, staging) {
                Ok(result) => {
                    println!("{}", result.staging_dir.display());
                    eprintln!(
                        "staged families={:?} digest={}",
                        result
                            .family_dirs
                            .keys()
                            .map(|f| f.as_str())
                            .collect::<Vec<_>>(),
                        result.stream_digest
                    );
                }
                Err(e) => {
                    eprintln!("export_harness_levels stage failed: {e}");
                    process::exit(1);
                }
            }
        }
        "check" => {
            let staging = PathBuf::from(args.next().expect("staging dir"));
            let family = args.next().unwrap_or_else(|| "all".into());
            let dest = corpus_root();
            if family == "all" {
                for fam in PrimaryFamily::ALL {
                    let s = staging.join(fam.as_str());
                    let d = dest.join(fam.as_str());
                    if !s.exists() && !d.exists() {
                        continue;
                    }
                    match trees_equal(&s, &d) {
                        Ok(true) => eprintln!("check ok {}", fam.as_str()),
                        Ok(false) => {
                            eprintln!("check mismatch {}", fam.as_str());
                            process::exit(1);
                        }
                        Err(e) => {
                            eprintln!("check error {}: {e}", fam.as_str());
                            process::exit(1);
                        }
                    }
                }
            } else {
                let fam = parse_family(&family);
                match trees_equal(&staging.join(fam.as_str()), &dest.join(fam.as_str())) {
                    Ok(true) => eprintln!("check ok {family}"),
                    Ok(false) => {
                        eprintln!("check mismatch {family}");
                        process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("check error: {e}");
                        process::exit(1);
                    }
                }
            }
        }
        "accept" => {
            let staging = PathBuf::from(args.next().expect("staging dir"));
            let family = parse_family(&args.next().expect("family"));
            if let Err(e) = accept_family(&staging, family, &corpus_root()) {
                eprintln!("accept failed: {e}");
                process::exit(1);
            }
            eprintln!("accepted {}", family.as_str());
        }
        "publish" | "--publish" => {
            eprintln!("export_harness_levels: publish is forbidden on the streamed writer");
            process::exit(2);
        }
        other => {
            eprintln!("unknown command {other}; use stage|check|accept");
            process::exit(1);
        }
    }
}

fn parse_family(s: &str) -> PrimaryFamily {
    match s {
        "grid" => PrimaryFamily::Grid,
        "any-angle" => PrimaryFamily::AnyAngle,
        "polygon" => PrimaryFamily::Polygon,
        "navmesh" => PrimaryFamily::Navmesh,
        "mapf" => PrimaryFamily::Mapf,
        "replanning" => PrimaryFamily::Replanning,
        other => {
            eprintln!("unknown family {other}");
            process::exit(1);
        }
    }
}
