//! Match benchmark IDs to Criterion estimates on disk before assembling a report.
//!
//! Criterion can truncate or disambiguate directory names. The resolver checks
//! that `new/estimates.json` exists and reads `full_id` from the adjacent
//! `benchmark.json`. It does not parse the estimates or check when they were made.

use std::{
    collections::BTreeMap,
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use serde::Deserialize;

use crate::any_angle_report::CaptureEnvironment;

/// Records the capture host, not necessarily the host that ran Criterion.
///
/// Probes Git HEAD, the rustc version and host triple, and the CPU model
/// (`/proc/cpuinfo` on Linux, `sysctl` on macOS). The optional candidate
/// revision comes from `CONDOR_CANDIDATE_GIT_REVISION`. Failed probes yield `None`.
#[must_use]
pub fn capture_environment(corpus_version: &str) -> CaptureEnvironment {
    let baseline_git_revision = git_revision();
    let candidate_git_revision = env::var("CONDOR_CANDIDATE_GIT_REVISION")
        .ok()
        .filter(|revision| !revision.trim().is_empty());

    CaptureEnvironment {
        baseline_git_revision,
        candidate_git_revision,
        rust_toolchain: command_stdout(&["rustc", "--version"]),
        target_triple: rustc_target_triple(),
        cpu_model: cpu_model(),
        corpus_version: corpus_version.to_string(),
    }
}

fn git_revision() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let revision = String::from_utf8(output.stdout).ok()?;
    let revision = revision.trim();
    if revision.is_empty() {
        None
    } else {
        Some(revision.to_string())
    }
}

