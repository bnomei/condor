//! Check `correctness-corpus.toml` against the any-angle visibility graph oracle.
//!
//! The default check fails on reachability or cost mismatches without writing.
//! `--write` validates the original witnesses and the regenerated temporary
//! file before replacing the checked-in harness manifest. Regeneration must
//! preserve the pack ID and ordered scenario IDs. Both modes fail if the
//! oracle reports no path for a scenario marked reachable.

use std::env;
use std::fs;
use std::path::PathBuf;

use condor::{AnyAnglePath, AnyAngleSearchRequest, Grid, Point, grid::Cell, polygonal::Point2};
use condor_grid::any_angle::exact_oracle_v0::{AnyAngleVisibilityGraphOracle, approximately_equal};
use condor_harness::any_angle::{
    AnyAngleOracleLevel, validate_any_angle_correctness_pack_manifest,
    validate_any_angle_correctness_pack_witnesses,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let write_mode = env::args().any(|arg| arg == "--write");
    let manifest_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../condor-harness/fixtures/any-angle/correctness-corpus.toml");
    let raw = fs::read_to_string(&manifest_path)?;
    validate_any_angle_correctness_pack_witnesses(&raw)?;
    let pack = load_capture_pack(&raw)?;

    let oracle = AnyAngleVisibilityGraphOracle;
    let mut mismatches = Vec::new();
    let mut captured = Vec::new();

    for scenario in &pack.scenarios {
        let result = oracle.search(&scenario.grid, scenario.request)?;
        let entry = capture_scenario(scenario, result.path())?;
        if scenario.expected_found != entry.found {
            mismatches.push(format!(
                "{}: manifest expected_found={}, oracle found={}",
                scenario.scenario_id, scenario.expected_found, entry.found
            ));
        }
        if let (Some(expected), Some(cost)) = (scenario.expected_cost, entry.cost)
            && !approximately_equal(cost, expected)
        {
            mismatches.push(format!(
                "{}: manifest cost {expected}, oracle cost {cost}",
                scenario.scenario_id
            ));
        }
        captured.push(entry);
    }

    if !mismatches.is_empty() && !write_mode {
        for mismatch in &mismatches {
            eprintln!("{mismatch}");
        }
        return Err(format!(
            "oracle diverged from checked-in manifest ({} mismatches); pass --write to regenerate",
            mismatches.len()
        )
        .into());
    }

    let output = render_manifest(&pack.pack_id, &captured);
    validate_regenerated_manifest(&pack, &output)?;
    if write_mode {
        if !mismatches.is_empty() {
            eprintln!(
                "regenerating manifest from oracle after {} divergence(s)",
                mismatches.len()
            );
        }
        let temp_path = manifest_path.with_extension("toml.tmp");
        fs::write(&temp_path, &output)?;
        validate_regenerated_manifest(&pack, &fs::read_to_string(&temp_path)?)?;
        fs::rename(&temp_path, &manifest_path)?;
        println!(
            "wrote oracle-verified manifest to {}",
            manifest_path.display()
        );
    } else {
        println!("manifest matches oracle ({})", manifest_path.display());
    }
    println!("readback validation succeeded");

    Ok(())
}

fn validate_regenerated_manifest(
    original: &CapturePack,
    raw: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let regenerated = validate_any_angle_correctness_pack_manifest(raw)?;
    if original.pack_id != regenerated.pack_id {
        return Err(format!(
            "regeneration changed pack ID from {:?} to {:?}",
            original.pack_id, regenerated.pack_id
        )
        .into());
    }
    let expected: Vec<_> = original.scenarios.iter().map(|s| &s.scenario_id).collect();
    let actual: Vec<_> = regenerated
        .scenarios
        .iter()
        .map(|s| &s.scenario_id)
        .collect();
    if expected != actual {
        return Err(format!(
            "regeneration changed ordered scenario IDs: expected {expected:?}, got {actual:?}"
        )
        .into());
    }
    Ok(())
}

#[derive(Debug)]
struct CapturedScenario<'a> {
    spec: &'a CaptureScenario,
    found: bool,
    cost: Option<f64>,
    witness: Option<Vec<Point2>>,
}

