use condor_bench::capture::{CriterionCoverageError, resolve_estimate_coverage};
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[test]
fn missing_capture_lists_benchmark_ids_and_rerun_hint() {
    let root = fresh_temp_dir("integration-missing");
    write_estimates(&root, "astar/corpus-density-48", None);

    let error = resolve_estimate_coverage(
        &root,
        "astar",
        vec![
            "astar/corpus-density-48".to_string(),
            "astar/corpus-rooms-84x60".to_string(),
        ],
    )
    .expect_err("coverage should fail");

    match error {
        CriterionCoverageError::Missing {
            missing,
            rerun_hint,
            ..
        } => {
            assert_eq!(missing.len(), 1);
            assert_eq!(missing[0].benchmark_id, "astar/corpus-rooms-84x60");
            assert_eq!(
                rerun_hint,
                "cargo bench --bench baseline 'astar/corpus-rooms-84x60'"
            );
            let rendered = format!(
                "{}",
                CriterionCoverageError::Missing {
                    criterion_root: root.clone(),
                    missing,
                    rerun_hint,
                }
            );
            assert!(rendered.contains("astar/corpus-rooms-84x60"));
            assert!(
                rendered.contains(
                    "rerun hint: cargo bench --bench baseline 'astar/corpus-rooms-84x60'"
                )
            );
        }
        other => panic!("expected missing coverage error, got {other:?}"),
    }

    cleanup_temp_dir(&root);
}

#[test]
fn complete_capture_coverage_resolves_expected_paths() {
    let root = fresh_temp_dir("integration-complete");
    write_estimates(&root, "bfs/corpus-density-48", None);
    // Criterion can shorten the directory name; `benchmark.json` retains the full ID.
    write_estimates(
        &root,
        "bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128",
        Some("bfs_corpus"),
    );

    let resolved = resolve_estimate_coverage(
        &root,
        "bfs",
        vec![
            "bfs/corpus-density-48".to_string(),
            "bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128".to_string(),
        ],
    )
    .expect("coverage should resolve");

    assert_eq!(resolved.len(), 2);
    assert!(
        resolved[0]
            .estimates_path
            .ends_with("bfs_corpus-density-48/new/estimates.json")
    );
    assert!(
        resolved[1]
            .estimates_path
            .ends_with("bfs_corpus/new/estimates.json")
    );

    cleanup_temp_dir(&root);
}

fn write_estimates(root: &Path, benchmark_id: &str, directory_override: Option<&str>) {
    let owned_name;
    let directory_name = match directory_override {
        Some(name) => name,
        None => {
            owned_name = benchmark_id.replace('/', "_");
            &owned_name
        }
    };
    let path = root.join(directory_name).join("new");
    fs::create_dir_all(&path).expect("estimate dir should be created");
    fs::write(path.join("estimates.json"), "{}").expect("estimates file should be written");
    fs::write(
        path.join("benchmark.json"),
        format!(r#"{{"full_id":"{benchmark_id}"}}"#),
    )
    .expect("benchmark identity file should be written");
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let path = env::temp_dir().join(format!("condor-benchmark-capture-test-{label}-{id}"));
    if path.exists() {
        fs::remove_dir_all(&path).expect("temp dir should be removable");
    }
    fs::create_dir_all(&path).expect("temp dir should be created");
    path
}

fn cleanup_temp_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("temp dir should be removable");
    }
}
