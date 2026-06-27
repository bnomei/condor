//! Criterion `estimates.json` coverage resolver for benchmark capture.
//!
//! Given a list of benchmark ids, maps each id to exactly one
//! `target/criterion/<dir>/new/estimates.json` under `criterion_root`.
//!
//! # Filesystem boundary
//!
//! Reads only under `criterion_root`. Does not run `cargo bench` or write files.
//!
//! # Identity contract
//!
//! Resolution order per `benchmark_id`:
//!
//! 1. Exact directory: `benchmark_id` with `/` replaced by `_`.
//! 2. Truncated-prefix scan: directory name is a strict prefix of the expected
//!    name (must contain `_`), and `new/benchmark.json` has `full_id` equal to
//!    `benchmark_id`.
//!
//! Errors when coverage is incomplete, multiple candidates match, or two ids
//! resolve to the same `estimates.json` path.

use std::{
    collections::BTreeMap,
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

/// One benchmark id paired with its resolved Criterion estimates path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCriterionBenchmark {
    pub benchmark_id: String,
    pub estimates_path: PathBuf,
}

/// Expected estimates path for a benchmark id that could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingCriterionArtifact {
    pub benchmark_id: String,
    pub expected_path: PathBuf,
}

/// Coverage resolution failure with enough context to rerun the right benches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CriterionCoverageError {
    Missing {
        criterion_root: PathBuf,
        missing: Vec<MissingCriterionArtifact>,
        rerun_hint: String,
    },
    Ambiguous {
        benchmark_id: String,
        candidates: Vec<PathBuf>,
    },
    DuplicateEstimatePath {
        estimates_path: PathBuf,
        benchmark_ids: Vec<String>,
    },
    ReadDir {
        criterion_root: PathBuf,
        message: String,
    },
}

impl fmt::Display for CriterionCoverageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing {
                criterion_root,
                missing,
                rerun_hint,
            } => {
                writeln!(
                    f,
                    "missing Criterion estimates under '{}':",
                    criterion_root.display()
                )?;
                for artifact in missing {
                    writeln!(
                        f,
                        "- {} -> {}",
                        artifact.benchmark_id,
                        artifact.expected_path.display()
                    )?;
                }
                write!(f, "rerun hint: {rerun_hint}")
            }
            Self::Ambiguous {
                benchmark_id,
                candidates,
            } => {
                writeln!(
                    f,
                    "resolved multiple Criterion estimate directories for '{benchmark_id}':"
                )?;
                for candidate in candidates {
                    writeln!(f, "- {}", candidate.display())?;
                }
                Ok(())
            }
            Self::DuplicateEstimatePath {
                estimates_path,
                benchmark_ids,
            } => {
                writeln!(
                    f,
                    "resolved the same Criterion estimates path for multiple benchmarks:"
                )?;
                writeln!(f, "- {}", estimates_path.display())?;
                for benchmark_id in benchmark_ids {
                    writeln!(f, "- {benchmark_id}")?;
                }
                Ok(())
            }
            Self::ReadDir {
                criterion_root,
                message,
            } => write!(
                f,
                "failed to inspect Criterion root '{}': {message}",
                criterion_root.display()
            ),
        }
    }
}

impl Error for CriterionCoverageError {}