fn capture_scenario<'a>(
    spec: &'a CaptureScenario,
    path: Option<&AnyAnglePath>,
) -> Result<CapturedScenario<'a>, String> {
    if spec.expected_found && path.is_none() {
        return Err(format!(
            "{}: oracle reported no path for reachable scenario; refusing to regenerate manifest",
            spec.scenario_id
        ));
    }
    Ok(CapturedScenario {
        spec,
        found: path.is_some(),
        cost: path.map(AnyAnglePath::cost),
        witness: path.map(|path| path.points().to_vec()),
    })
}

fn toml_string(value: &str) -> String {
    // The workspace enables only TOML parsing. serde_json's string escapes are
    // valid in TOML basic strings, which additionally forbid an unescaped DEL.
    serde_json::to_string(value)
        .expect("serializing a string cannot fail")
        .replace('\u{7f}', "\\u007F")
}

fn render_manifest(pack_id: &str, scenarios: &[CapturedScenario<'_>]) -> String {
    let mut lines = vec![
        format!("pack_id = {}", toml_string(pack_id)),
        "format_version = 1".to_string(),
        String::new(),
    ];

    for entry in scenarios {
        let scenario = entry.spec;
        lines.push("[[scenarios]]".to_string());
        lines.push(format!(
            "scenario_id = {}",
            toml_string(&scenario.scenario_id)
        ));
        lines.push(format!("family = {}", toml_string(&scenario.family)));
        lines.push(format!(
            "oracle_level = {}",
            toml_string(oracle_level_name(scenario.oracle_level))
        ));
        lines.push(format!("width = {}", scenario.width));
        lines.push(format!("height = {}", scenario.height));
        lines.push(format!(
            "start = [{}, {}]",
            scenario.request.start.x, scenario.request.start.y
        ));
        lines.push(format!(
            "goal = [{}, {}]",
            scenario.request.goal.x, scenario.request.goal.y
        ));
        lines.push(format!("expected_found = {}", entry.found));
        if scenario.production_no_path {
            lines.push("production_no_path = true".to_string());
        }
        if entry.found {
            let cost = entry.cost.expect("reachable capture should have cost");
            lines.push(format!("expected_cost = {cost:.17}"));
            if matches!(
                scenario.oracle_level,
                AnyAngleOracleLevel::ExactPathAndCost | AnyAngleOracleLevel::ExactCost
            ) && let Some(witness) = &entry.witness
                && witness.len() >= 2
            {
                let rendered = witness
                    .iter()
                    .map(|point| format!("[{}, {}]", point.x, point.y))
                    .collect::<Vec<_>>()
                    .join(", ");
                lines.push(format!("witness_path = [{rendered}]"));
            }
        }
        if !scenario.blocked_cells.is_empty() {
            let rendered = scenario
                .blocked_cells
                .iter()
                .map(|cell| format!("[{}, {}]", cell[0], cell[1]))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("blocked_cells = [{rendered}]"));
        }
        lines.push(String::new());
    }

    lines.join("\n")
}

fn oracle_level_name(level: AnyAngleOracleLevel) -> &'static str {
    match level {
        AnyAngleOracleLevel::ExactPathAndCost => "exact-path-and-cost",
        AnyAngleOracleLevel::ExactCost => "exact-cost",
        AnyAngleOracleLevel::Reachability => "reachability",
    }
}

#[derive(Debug)]
struct CaptureScenario {
    scenario_id: String,
    family: String,
    oracle_level: AnyAngleOracleLevel,
    width: usize,
    height: usize,
    grid: Grid,
    request: AnyAngleSearchRequest,
    expected_found: bool,
    production_no_path: bool,
    expected_cost: Option<f64>,
    blocked_cells: Vec<[usize; 2]>,
}

#[derive(Debug)]
struct CapturePack {
    pack_id: String,
    scenarios: Vec<CaptureScenario>,
}