fn rustc_target_triple() -> Option<String> {
    let output = Command::new("rustc").args(["-vV"]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    stdout.lines().find_map(|line| {
        line.strip_prefix("host: ")
            .map(|triple| triple.trim().to_string())
    })
}

fn cpu_model() -> Option<String> {
    if cfg!(target_os = "macos") {
        return command_stdout(&["sysctl", "-n", "machdep.cpu.brand_string"]);
    }
    if cfg!(target_os = "linux") {
        let cpuinfo = fs::read_to_string("/proc/cpuinfo").ok()?;
        for line in cpuinfo.lines() {
            if let Some(model) = line.strip_prefix("model name\t: ") {
                return Some(model.trim().to_string());
            }
        }
    }
    None
}

fn command_stdout(command: &[&str]) -> Option<String> {
    let (program, args) = command.split_first()?;
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let stdout = stdout.trim();
    if stdout.is_empty() {
        None
    } else {
        Some(stdout.to_string())
    }
}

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

/// Failure to identify a distinct estimates path for each requested benchmark.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CriterionCoverageError {
    #[error("{}", render_missing(.criterion_root, .missing, .rerun_hint))]
    Missing {
        criterion_root: PathBuf,
        missing: Vec<MissingCriterionArtifact>,
        rerun_hint: String,
    },
    #[error("{}", render_ambiguous(.benchmark_id, .candidates))]
    Ambiguous {
        benchmark_id: String,
        candidates: Vec<PathBuf>,
    },
    #[error("{}", render_duplicate(.estimates_path, .benchmark_ids))]
    DuplicateEstimatePath {
        estimates_path: PathBuf,
        benchmark_ids: Vec<String>,
    },
    #[error("failed to inspect Criterion root '{}': {source}", criterion_root.display())]
    ReadDir {
        criterion_root: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to read Criterion benchmark identity '{}': {source}", path.display())]
    ReadIdentity {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to parse Criterion benchmark identity '{}': {source}", path.display())]
    ParseIdentity {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

fn render_missing(
    criterion_root: &Path,
    missing: &[MissingCriterionArtifact],
    rerun_hint: &str,
) -> String {
    let mut rendered = format!(
        "missing Criterion estimates under '{}':\n",
        criterion_root.display()
    );
    for artifact in missing {
        rendered.push_str(&format!(
            "- {} -> {}\n",
            artifact.benchmark_id,
            artifact.expected_path.display()
        ));
    }
    rendered.push_str(&format!("rerun hint: {rerun_hint}"));
    rendered
}

fn render_ambiguous(benchmark_id: &str, candidates: &[PathBuf]) -> String {
    let mut rendered =
        format!("resolved multiple Criterion estimate directories for '{benchmark_id}':\n");
    for candidate in candidates {
        rendered.push_str(&format!("- {}\n", candidate.display()));
    }
    rendered
}

fn render_duplicate(estimates_path: &Path, benchmark_ids: &[String]) -> String {
    let mut rendered =
        "resolved the same Criterion estimates path for multiple benchmarks:\n".to_string();
    rendered.push_str(&format!("- {}\n", estimates_path.display()));
    for benchmark_id in benchmark_ids {
        rendered.push_str(&format!("- {benchmark_id}\n"));
    }
    rendered
}

/// Resolves `benchmark_ids` to Criterion estimate paths in input order.
///
/// Checks the directory formed by replacing `/` with `_` in each ID, then
/// scans the other immediate subdirectories of `criterion_root`. A second
/// matching `full_id` with estimates makes the result ambiguous.
/// `benchmark_command` selects the recipe and pack that register these IDs.
///
/// # Errors
///
/// Returns [`CriterionCoverageError`] when coverage is missing or ambiguous,
/// multiple benchmark ids resolve to one estimates file, or the Criterion
/// directory or a benchmark identity cannot be read or parsed.
pub fn resolve_estimate_coverage(
    criterion_root: &Path,
    benchmark_command: &str,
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
            rerun_hint: rerun_hint(benchmark_command, &missing),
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
            rerun_hint: rerun_hint(benchmark_command, &missing),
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
    let mut matches = Vec::new();
    if exact_path.exists() {
        let exact_candidate_dir = exact_path
            .parent()
            .expect("an estimates path always has a parent directory");
        if criterion_benchmark_identity_matches(exact_candidate_dir, benchmark_id)? {
            matches.push(exact_path.clone());
        }
    }

    // An exact match must not hide a second copy under a truncated or `_N` name.
    let entries =
        fs::read_dir(criterion_root).map_err(|error| CriterionCoverageError::ReadDir {
            criterion_root: criterion_root.to_path_buf(),
            source: error,
        })?;
    for entry in entries {
        let entry = entry.map_err(|error| CriterionCoverageError::ReadDir {
            criterion_root: criterion_root.to_path_buf(),
            source: error,
        })?;
        let file_type = entry
            .file_type()
            .map_err(|error| CriterionCoverageError::ReadDir {
                criterion_root: criterion_root.to_path_buf(),
                source: error,
            })?;
        if !file_type.is_dir() {
            continue;
        }

        let candidate_dir = entry.path().join("new");
        let candidate_path = candidate_dir.join("estimates.json");
        if candidate_path != exact_path
            && candidate_path.exists()
            && criterion_benchmark_identity_matches(&candidate_dir, benchmark_id)?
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

fn criterion_benchmark_identity_matches(
    candidate_dir: &Path,
    benchmark_id: &str,
) -> Result<bool, CriterionCoverageError> {
    let path = candidate_dir.join("benchmark.json");
    let raw = fs::read_to_string(&path).map_err(|source| CriterionCoverageError::ReadIdentity {
        path: path.clone(),
        source,
    })?;
    let identity = serde_json::from_str::<CriterionBenchmarkIdentity>(&raw).map_err(|source| {
        CriterionCoverageError::ParseIdentity {
            path: path.clone(),
            source,
        }
    })?;

    Ok(identity.full_id == benchmark_id)
}

fn rerun_hint(command: &str, missing: &[MissingCriterionArtifact]) -> String {
    let Some(first) = missing.first() else {
        return command.to_owned();
    };
    let id = &first.benchmark_id;
    if missing.len() == 1
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
    {
        return format!("{command} -- --exact '{id}'");
    }

    // Prepared measurements can span several phase prefixes in the same lane.
    if let Some(end) = id.find('/') {
        let prefix = &id[..=end];
        if prefix
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_/".contains(&b))
            && missing
                .iter()
                .all(|item| item.benchmark_id.starts_with(prefix))
        {
            return format!("{command} -- '^{prefix}'");
        }
    }
    command.to_owned()
}

#[cfg(test)]
mod tests {
    use super::{CriterionCoverageError, resolve_estimate_coverage};
    use std::error::Error as _;
    use std::{
        env, fs,
        path::{Path, PathBuf},
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);
    const GRID: &str = "just bench-grid-core uniform";

    #[test]
    fn resolves_complete_coverage_in_input_order() {
        let root = fresh_temp_dir("complete");
        write_estimates(&root, "bfs/corpus-a", None);
        write_estimates(&root, "bfs/corpus-b", None);

        let resolved = resolve_estimate_coverage(
            &root,
            GRID,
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
    fn directory_read_failure_preserves_io_source() {
        let root = fresh_temp_dir("read-dir-source");
        let file = root.join("not-a-directory");
        fs::write(&file, "criterion root placeholder").expect("fixture file should be written");

        let error = resolve_estimate_coverage(&file, GRID, vec!["bfs/corpus-a".to_string()])
            .expect_err("a regular file cannot be scanned as a Criterion directory");
        assert!(error.source().is_some());
        match error {
            CriterionCoverageError::ReadDir {
                criterion_root,
                source,
            } => {
                assert_eq!(criterion_root, file);
                assert!(!source.to_string().is_empty());
            }
            other => panic!("expected directory read error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn benchmark_identity_read_failure_preserves_path_and_io_source() {
        let root = fresh_temp_dir("identity-read-source");
        let candidate = root.join("truncated").join("new");
        fs::create_dir_all(candidate.join("benchmark.json"))
            .expect("identity fixture directory should be created");
        fs::write(candidate.join("estimates.json"), "{}")
            .expect("estimates fixture should be written");
        let identity_path = candidate.join("benchmark.json");

        let error = resolve_estimate_coverage(&root, GRID, vec!["bfs/corpus-a".to_string()])
            .expect_err("a directory cannot be read as a benchmark identity document");
        assert!(
            error
                .source()
                .and_then(|source| source.downcast_ref::<std::io::Error>())
                .is_some()
        );
        match error {
            CriterionCoverageError::ReadIdentity { path, .. } => {
                assert_eq!(path, identity_path);
            }
            other => panic!("expected benchmark identity read error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn malformed_benchmark_identity_preserves_path_and_json_source() {
        let root = fresh_temp_dir("identity-json-source");
        let candidate = root.join("truncated").join("new");
        fs::create_dir_all(&candidate).expect("identity fixture directory should be created");
        fs::write(candidate.join("estimates.json"), "{}")
            .expect("estimates fixture should be written");
        let identity_path = candidate.join("benchmark.json");
        fs::write(&identity_path, "{not-json")
            .expect("malformed identity fixture should be written");

        let error = resolve_estimate_coverage(&root, GRID, vec!["bfs/corpus-a".to_string()])
            .expect_err("malformed benchmark identity JSON must be reported");
        assert!(
            error
                .source()
                .and_then(|source| source.downcast_ref::<serde_json::Error>())
                .is_some()
        );
        match error {
            CriterionCoverageError::ParseIdentity { path, .. } => {
                assert_eq!(path, identity_path);
            }
            other => panic!("expected benchmark identity parse error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn malformed_exact_benchmark_identity_preserves_path_and_json_source() {
        let root = fresh_temp_dir("exact-identity-json-source");
        write_estimates(&root, "bfs/corpus-a", None);
        let identity_path = root.join("bfs_corpus-a").join("new").join("benchmark.json");
        fs::write(&identity_path, "{not-json")
            .expect("malformed exact identity fixture should be written");

        let error = resolve_estimate_coverage(&root, GRID, vec!["bfs/corpus-a".to_string()])
            .expect_err("malformed exact benchmark identity JSON must be reported");

        match error {
            CriterionCoverageError::ParseIdentity { path, source } => {
                assert_eq!(path, identity_path);
                assert!(!source.to_string().is_empty());
            }
            other => panic!("expected exact benchmark identity parse error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn reports_missing_coverage_with_single_benchmark_rerun_hint() {
        let root = fresh_temp_dir("single-missing");
        write_estimates(&root, "bfs/corpus-a", None);

        let error = resolve_estimate_coverage(
            &root,
            GRID,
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
                assert_eq!(
                    rerun_hint,
                    "just bench-grid-core uniform -- --exact 'bfs/corpus-b'"
                );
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
            GRID,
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
                    "just bench-grid-core uniform -- '^jump-point-search/'"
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
            GRID,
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
    fn sanitized_directory_collision_requires_matching_full_id() {
        let root = fresh_temp_dir("sanitized-directory-collision");
        write_estimates(&root, "a/b_c", None);

        let error = resolve_estimate_coverage(&root, GRID, vec!["a_b/c".to_string()])
            .expect_err("a colliding sanitized directory must not satisfy another benchmark id");

        match error {
            CriterionCoverageError::Missing { missing, .. } => {
                assert_eq!(missing.len(), 1);
                assert_eq!(missing[0].benchmark_id, "a_b/c");
                assert!(
                    missing[0]
                        .expected_path
                        .ends_with("a_b_c/new/estimates.json")
                );
            }
            other => panic!("expected missing coverage error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn sanitized_directory_collision_scans_for_disambiguated_match() {
        let root = fresh_temp_dir("sanitized-directory-disambiguated");
        write_estimates(&root, "a/b_c", None);
        write_estimates(&root, "a_b/c", Some("a_b_c_2"));

        let resolved = resolve_estimate_coverage(&root, GRID, vec!["a_b/c".to_string()])
            .expect("a disambiguated directory with the matching full id should resolve");

        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].benchmark_id, "a_b/c");
        assert!(
            resolved[0]
                .estimates_path
                .ends_with("a_b_c_2/new/estimates.json")
        );

        cleanup_temp_dir(&root);
    }

    #[test]
    fn sanitized_directory_collision_reports_ambiguous_disambiguated_matches() {
        let root = fresh_temp_dir("sanitized-directory-ambiguous");
        write_estimates(&root, "a/b_c", None);
        write_estimates(&root, "a_b/c", Some("a_b_c_2"));
        write_estimates(&root, "a_b/c", Some("a_b_c_3"));

        let error = resolve_estimate_coverage(&root, GRID, vec!["a_b/c".to_string()])
            .expect_err("multiple matching disambiguated identities must be ambiguous");

        match error {
            CriterionCoverageError::Ambiguous {
                benchmark_id,
                candidates,
            } => {
                assert_eq!(benchmark_id, "a_b/c");
                assert_eq!(candidates.len(), 2);
                assert!(
                    candidates
                        .iter()
                        .any(|path| path.ends_with("a_b_c_2/new/estimates.json"))
                );
                assert!(
                    candidates
                        .iter()
                        .any(|path| path.ends_with("a_b_c_3/new/estimates.json"))
                );
            }
            other => panic!("expected ambiguous coverage error, got {other:?}"),
        }

        cleanup_temp_dir(&root);
    }

    #[test]
    fn exact_and_disambiguated_identity_matches_are_ambiguous() {
        let root = fresh_temp_dir("exact-and-disambiguated-ambiguous");
        write_estimates(&root, "a/b_c", None);
        write_estimates(&root, "a/b_c", Some("a_b_c_2"));

        let error = resolve_estimate_coverage(&root, GRID, vec!["a/b_c".to_string()])
            .expect_err("an exact and disambiguated match must be ambiguous");

        match error {
            CriterionCoverageError::Ambiguous {
                benchmark_id,
                candidates,
            } => {
                assert_eq!(benchmark_id, "a/b_c");
                assert_eq!(candidates.len(), 2);
                assert!(
                    candidates
                        .iter()
                        .any(|path| path.ends_with("a_b_c/new/estimates.json"))
                );
                assert!(
                    candidates
                        .iter()
                        .any(|path| path.ends_with("a_b_c_2/new/estimates.json"))
                );
            }
            other => panic!("expected ambiguous coverage error, got {other:?}"),
        }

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
            GRID,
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

        let error = resolve_estimate_coverage(&root, GRID, vec!["bfs/corpus-a".to_string()])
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
            GRID,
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