/// Resolves `benchmark_ids` to Criterion estimate paths in input order.
///
/// `algorithm` is used only for multi-missing rerun hints (e.g. `cargo bench
/// --bench baseline '<algorithm>/'`).
pub fn resolve_estimate_coverage(
    criterion_root: &Path,
    algorithm: &str,
    benchmark_ids: impl IntoIterator<Item = String>,
) -> Result<Vec<ResolvedCriterionBenchmark>, CriterionCoverageError> {
    let benchmark_ids = benchmark_ids.into_iter().collect::<Vec<_>>();
    let mut resolved = Vec::with_capacity(benchmark_ids.len());
    let mut missing = Vec::new();

    if !criterion_root.exists() {
        for benchmark_id in &benchmark_ids {
            missing.push(MissingCriterionArtifact {
                benchmark_id: benchmark_id.clone(),
                expected_path: exact_estimates_path(criterion_root, benchmark_id),
            });
        }

        return Err(CriterionCoverageError::Missing {
            criterion_root: criterion_root.to_path_buf(),
            rerun_hint: rerun_hint(algorithm, &missing),
            missing,
        });
    }

    for benchmark_id in benchmark_ids {
        match resolve_estimates_path(criterion_root, &benchmark_id)? {
            Some(estimates_path) => resolved.push(ResolvedCriterionBenchmark {
                benchmark_id,
                estimates_path,
            }),
            None => missing.push(MissingCriterionArtifact {
                expected_path: exact_estimates_path(criterion_root, &benchmark_id),
                benchmark_id,
            }),
        }
    }

    if missing.is_empty() {
        reject_duplicate_estimate_paths(&resolved)?;
        Ok(resolved)
    } else {
        Err(CriterionCoverageError::Missing {
            criterion_root: criterion_root.to_path_buf(),
            rerun_hint: rerun_hint(algorithm, &missing),
            missing,
        })
    }
}

fn reject_duplicate_estimate_paths(
    resolved: &[ResolvedCriterionBenchmark],
) -> Result<(), CriterionCoverageError> {
    let mut benchmark_ids_by_path: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for benchmark in resolved {
        benchmark_ids_by_path
            .entry(benchmark.estimates_path.clone())
            .or_default()
            .push(benchmark.benchmark_id.clone());
    }

    for (estimates_path, benchmark_ids) in benchmark_ids_by_path {
        if benchmark_ids.len() > 1 {
            return Err(CriterionCoverageError::DuplicateEstimatePath {
                estimates_path,
                benchmark_ids,
            });
        }
    }

    Ok(())
}

fn resolve_estimates_path(
    criterion_root: &Path,
    benchmark_id: &str,
) -> Result<Option<PathBuf>, CriterionCoverageError> {
    let exact_path = exact_estimates_path(criterion_root, benchmark_id);
    if exact_path.exists() {
        return Ok(Some(exact_path));
    }

    let expected_name = criterion_directory_name(benchmark_id);

    let entries =
        fs::read_dir(criterion_root).map_err(|error| CriterionCoverageError::ReadDir {
            criterion_root: criterion_root.to_path_buf(),
            message: error.to_string(),
        })?;
    let mut matches = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|error| CriterionCoverageError::ReadDir {
            criterion_root: criterion_root.to_path_buf(),
            message: error.to_string(),
        })?;
        let file_type = entry
            .file_type()
            .map_err(|error| CriterionCoverageError::ReadDir {
                criterion_root: criterion_root.to_path_buf(),
                message: error.to_string(),
            })?;
        if !file_type.is_dir() {
            continue;
        }

        let directory_name = entry.file_name();
        let directory_name = directory_name.to_string_lossy();
        if !is_truncated_prefix_directory(&expected_name, directory_name.as_ref()) {
            continue;
        }

        let candidate_dir = entry.path().join("new");
        let candidate_path = candidate_dir.join("estimates.json");
        if candidate_path.exists()
            && criterion_benchmark_identity_matches(&candidate_dir, benchmark_id)
        {
            matches.push(candidate_path);
        }
    }

    match matches.len() {
        0 => Ok(None),
        1 => Ok(matches.pop()),
        _ => Err(CriterionCoverageError::Ambiguous {
            benchmark_id: benchmark_id.to_string(),
            candidates: matches,
        }),
    }
}

fn exact_estimates_path(criterion_root: &Path, benchmark_id: &str) -> PathBuf {
    criterion_root
        .join(criterion_directory_name(benchmark_id))
        .join("new")
        .join("estimates.json")
}

fn criterion_directory_name(benchmark_id: &str) -> String {
    benchmark_id.replace('/', "_")
}