fn load_capture_pack(raw: &str) -> Result<CapturePack, Box<dyn std::error::Error>> {
    #[derive(serde::Deserialize)]
    struct Manifest {
        pack_id: String,
        format_version: u32,
        scenarios: Vec<Spec>,
    }

    #[derive(serde::Deserialize)]
    struct Spec {
        scenario_id: String,
        family: String,
        oracle_level: String,
        width: usize,
        height: usize,
        start: [f64; 2],
        goal: [f64; 2],
        expected_found: bool,
        #[serde(default)]
        production_no_path: bool,
        #[serde(default)]
        expected_cost: Option<f64>,
        #[serde(default)]
        blocked_cells: Vec<[usize; 2]>,
    }

    let manifest: Manifest = toml::from_str(raw)?;
    if manifest.format_version != 1 {
        return Err("unsupported format version".into());
    }

    let scenarios = manifest
        .scenarios
        .into_iter()
        .map(|spec| {
            let mut grid = Grid::new(spec.width, spec.height)?;
            for blocked in &spec.blocked_cells {
                grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)?;
            }
            Ok(CaptureScenario {
                scenario_id: spec.scenario_id,
                family: spec.family,
                oracle_level: match spec.oracle_level.as_str() {
                    "exact-path-and-cost" => AnyAngleOracleLevel::ExactPathAndCost,
                    "exact-cost" => AnyAngleOracleLevel::ExactCost,
                    "reachability" => AnyAngleOracleLevel::Reachability,
                    other => return Err(format!("unknown oracle level {other}").into()),
                },
                width: spec.width,
                height: spec.height,
                grid,
                request: AnyAngleSearchRequest::new(
                    Point2::new(spec.start[0], spec.start[1]),
                    Point2::new(spec.goal[0], spec.goal[1]),
                ),
                expected_found: spec.expected_found,
                production_no_path: spec.production_no_path,
                expected_cost: spec.expected_cost,
                blocked_cells: spec.blocked_cells,
            })
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;

    Ok(CapturePack {
        pack_id: manifest.pack_id,
        scenarios,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_pack() -> CapturePack {
        let scenarios = ["\"\"open", "wall\"\""].map(|id| CaptureScenario {
            scenario_id: id.into(),
            family: "family\n\"\\\u{7f}".into(),
            oracle_level: AnyAngleOracleLevel::ExactCost,
            width: 2,
            height: 2,
            grid: Grid::new(2, 2).unwrap(),
            request: AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)),
            expected_found: true,
            production_no_path: false,
            expected_cost: Some(2.0),
            blocked_cells: Vec::new(),
        });
        CapturePack {
            pack_id: "pack\"\\id".into(),
            scenarios: scenarios.into(),
        }
    }

    #[test]
    fn no_path_for_a_reachable_case_names_the_scenario_and_stops_capture() {
        let mut pack = sample_pack();
        let spec = &mut pack.scenarios[0];
        let error = capture_scenario(spec, None).unwrap_err();
        assert!(error.contains(&spec.scenario_id));
        assert!(error.contains("no path"));

        spec.expected_found = false;
        spec.expected_cost = None;
        assert!(!capture_scenario(spec, None).unwrap().found);
    }

    #[test]
    fn regeneration_round_trips_quoted_ids_and_allows_cost_updates_but_not_identity_changes() {
        let pack = sample_pack();
        let mut captured: Vec<_> = pack
            .scenarios
            .iter()
            .map(|spec| {
                let result = AnyAngleVisibilityGraphOracle
                    .search(&spec.grid, spec.request)
                    .unwrap();
                capture_scenario(spec, result.path()).unwrap()
            })
            .collect();
        let output = render_manifest(&pack.pack_id, &captured);
        validate_regenerated_manifest(&pack, &output).unwrap();
        let readback = load_capture_pack(&output).unwrap();
        assert_eq!(readback.scenarios[0].family, pack.scenarios[0].family);
        assert_eq!(readback.scenarios[0].expected_cost, Some(1.0));

        let renamed = render_manifest("other", &captured);
        assert!(validate_regenerated_manifest(&pack, &renamed).is_err());
        let subset = render_manifest(&pack.pack_id, &captured[..1]);
        assert!(validate_regenerated_manifest(&pack, &subset).is_err());
        captured.reverse();
        let reordered = render_manifest(&pack.pack_id, &captured);
        assert!(validate_regenerated_manifest(&pack, &reordered).is_err());
    }
}