#[derive(Debug, Deserialize)]
struct CriterionBenchmarkIdentity {
    full_id: String,
}

fn criterion_benchmark_identity_matches(candidate_dir: &Path, benchmark_id: &str) -> bool {
    let Ok(raw) = fs::read_to_string(candidate_dir.join("benchmark.json")) else {
        return false;
    };
    let Ok(identity) = serde_json::from_str::<CriterionBenchmarkIdentity>(&raw) else {
        return false;
    };

    identity.full_id == benchmark_id
}

fn is_truncated_prefix_directory(expected_name: &str, directory_name: &str) -> bool {
    if directory_name.len() >= expected_name.len() {
        return false;
    }
    if !directory_name.contains('_') {
        return false;
    }
    let Some(remainder) = expected_name.strip_prefix(directory_name) else {
        return false;
    };
    remainder.starts_with('_')
}

fn rerun_hint(algorithm: &str, missing: &[MissingCriterionArtifact]) -> String {
    if missing.len() == 1 {
        return format!("cargo bench --bench baseline '{}'", missing[0].benchmark_id);
    }

    format!("cargo bench --bench baseline '{algorithm}/'")
}

#[cfg(test)]
mod tests {
    use super::{CriterionCoverageError, resolve_estimate_coverage};
    use std::{
        env, fs,
        path::{Path, PathBuf},
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

    #[test]
    fn resolves_complete_coverage_in_input_order() {
        let root = fresh_temp_dir("complete");
        write_estimates(&root, "bfs/corpus-a", None);
        write_estimates(&root, "bfs/corpus-b", None);

        let resolved = resolve_estimate_coverage(
            &root,
            "bfs",
            vec!["bfs/corpus-a".to_string(), "bfs/corpus-b".to_string()],
        )
        .expect("coverage should resolve");

        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].benchmark_id, "bfs/corpus-a");
        assert_eq!(resolved[1].benchmark_id, "bfs/corpus-b");
        assert!(
            resolved[0]
                .estimates_path
                .ends_with("bfs_corpus-a/new/estimates.json")
        );
        assert!(
            resolved[1]
                .estimates_path
                .ends_with("bfs_corpus-b/new/estimates.json")
        );

        cleanup_temp_dir(&root);
    }

    #[test]
    fn reports_missing_coverage_with_single_benchmark_rerun_hint() {
        let root = fresh_temp_dir("single-missing");
        write_estimates(&root, "bfs/corpus-a", None);

        let error = resolve_estimate_coverage(
            &root,
            "bfs",
            vec!["bfs/corpus-a".to_string(), "bfs/corpus-b".to_string()],
        )
        .expect_err("one benchmark should be missing");

        match error {
            CriterionCoverageError::Missing {
                missing,
                rerun_hint,
                ..
            } => {
                assert_eq!(missing.len(), 1);
                assert_eq!(missing[0].benchmark_id, "bfs/corpus-b");
                assert!(
                    missing[0]
                        .expected_path
                        .ends_with("bfs_corpus-b/new/estimates.json")
                );
                assert_eq!(rerun_hint, "cargo bench --bench baseline 'bfs/corpus-b'");
            }
            other => panic!("expected missing coverage error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn reports_algorithm_scoped_rerun_hint_for_multiple_missing_benchmarks() {
        let root = fresh_temp_dir("multiple-missing");

        let error = resolve_estimate_coverage(
            &root,
            "jump-point-search",
            vec![
                "jump-point-search/corpus-a".to_string(),
                "jump-point-search/corpus-b".to_string(),
            ],
        )
        .expect_err("both benchmarks should be missing");

        match error {
            CriterionCoverageError::Missing {
                missing,
                rerun_hint,
                ..
            } => {
                assert_eq!(missing.len(), 2);
                assert_eq!(
                    rerun_hint,
                    "cargo bench --bench baseline 'jump-point-search/'"
                );
            }
            other => panic!("expected missing coverage error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn resolves_truncated_criterion_directory_names() {
        let root = fresh_temp_dir("truncated");
        write_estimates(
            &root,
            "rectangular-symmetry-reduction/corpus/synthetic-rooms/some-very-long-scenario-name",
            Some("rectangular-symmetry-reduction_corpus"),
        );

        let resolved = resolve_estimate_coverage(
            &root,
            "rectangular-symmetry-reduction",
            vec![
                "rectangular-symmetry-reduction/corpus/synthetic-rooms/some-very-long-scenario-name"
                    .to_string(),
            ],
        )
        .expect("truncated directory should still resolve");

        assert_eq!(resolved.len(), 1);
        assert!(
            resolved[0]
                .estimates_path
                .ends_with("rectangular-symmetry-reduction_corpus/new/estimates.json")
        );

        cleanup_temp_dir(&root);
    }

    #[test]
    fn reports_missing_when_truncated_identity_matches_only_one_benchmark() {
        let root = fresh_temp_dir("truncated-duplicate");
        write_estimates(
            &root,
            "rectangular-symmetry-reduction/corpus/synthetic-rooms/first-scenario",
            Some("rectangular-symmetry-reduction_corpus"),
        );

        let error = resolve_estimate_coverage(
            &root,
            "rectangular-symmetry-reduction",
            vec![
                "rectangular-symmetry-reduction/corpus/synthetic-rooms/first-scenario".to_string(),
                "rectangular-symmetry-reduction/corpus/synthetic-rooms/second-scenario".to_string(),
            ],
        )
        .expect_err("one truncated directory should not cover multiple benchmarks");

        match error {
            CriterionCoverageError::Missing { missing, .. } => {
                assert_eq!(missing.len(), 1);
                assert_eq!(
                    missing[0].benchmark_id,
                    "rectangular-symmetry-reduction/corpus/synthetic-rooms/second-scenario"
                );
            }
            other => panic!("expected missing coverage error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn rejects_short_group_prefix_directory_for_single_benchmark() {
        let root = fresh_temp_dir("prefix-collision");
        write_estimates(&root, "bfs", None);

        let error = resolve_estimate_coverage(&root, "bfs", vec!["bfs/corpus-a".to_string()])
            .expect_err("short group prefix must not satisfy coverage");

        match error {
            CriterionCoverageError::Missing { missing, .. } => {
                assert_eq!(missing.len(), 1);
                assert_eq!(missing[0].benchmark_id, "bfs/corpus-a");
            }
            other => panic!("expected missing coverage error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn rejects_stale_multi_component_prefix_directory_for_single_benchmark() {
        let root = fresh_temp_dir("multi-component-prefix-collision");
        write_estimates(&root, "bfs/corpus", Some("bfs_corpus"));

        let error = resolve_estimate_coverage(
            &root,
            "bfs",
            vec!["bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128".to_string()],
        )
        .expect_err("stale prefix directory must not satisfy coverage");

        match error {
            CriterionCoverageError::Missing { missing, .. } => {
                assert_eq!(missing.len(), 1);
                assert_eq!(
                    missing[0].benchmark_id,
                    "bfs/corpus/synthetic-chokepoint/corpus-gap-wall-128"
                );
            }
            other => panic!("expected missing coverage error, got {other:?}"),
        }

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
        let path = env::temp_dir().join(format!("condor-benchmark-capture-{label}-{id}"));
        if path.exists() {
            remove_dir_all_if_exists(&path);
        }
        fs::create_dir_all(&path).expect("temp dir should be created");
        path
    }

    fn cleanup_temp_dir(path: &Path) {
        if path.exists() {
            remove_dir_all_if_exists(path);
        }
    }

    fn remove_dir_all_if_exists(path: &Path) {
        if let Err(error) = fs::remove_dir_all(path) {
            assert_eq!(
                error.kind(),
                std::io::ErrorKind::NotFound,
                "temp dir should be removable"
            );
        }
    }
}
