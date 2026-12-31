//! Headless `--run` profile surface against fixtures and corpus.

use std::path::PathBuf;

use condor_path_lab::document::WorldSession;
use condor_path_lab::run::{RunArgs, execute_run};
use condor_path_lab::run::{parse_level_selector, resolve_level_indices};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn corpus_grid() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/grid/world.ldtk")
}

#[test]
fn clearance_groups_timed_tickets_and_returns_a_replayable_shortest_script() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["open-64-g0".into()],
        agents: vec!["06c5b7cf".into()],
        strict: true,
        ..Default::default()
    };
    let row = |args: &mut RunArgs, input: &str, success| {
        args.preview = Some(format!("clearance {input}"));
        let run = execute_run(args).unwrap();
        assert_eq!(!run.strict_failed, success, "{input}");
        serde_json::to_value(&run.document.levels[0]).unwrap()
    };
    let found = row(
        &mut args,
        "NNEEEEE EENNEEE 30@2:28,33 10@1:27,33E 10@2:28,33N 30@2:28,33 20@1:28,34N 40@1:28,33W 40@8:28,33",
        true,
    );
    let p = &found["preview"];
    assert_eq!(p["decision"], "clearance");
    assert_eq!(p["start"], serde_json::json!([27, 34]));
    assert_eq!(p["original"], serde_json::json!([]));
    assert_eq!(p["replacement"], serde_json::json!([]));
    assert_eq!(p["required"], serde_json::json!([10, 20, 30]));
    assert_eq!(p["edits"], 4);
    assert_eq!(found["agents"][0]["steps"], 7);
    let mut walk = *b"NNEEEEE";
    let script = p["script"].as_array().unwrap();
    assert_eq!(script.len(), 4);
    for index in script {
        let t = index.as_u64().unwrap() as usize;
        assert_eq!(&walk[t - 1..=t], b"NE");
        walk.swap(t - 1, t);
    }
    assert_eq!(&walk, b"EENNEEE");
    args.project = fixtures().join("world.ldtk");
    args.levels = vec!["0".into()];
    args.agents = vec!["aaaa".into()];
    let both = row(
        &mut args,
        "SSSEEEEENNN ESSSEEEENNN 2@0:1,1S 3@0:1,1E 4@99:6,1 5@11:6,1E",
        true,
    );
    assert_eq!(both["preview"]["original"], serde_json::json!([2, 4]));
    assert_eq!(both["preview"]["replacement"], serde_json::json!([3, 4]));
    assert_eq!(both["preview"]["required"], serde_json::json!([2, 3, 4]));
    for (input, decision, status) in [
        ("SSSEEEEENNN WSSSEEEEEENNN", "impossible", "no_path"),
        ("SNSSSEEEEENNN ESSSEEEENNN", "invalid", "error"),
        ("SSSEEEEENNN WSSSEEEEEENNN 1@0:0,0W", "invalid", "error"),
        ("SSSEEEEENNN ESSSEEEENNN 1@0:8,0", "invalid", "error"),
        (
            &format!("{} ESSSEEEENNN", "E".repeat(257)),
            "refused",
            "refused",
        ),
    ] {
        let bad = row(&mut args, input, false);
        assert_eq!(bad["preview"]["decision"], decision);
        assert_eq!(bad["agents"][0]["status"], status);
        assert!(bad["agents"][0]["steps"].is_null());
        assert!(bad["preview"].get("required").is_none() && bad["preview"].get("script").is_none());
    }
    let same = row(&mut args, "SSSEEEEENNN SSSEEEEENNN", true);
    assert_eq!(same["preview"]["script"], serde_json::json!([]));
    assert_eq!(same["preview"]["required"], serde_json::json!([]));
    for bad in [
        "N",
        "N .",
        "N N +1@0:0,0",
        "N N 1@0:0,0EE",
        "N N 1@0:0,0🦀",
        "N N 1@-1:0,0",
        &format!("N N{}", " 1@0:1,1".repeat(65)),
    ] {
        args.preview = Some(format!("clearance {bad}"));
        assert!(execute_run(&args).is_err(), "{bad}");
    }
    args.preview = Some("clearance SSSEEEEENNN SSSEEEEENNN".into());
    args.budget_expansions = Some(0);
    assert!(execute_run(&args).is_err());
}

#[test]
fn shortcut_profiles_identify_original_occurrences_without_dumping_a_second_path() {
    let mut args = RunArgs {
        project: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/any-angle/world.ldtk"),
        levels: vec!["aa-legal-corner-touch".into()],
        agents: vec!["77896aa2".into()],
        preview: Some("shortcut 3,2 3,2".into()),
        strict: true,
        ..Default::default()
    };
    let row = |args: &RunArgs, success| {
        let run = execute_run(args).unwrap();
        assert_eq!(!run.strict_failed, success);
        serde_json::to_value(&run.document.levels[0]).unwrap()
    };
    let found = row(&args, true);
    let p = &found["preview"];
    assert_eq!(
        p["original"],
        serde_json::json!([[0., 0.], [3., 2.], [3., 2.], [4., 4.]])
    );
    assert_eq!(p["kept_indices"], serde_json::json!([0, 1, 3]));
    assert!((p["length"].as_f64().unwrap() - (13f64.sqrt() + 5f64.sqrt())).abs() < 1e-12);
    assert!(p.get("route").is_none() && p.get("path").is_none());
    let agent = &found["agents"][0];
    assert_eq!(agent["steps"], 2);
    assert!(agent["cost"].is_null() && agent.get("visits").is_none());

    for (input, reason) in [
        ("shortcut", "illegal leg"),
        ("shortcut 1.5,0", "waypoint 1"),
    ] {
        args.preview = Some(input.into());
        let refused = row(&args, false);
        let p = &refused["preview"];
        assert!(p["reason"].as_str().unwrap().contains(reason));
        assert!(p.get("kept_indices").is_none() && p.get("length").is_none());
        assert_eq!(refused["agents"][0]["status"], "refused");
        assert!(refused["agents"][0]["steps"].is_null());
    }
    args.agents.clear();
    args.preview = Some("shortcut".into());
    args.levels = vec!["aa-v2-open-256".into()];
    assert_eq!(
        row(&args, true)["preview"]["kept_indices"],
        serde_json::json!([0, 1])
    );
    args.project = corpus_grid();
    args.levels = vec!["tiny-atlas-1".into()];
    assert_eq!(row(&args, false)["outcome"], "incompatible");
    args.budget_expansions = Some(0);
    assert!(execute_run(&args).is_err());
    args.budget_expansions = None;
    for input in [
        "shortcut 1",
        "shortcut 1,2,3",
        "shortcut nan,2",
        "shortcut 0,1e999",
    ] {
        args.preview = Some(input.into());
        assert!(execute_run(&args).is_err(), "{input}");
    }
}

#[test]
fn reroute_issues_in_iid_order_and_only_a_proved_miss_is_impossible() {
    let mut args = RunArgs {
        project: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/mapf/world.ldtk"),
        levels: vec!["starter-vertex-conflict".into()],
        strict: true,
        ..Default::default()
    };
    let row = |args: &mut RunArgs, input: &str, success| {
        args.preview = Some(input.into());
        let run = execute_run(args).unwrap();
        assert_eq!(!run.strict_failed, success, "{input}");
        serde_json::to_value(&run.document.levels[0]).unwrap()
    };
    let found = row(&mut args, "reroute 4 1,1", true);
    let p = &found["preview"];
    let ids = serde_json::json!([
        "56f722b2-9018-48e1-ae38-01d302afe252",
        "cdfdb5f5-38a2-453a-a85a-4132cb0a6ab1"
    ]);
    assert_eq!(p["direct_hits"], ids);
    assert_eq!(p["changed_ids"], ids);
    // LDtk lists the west courier first. In iid order the north courier goes first.
    for (i, issued) in ["SS..", ".EE."].into_iter().enumerate() {
        let order = &p["orders"][i];
        assert_eq!(order["iid"], ids[i]);
        assert_eq!(order["issued"], issued);
        assert_ne!(order["repaired"], issued);
        assert_eq!(order["repaired"].as_str().unwrap().len(), 4);
        assert_eq!(found["agents"][i]["steps"], 4);
        assert!(found["agents"][i]["cost"].is_null());
    }
    let kept = row(&mut args, "reroute 4 0,0", true);
    assert_eq!(kept["preview"]["changed_ids"], serde_json::json!([]));
    for i in 0..2 {
        assert_eq!(
            kept["preview"]["orders"][i]["repaired"],
            p["orders"][i]["issued"]
        );
    }
    for (input, result, status) in [
        ("reroute 3 1,1", "impossible", "no_path"),
        ("reroute 2 1,1", "issue_failed", "error"),
        ("reroute 4 1,0", "invalid_closure", "error"),
        ("reroute 4 2,1", "invalid_closure", "error"),
        ("reroute 4 3,1", "invalid_closure", "error"),
        ("reroute 257 1,1", "refused", "refused"),
    ] {
        let failed = row(&mut args, input, false);
        let p = &failed["preview"];
        assert_eq!(p["result"], result);
        assert!(p.get("changed_ids").is_none());
        assert_eq!(p.get("direct_hits").is_some(), result == "impossible");
        for agent in failed["agents"].as_array().unwrap() {
            assert_eq!(agent["status"], status);
            assert!(agent["steps"].is_null());
        }
    }
    for input in [
        "reroute",
        "reroute 4",
        "reroute 4 1",
        "reroute -1 1,1",
        "reroute 4 1,+1",
        "reroute 4 1,1 0,0",
    ] {
        args.preview = Some(input.into());
        assert!(execute_run(&args).is_err(), "{input}");
    }
    args.agents = vec!["56f722b2".into()];
    assert_eq!(
        row(&mut args, "reroute 4 1,1", false)["outcome"],
        "incompatible"
    );
    args.agents.clear();
    args.goal_field_identifier = "Missing".into();
    assert!(
        row(&mut args, "reroute 4 1,1", false)["reason"]
            .as_str()
            .unwrap()
            .contains("explicit Goal")
    );
    args.project = corpus_grid();
    args.levels = vec!["tiny-atlas-1".into()];
    assert_eq!(
        row(&mut args, "reroute 4 1,1", false)["outcome"],
        "incompatible"
    );
    args.budget_expansions = Some(0);
    assert!(execute_run(&args).is_err());
}

#[test]
fn departure_filter_keeps_named_traffic_and_distinguishes_unknown_from_miss() {
    let mut args = RunArgs {
        project: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/mapf/world.ldtk"),
        levels: vec!["starter-wait-required".into()],
        agents: vec!["f62044a8".into()],
        preview: Some("depart 4 0".into()),
        strict: true,
        ..Default::default()
    };
    let row = |args: &RunArgs, success| {
        let run = execute_run(args).unwrap();
        assert_eq!(!run.strict_failed, success);
        serde_json::to_value(&run.document.levels[0]).unwrap()
    };
    let found = row(&args, true);
    let p = &found["preview"];
    assert_eq!(
        p["courier"]["goal_iid"],
        "7ffa8d16-d21e-4639-a5ca-1919cf6588bc"
    );
    assert_eq!(p["fixed"][0]["iid"], "5ed5fab0-a49f-4005-a365-c98f80586e0a");
    assert_eq!(p["fixed"][0]["walk"], "EE");
    assert_eq!(p["walk"], ".N");
    assert_eq!(p["arrival"], 2);
    assert_eq!(
        p["bands"],
        serde_json::json!([{"first":0,"last":3,"floor":2,"moves":1}])
    );
    args.preview = Some("depart 4 3".into());
    let last = row(&args, true);
    assert_eq!(last["preview"]["fixed"], p["fixed"]);
    assert_eq!(last["preview"]["arrival"], 4);
    assert_eq!(last["agents"][1]["steps"], 1);
    args.preview = Some("depart 4 4".into());
    let miss = row(&args, false);
    assert_eq!(miss["preview"]["result"], "miss");
    assert_eq!(miss["preview"]["bands"], p["bands"]);
    assert_eq!(miss["agents"][1]["status"], "no_path");
    assert!(miss["preview"].get("walk").is_none());
    for (h, result) in [(1, "fixed_failed"), (usize::MAX, "refused")] {
        args.preview = Some(format!("depart {h} 0"));
        let failed = row(&args, false);
        assert_eq!(failed["preview"]["result"], result);
        assert!(failed["preview"].get("bands").is_none());
        assert_eq!(failed["agents"][0]["status"], "refused");
    }
    for input in [
        "depart",
        "depart 4",
        "depart 3 4",
        "depart -1 0",
        "depart 4 0 1",
    ] {
        args.preview = Some(input.into());
        assert!(execute_run(&args).is_err(), "{input}");
    }
    args.preview = Some("depart 4 0".into());
    args.budget_expansions = Some(10);
    assert!(execute_run(&args).is_err());
    args.budget_expansions = None;
    args.agents.push("5ed5fab0".into());
    assert_eq!(row(&args, false)["outcome"], "incompatible");
    args.agents.clear();
    assert_eq!(row(&args, false)["outcome"], "incompatible");
    args.levels = vec!["starter-edge-swap-conflict".into()];
    args.agents = vec!["30f4bd58".into()];
    let swap = row(&args, false);
    assert_eq!(swap["preview"]["result"], "miss");
    assert_eq!(swap["preview"]["bands"], serde_json::json!([]));
    assert_eq!(swap["preview"]["fixed"][0]["walk"], "W");
}

#[test]
fn interchangeable_goals_separate_the_bound_from_a_dated_walk() {
    let mut args = RunArgs {
        project: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus/mapf/world.ldtk"),
        preview: Some("assign any".into()),
        strict: true,
        ..Default::default()
    };
    let result = execute_run(&args).unwrap();
    assert!(!result.strict_failed);
    let rows = serde_json::to_value(result.document.levels).unwrap();
    for (level, bound) in [
        ("corridor", 8),
        ("swap-conflict", 0),
        ("vertex-conflict", 4),
        ("wait-required", 3),
    ] {
        let row = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["level"].as_str().unwrap().ends_with(level))
            .unwrap();
        assert_eq!(row["preview"]["hop_bound"], bound);
        for bay in row["preview"]["bays"].as_array().unwrap() {
            assert!(bay.get("walk").is_none());
            if bound == 0 {
                assert_eq!(bay["cell"], bay["start"]);
            }
        }
        for agent in row["agents"].as_array().unwrap() {
            assert_eq!(agent["status"], "assigned");
            assert!(agent["steps"].is_null() && agent["cost"].is_null());
        }
    }

    args.levels = vec!["starter-wait-required".into()];
    for (dates, expected) in [("1,1", Some(vec![1])), ("1,0", None), ("1,2", Some(vec![]))] {
        args.preview = Some(format!("delays any 3 {dates}"));
        let run = execute_run(&args).unwrap();
        assert_eq!(run.strict_failed, expected.is_none());
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let p = &row["preview"];
        assert_eq!(p["hop_bound"], 3);
        assert_eq!(
            p["bays"][0]["goal_iid"],
            "7ffa8d16-d21e-4639-a5ca-1919cf6588bc"
        );
        assert_eq!(p["bays"][1]["cell"], serde_json::json!([2, 0]));
        if let Some(delayed) = expected {
            assert_eq!(p["delayed"], serde_json::json!(delayed));
            for bay in p["bays"].as_array().unwrap() {
                let start = match bay["agent_iid"].as_str().unwrap() {
                    "5ed5fab0-a49f-4005-a365-c98f80586e0a" => [0, 0],
                    "f62044a8-b245-4a87-a500-c3b29d18213d" => [1, 1],
                    _ => panic!("expected a real Agent iid"),
                };
                assert_eq!(bay["start"], serde_json::json!(start));
                let walk = bay["walk"].as_str().unwrap();
                assert_eq!(walk.len(), 3);
                assert!(walk.ends_with('.'));
            }
        } else {
            assert_eq!(p["result"], "no_rescue");
            assert!(p.get("delayed").is_none());
            assert!(p["bays"][0].get("walk").is_none());
            assert_eq!(row["agents"][0]["status"], "no_rescue");
        }
    }

    for input in [
        "assign",
        "assign any 1",
        "delays 3 1,1",
        "delays any 3 1,",
        "delays any 3 -1,1",
    ] {
        args.preview = Some(input.into());
        assert!(execute_run(&args).is_err(), "{input}");
    }
    for input in ["delays any 3 1", "delays any 21845 1,1", "assign any"] {
        args.preview = Some(input.into());
        if input == "assign any" {
            args.agents = vec!["5ed5fab0".into()];
        }
        let run = execute_run(&args).unwrap();
        assert!(run.strict_failed);
        let row = &run.document.levels[0];
        assert_eq!(row.outcome, "incompatible");
        assert!(row.agents.is_empty() && row.preview.is_none());
    }
}

#[test]
fn repair_tracks_equal_price_detours_and_goal_reopening_across_batches() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["weighted-bands-48".into()],
        agents: vec!["a2f6e758,99dc8491".into()],
        preview: Some("repair 46,0=x;47,0=x;47,0=1;46,0=x 46,0=1;0,47=x".into()),
        strict: true,
        ..Default::default()
    };
    let run = execute_run(&args).unwrap();
    assert!(run.strict_failed);
    let row = serde_json::to_value(&run.document.levels[0]).unwrap();
    assert_eq!(row["outcome"], "mixed");
    let rounds = &row["preview"]["rounds"];
    let original = &rounds[0]["agents"];
    let detour = &rounds[1]["agents"];
    assert_eq!(original[0]["walk"], "N".repeat(47) + &"E".repeat(47));
    assert_eq!(detour[0]["walk"], "N".repeat(46) + &"E".repeat(47) + "N");
    assert_eq!(original[0]["price"], "136");
    assert_eq!(detour[0]["price"], "136");
    assert_eq!(detour[1]["price"], "91");
    for agent in rounds[2]["agents"].as_array().unwrap() {
        assert_eq!(agent["status"], "refused");
        assert!(agent.get("walk").is_none());
    }
    assert_eq!(&rounds[3]["agents"], detour);
    assert_eq!(&rounds[4]["agents"], original);
    assert_eq!(row["agents"][0]["status"], "refused");
    assert_eq!(row["agents"][1]["steps"], 47);
    assert!(row["agents"][1].get("visits").is_none());
    args.budget_expansions = Some(1);
    assert!(execute_run(&args).is_err());
}

#[test]
fn visits_selects_an_off_route_cell_and_preserves_edits_and_cap_on_decline() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["tiny-atlas-1".into()],
        preview: Some(format!(
            "visits 2 2,0=x 0,1=1;2,0=x 0,1=x;2,0=1 0,1=1;2,0={} 0,1=1",
            usize::MAX
        )),
        strict: true,
        ..Default::default()
    };
    for cap in [8, 7, 0] {
        args.budget_expansions = Some(cap);
        let run = execute_run(&args).unwrap();
        assert_eq!(run.strict_failed, cap < 8);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let rounds = &row["preview"]["rounds"];
        assert_eq!(rounds[1]["total_visits"], 8);
        assert_eq!(rounds[1]["cell"], serde_json::json!([1, 0]));
        assert_eq!(rounds[2]["total_visits"], 2);
        assert!(rounds[2]["uncapped_price"].is_null());
        assert_eq!(
            rounds[2]["agents"][0]["status"],
            if cap == 0 { "exhausted" } else { "no_path" }
        );
        assert_eq!(rounds[3]["agents"], rounds[0]["agents"]);
        assert_eq!(rounds[4]["source"], "astar_fallback");
        assert!(rounds[4].get("cell").is_none() && rounds[4].get("total_visits").is_none());
        assert_eq!(row["agents"][0]["visits"], cap.max(1));
        for i in [1, 4] {
            let agent = &rounds[i]["agents"][0];
            if cap == 8 {
                assert_eq!(agent["walk"], "SSEEES");
                assert_eq!(agent["price"], "6");
            } else {
                assert_eq!(agent["status"], "exhausted");
                assert!(agent.get("walk").is_none());
            }
        }
    }
    for invalid in [
        "visits 0 2,0=1",
        "visits 1 1,0=x 0,1=1;0,1=x 1,0=1",
        "visits 2 1,0=1;",
    ] {
        args.preview = Some(invalid.into());
        assert!(execute_run(&args).is_err());
    }
}

#[test]
fn shared_goal_profiles_keep_weighted_prices_and_split_the_last_step() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["weighted-bands-48".into()],
        agents: vec!["a2f6e758,99dc8491".into()],
        strict: true,
        ..Default::default()
    };
    for input in ["field", "split 46,0 47,1 46,0 47,0"] {
        args.preview = Some(input.into());
        let run = execute_run(&args).unwrap();
        assert!(!run.strict_failed);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let preview = &row["preview"];
        assert_eq!(preview["goal"], serde_json::json!([47, 0]));
        let routes = preview["routes"].as_array().unwrap();
        assert_eq!(routes.len(), 2);
        for (i, (id, price)) in [("99dc8491", "136"), ("a2f6e758", "89")]
            .into_iter()
            .enumerate()
        {
            let agent = &row["agents"][i];
            assert!(agent["iid"].as_str().unwrap().starts_with(id));
            assert_eq!(agent["iid"], routes[i]["iid"]);
            assert!(agent["cost"].is_null() && agent.get("visits").is_none());
            assert_eq!(routes[i]["price"], price);
            assert_eq!(agent["steps"], routes[i]["walk"].as_str().unwrap().len());
        }
        assert_eq!(routes[1]["walk"], "E".repeat(47));
        if input == "field" {
            assert_eq!(routes[0]["walk"], "N".repeat(47) + &"E".repeat(47));
            assert!(preview.get("peak").is_none());
        } else {
            assert!(routes[0]["walk"].as_str().unwrap().ends_with('N'));
            assert_eq!(preview["peak"], 1);
            assert_eq!(
                preview["monitors"],
                serde_json::json!([
                    {"cell":[46,0], "load":1}, {"cell":[47,1], "load":1}
                ])
            );
            assert!(
                preview["cut"]
                    .as_array()
                    .unwrap()
                    .contains(&serde_json::json!([46, 0]))
            );
        }
    }
    args.preview = Some("split 48,0".into());
    let refused = execute_run(&args).unwrap();
    assert!(refused.strict_failed);
    let row = serde_json::to_value(&refused.document.levels[0]).unwrap();
    assert_eq!(row["preview"]["decision"], "refused");
    for key in ["routes", "peak", "cut"] {
        assert!(row["preview"].get(key).is_none());
    }
    assert!(
        row["agents"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["status"] == "refused" && a["steps"].is_null())
    );
    args.preview = Some("yen 2".into());
    let run = execute_run(&args).unwrap();
    assert!(run.strict_failed);
    assert!(
        run.document.levels[0]
            .reason
            .as_ref()
            .unwrap()
            .contains("select one Agent")
    );
}

#[test]
fn explicit_shared_orders_must_fit_one_batch_case() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["open-64-g0".into()],
        agents: vec!["f3ddf745,85eed047".into()],
        preview: Some("field".into()),
        strict: true,
        ..Default::default()
    };
    let run = execute_run(&args).unwrap();
    assert_eq!(run.document.summary.agents_found, 2);
    args.agents.push("66a0506b".into());
    let run = execute_run(&args).unwrap();
    assert!(run.strict_failed);
    assert_eq!(run.document.levels[0].outcome, "incompatible");
}

#[test]
fn editor_profiles_keep_exact_prices_and_omit_visits() {
    let mut args = RunArgs {
        project: fixtures().join("world.ldtk"),
        levels: vec!["0".into()],
        agents: vec!["aaaa".into()],
        preview: Some(format!("band 3,4=x 3,1=1 3,1={}", usize::MAX)),
        strict: true,
        ..Default::default()
    };
    let run = execute_run(&args).unwrap();
    assert!(!run.strict_failed);
    let row = serde_json::to_value(&run.document.levels[0]).unwrap();
    assert_eq!(
        row["preview"]["price"],
        (usize::MAX as u128 + 4).to_string()
    );
    assert_eq!(row["agents"][0]["steps"], 5);
    assert!(row["agents"][0].get("visits").is_none());
    assert!(row["agents"][0]["cost"].is_null());
    args.preview = Some("doors 3,4=x 3,1=x".into());
    let run = execute_run(&args).unwrap();
    assert!(run.strict_failed);
    assert_eq!(run.document.levels[0].agents[0].status, "no_path");
    args.preview = Some("toll 3,4=0".into());
    assert!(execute_run(&args).is_err());
    args.preview = Some("toll 3,4=2".into());
    args.budget_expansions = Some(3);
    assert!(execute_run(&args).is_err());
}

#[test]
fn turn_wallet_reports_all_thresholds_even_when_the_trip_is_too_expensive() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["weighted-detour-7x3".into()],
        strict: true,
        ..Default::default()
    };
    for wallet in [7, 8, 35, 36, usize::MAX] {
        args.preview = Some(format!("turns {wallet}"));
        let run = execute_run(&args).unwrap();
        assert_eq!(run.strict_failed, wallet < 8);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let p = &row["preview"];
        assert_eq!(p["wallet"], wallet.to_string());
        assert_eq!(
            p["thresholds"],
            serde_json::json!([{"fare":"8","bends":2},{"fare":"36","bends":0}])
        );
        if wallet < 8 {
            assert_eq!(p["result"], "unaffordable");
            assert!(p.get("walk").is_none() && row["agents"][0]["steps"].is_null());
        } else if wallet < 36 {
            assert_eq!(p["fare"], "8");
            assert_eq!(p["bends"], 2);
            assert!(matches!(p["walk"].as_str(), Some("NEEEEEES" | "SEEEEEEN")));
        } else {
            assert_eq!(p["fare"], "36");
            assert_eq!(p["bends"], 0);
            assert_eq!(p["walk"], "EEEEEE");
        }
    }
    args.preview = Some("turns 36 1".into());
    let run = execute_run(&args).unwrap();
    let row = serde_json::to_value(&run.document.levels[0]).unwrap();
    assert!(run.strict_failed && row["preview"].get("thresholds").is_none());
    assert_eq!(row["agents"][0]["status"], "refused");
}

#[test]
fn backup_cards_identify_the_survivor_and_distinguish_impossible_from_invalid() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["weighted-bands-48".into()],
        agents: vec!["a2f6e758".into()],
        preview: Some("backups 46,0 47,1".into()),
        strict: true,
        ..Default::default()
    };
    let run = execute_run(&args).unwrap();
    assert!(!run.strict_failed);
    let row = serde_json::to_value(&run.document.levels[0]).unwrap();
    let p = &row["preview"];
    assert_eq!(p["total"], "180");
    let cards = p["routes"].as_array().unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(
        row["agents"][0]["steps"],
        cards[0]["walk"].as_str().unwrap().len()
    );
    for (door, fare, arrival) in [([46, 0], "89", 'E'), ([47, 1], "91", 'N')] {
        let card = cards
            .iter()
            .find(|c| c["uses"] == serde_json::json!([door]))
            .unwrap();
        assert_eq!(card["fare"], fare);
        assert!(card["walk"].as_str().unwrap().ends_with(arrival));
    }
    args.project = fixtures().join("world.ldtk");
    args.levels = vec!["0".into()];
    args.agents = vec!["aaaaaaaa".into()];
    for (input, decision, status) in [
        ("backups 3,4", "no_pair", "no_path"),
        ("backups 3,4 3,4", "refused", "refused"),
        ("backups", "backups", "found"),
    ] {
        args.preview = Some(input.into());
        let run = execute_run(&args).unwrap();
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        assert_eq!(run.strict_failed, status != "found");
        assert_eq!(row["agents"][0]["status"], status);
        assert_eq!(row["preview"]["decision"], decision);
        assert_eq!(row["preview"].get("routes").is_some(), status == "found");
        assert!(row["preview"].get("ceiling").is_none());
        assert!(row["preview"].get("node_limit").is_none());
    }
}

#[test]
fn capped_backups_price_both_cards_and_never_post_uncertified_walks() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["weighted-comb-trap-20x10".into()],
        agents: vec!["bbb6b96c".into()],
        strict: true,
        ..Default::default()
    };
    let mut check = |ceiling: u128, nodes, doors, decision, status| {
        args.preview = Some(format!("backups cap {ceiling} {nodes} {doors}"));
        let run = execute_run(&args).unwrap();
        assert_eq!(run.strict_failed, status != "found");
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let preview = &row["preview"];
        assert_eq!(preview["ceiling"], ceiling.to_string());
        assert_eq!(preview["node_limit"], nodes);
        assert_eq!(preview["decision"], decision);
        assert_eq!(row["agents"][0]["status"], status);
        if run.strict_failed {
            assert_eq!(row["outcome"], "all_failed");
            assert!(row["agents"][0]["steps"].is_null());
            assert!(preview.get("routes").is_none() && preview.get("total").is_none());
        }
        row
    };
    let doors = "1,8 10,9 19,9";
    check(75, 8, doors, "no_pair", "no_path");
    check(76, 1, doors, "refused", "refused");
    check(76, 0, "1,8 1,8", "invalid", "error");
    check(76, 0, "", "refused", "refused");
    let row = check(76, 8, doors, "backups", "found");
    let p = &row["preview"];
    assert_eq!(p["total"], "127");
    let cards = p["routes"].as_array().unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(
        row["agents"][0]["steps"],
        cards[0]["walk"].as_str().unwrap().len()
    );
    for (fare, uses) in [("51", vec![[10, 9]]), ("76", vec![[1, 8], [19, 9]])] {
        let card = cards.iter().find(|c| c["fare"] == fare).unwrap();
        assert_eq!(card["uses"], serde_json::json!(uses));
    }
    let open = check(u128::MAX, 256, "", "backups", "found");
    assert_eq!(open["preview"]["total"], "74");
    args.project = fixtures().join("world.ldtk");
    args.levels = vec!["0".into()];
    args.agents = vec!["aaaaaaaa".into()];
    for bad in [
        "cap",
        "cap 76",
        "cap +76 8",
        "cap 76 -1",
        "cap 76 257",
        "cap 76 8 1,",
        &format!("cap {}0 8", u128::MAX),
        &format!("cap 76 8{}", " 1,8".repeat(33)),
    ] {
        args.preview = Some(format!("backups {bad}"));
        assert!(execute_run(&args).is_err(), "{bad}");
    }
    args.preview = Some("backups cap 76 8".into());
    args.budget_expansions = Some(1);
    assert!(execute_run(&args).is_err());
}

#[test]
fn fares_report_exact_prices_and_strict_bounds_without_a_walk() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["weighted-detour-7x3".into()],
        strict: true,
        ..Default::default()
    };
    for cap in [0, 4, u128::MAX] {
        args.preview = Some(format!("fares {cap}"));
        let run = execute_run(&args).unwrap();
        assert!(!run.strict_failed);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let agent = &row["agents"][0];
        assert_eq!(agent["status"], "report");
        assert!(agent["steps"].is_null() && agent["cost"].is_null());
        let menu = &row["preview"];
        assert_eq!(menu["cap"], cap.to_string());
        let fares = menu["fares"].as_array().unwrap();
        // Two outer lanes at 8. Entering the middle toll strip once costs six more.
        let counts = [2_u128, 0, 0, 0, 0, 0, 4, 0, 10];
        assert_eq!(fares.len(), counts.len());
        for (i, count) in counts.into_iter().enumerate() {
            assert_eq!(fares[i]["price"], (8 + i).to_string());
            assert_eq!(fares[i]["count"], count.min(cap).to_string());
            assert_eq!(
                fares[i]["bound"],
                if count > cap { "more_than" } else { "exact" }
            );
        }
    }
    args.project = fixtures().join("world.ldtk");
    args.levels.clear();
    for bad in [
        "fares",
        "fares +1",
        "fares -1",
        "fares 0 1",
        "fares 340282366920938463463374607431768211456",
    ] {
        args.preview = Some(bad.into());
        assert!(execute_run(&args).is_err(), "{bad}");
    }
    args.preview = Some("fares 0".into());
    args.budget_expansions = Some(0);
    assert!(execute_run(&args).is_err());
    args.budget_expansions = None;
    args.project = corpus_grid();
    args.levels = vec!["open-field-128".into()];
    let run = execute_run(&args).unwrap();
    assert!(run.strict_failed);
    assert_eq!(run.document.levels[0].outcome, "incompatible");
    args.agents = vec!["6743e7e6".into()];
    let run = execute_run(&args).unwrap();
    assert!(run.strict_failed);
    let row = serde_json::to_value(&run.document.levels[0]).unwrap();
    assert_eq!(row["agents"][0]["status"], "refused");
    assert!(row["preview"]["reason"].as_str().unwrap().contains("work"));
    assert!(row["preview"].get("fares").is_none());
}

#[test]
fn menu_profiles_select_one_walk_and_distinguish_detour_bounds() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["tiny-atlas-1".into()],
        strict: true,
        ..Default::default()
    };
    for (input, count, rank, walk) in [
        ("classes 0", "2", "0", "SSSEEE"),
        ("classes 1", "2", "1", "EESSSE"),
        ("detours 9", "10", "9", "SSSENESE"),
        ("detours SSEENESS 10", "10", "5", "SSEENESS"),
    ] {
        args.preview = Some(input.into());
        let run = execute_run(&args).unwrap();
        assert!(!run.strict_failed);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let menu = &row["preview"];
        assert_eq!(menu["count"], count);
        assert_eq!(menu["bound"], "exact");
        assert_eq!(menu["rank"], rank);
        assert_eq!(menu["walk"], walk);
        assert_eq!(row["agents"][0]["steps"], walk.len());
        assert!(menu.get("alternatives").is_none());
    }
    for (input, result, bound) in [
        ("classes 2", "wrong_rank", "exact"),
        ("detours 0 0", "wrong_rank", "more_than"),
        ("detours SSEENESS 5", "outside_cap", "more_than"),
        ("detours SSEENESN 5", "invalid_walk", "more_than"),
    ] {
        args.preview = Some(input.into());
        let run = execute_run(&args).unwrap();
        assert!(run.strict_failed);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let menu = &row["preview"];
        assert_eq!(menu["result"], result);
        assert_eq!(menu["bound"], bound);
        assert!(menu.get("walk").is_none() && row["agents"][0]["steps"].is_null());
    }
}

#[test]
fn menu_agent_filter_selects_a_non_default_case_and_preserves_the_last_u64_rank() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["warehouse-96x64-g0".into()],
        agents: vec!["c6bbdffa".into()],
        strict: true,
        ..Default::default()
    };
    let max = u64::MAX.to_string();
    for (input, count, bound, rank, steps) in [
        ("classes 494".into(), "495", "exact", "494", 103),
        (
            format!("detours {max}"),
            max.as_str(),
            "more_than",
            max.as_str(),
            105,
        ),
    ] {
        args.preview = Some(input);
        let run = execute_run(&args).unwrap();
        assert!(!run.strict_failed);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        assert_eq!(
            row["agents"][0]["iid"],
            "c6bbdffa-632c-4b6a-a5ca-975d3ed9f658"
        );
        assert_eq!(row["agents"][0]["steps"], steps);
        assert_eq!(row["preview"]["count"], count);
        assert_eq!(row["preview"]["rank"], rank);
        assert_eq!(row["preview"]["bound"], bound);
    }
    args.preview = Some(format!("detours {max} {max}"));
    let run = execute_run(&args).unwrap();
    assert!(run.strict_failed);
    let row = serde_json::to_value(&run.document.levels[0]).unwrap();
    assert_eq!(row["preview"]["cap"], max);
    assert_eq!(row["preview"]["result"], "wrong_rank");
}

#[test]
fn cheapest_walks_separate_a_count_from_a_bounded_prefix_and_charge_the_goal() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["tiny-atlas-1".into()],
        budget_expansions: Some(15),
        strict: true,
        ..Default::default()
    };
    for input in ["count", "walks 2", "walks 8", "walks 16"] {
        args.preview = Some(input.into());
        let run = execute_run(&args).unwrap();
        assert!(!run.strict_failed);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        let p = &row["preview"];
        let agent = &row["agents"][0];
        assert_eq!(agent["visits"], 15);
        assert_eq!(p["visits"], 15);
        assert_eq!(p["budget"], 15);
        assert!(agent["cost"].is_null());
        if input == "count" {
            assert_eq!(p["count"], "8");
            assert_eq!(p["bound"], "exact");
            assert_eq!(p["price"], "6");
            assert_eq!(agent["status"], "report");
            assert!(agent["steps"].is_null() && p.get("alternatives").is_none());
        } else {
            let cap: usize = input[6..].parse().unwrap();
            assert_eq!(agent["steps"], 6);
            assert_eq!(p["cap"], cap);
            assert_eq!(p["maybe_more"], cap <= 8);
            let walks = p["alternatives"].as_array().unwrap();
            assert_eq!(walks.len(), cap.min(8));
            assert_eq!(walks[0]["walk"], "EEESSS");
            assert_eq!(walks[1]["walk"], "EESESS");
            assert!(walks.iter().all(|a| a["price"] == "6"));
        }
    }
    args.budget_expansions = Some(14);
    for input in ["count", "walks 2"] {
        args.preview = Some(input.into());
        let run = execute_run(&args).unwrap();
        assert!(run.strict_failed);
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        assert_eq!(row["agents"][0]["status"], "exhausted");
        assert_eq!(row["agents"][0]["visits"], 14);
        assert!(row["agents"][0]["steps"].is_null());
        assert!(row["preview"].get("count").is_none());
        assert!(row["preview"].get("alternatives").is_none());
    }
    args.project = fixtures().join("world.ldtk");
    args.levels = vec!["0".into()];
    args.budget_expansions = None;
    for input in [
        "count 1",
        "walks",
        "walks 0",
        "walks -1",
        "walks +1",
        "walks 17",
        "walks 2 3",
        "walks 1.5",
    ] {
        args.preview = Some(input.into());
        assert!(execute_run(&args).is_err(), "{input}");
    }
}

#[test]
fn weighted_walks_stop_at_the_last_tie_and_large_counts_are_lower_bounds() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["weighted-detour-7x3".into(), "weighted-gap-wall-9x9".into()],
        preview: Some("walks 3".into()),
        strict: true,
        ..Default::default()
    };
    let run = execute_run(&args).unwrap();
    let rows = serde_json::to_value(&run.document.levels).unwrap();
    assert_eq!(
        rows[0]["preview"]["alternatives"],
        serde_json::json!([
            {"rank":1,"price":"8","walk":"SEEEEEEN"},
            {"rank":2,"price":"8","walk":"NEEEEEES"}
        ])
    );
    assert_eq!(
        rows[1]["preview"]["alternatives"],
        serde_json::json!([
            {"rank":1,"price":"16","walk":"EEEEEEEE"}
        ])
    );
    args.levels = vec!["open-field-128".into()];
    args.preview = Some("count".into());
    let run = execute_run(&args).unwrap();
    assert_eq!(run.document.levels[0].outcome, "incompatible");
    args.agents = vec!["2f386539".into()];
    let run = execute_run(&args).unwrap();
    let p = serde_json::to_value(&run.document.levels[0].preview).unwrap();
    assert_eq!(p["count"], u64::MAX.to_string());
    assert_eq!(p["bound"], "at_least");
    assert_eq!(p["price"], "116");
}

#[test]
fn ranked_walks_and_complete_door_reports_stay_under_one_agent() {
    let mut args = RunArgs {
        project: corpus_grid(),
        levels: vec!["tiny-atlas-1".into()],
        preview: Some("yen 10".into()),
        strict: true,
        ..Default::default()
    };
    let run = execute_run(&args).unwrap();
    let row = serde_json::to_value(&run.document.levels[0]).unwrap();
    assert!(!run.strict_failed);
    assert_eq!(row["preview"]["decision"], "ranked");
    assert_eq!(row["preview"]["requested"], 10);
    assert_eq!(row["agents"].as_array().unwrap().len(), 1);
    let agent = &row["agents"][0];
    assert_eq!(agent["steps"], 6);
    assert!(agent["cost"].is_null() && agent.get("visits").is_none());
    let walks = row["preview"]["alternatives"].as_array().unwrap();
    assert_eq!(walks.len(), 10);
    let mut unique = std::collections::HashSet::new();
    for (i, path) in walks.iter().enumerate() {
        let walk = path["walk"].as_str().unwrap();
        assert!(unique.insert(walk));
        assert_eq!(path["rank"], i + 1);
        assert_eq!(path["price"], if i < 8 { "6" } else { "8" });
        let mut p = (0, 0);
        let mut seen = std::collections::HashSet::from([p]);
        for step in walk.bytes() {
            match step {
                b'N' => p.1 -= 1,
                b'S' => p.1 += 1,
                b'E' => p.0 += 1,
                b'W' => p.0 -= 1,
                _ => panic!("unexpected direction"),
            }
            assert!(
                (0..4).contains(&p.0) && (0..4).contains(&p.1) && p != (1, 1) && seen.insert(p)
            );
        }
        assert_eq!(p, (3, 3));
        assert_eq!(path["price"], walk.len().to_string());
    }
    for (request, decision) in [
        ("cuts 0 1,0", "door_pairs"),
        ("cuts 0 1,0 0,1", "refused"),
        ("cuts 4 1,0 0,1 2,0 0,2", "door_pairs"),
    ] {
        args.preview = Some(request.into());
        let run = execute_run(&args).unwrap();
        let row = serde_json::to_value(&run.document.levels[0]).unwrap();
        assert_eq!(row["agents"].as_array().unwrap().len(), 1);
        let report = &row["preview"];
        assert_eq!(report["decision"], decision);
        assert!(row["agents"][0]["steps"].is_null());
        assert_eq!(run.strict_failed, decision == "refused");
        if run.strict_failed {
            assert!(report["reason"].as_str().unwrap().contains("pair limit"));
            assert!(report.get("pairs").is_none());
        } else {
            assert_eq!(row["agents"][0]["status"], "report");
            assert!(row["reason"].is_null());
            assert_eq!(report["price"], "6");
            let pairs = report["pairs"].as_array().unwrap();
            assert_eq!(
                pairs.len(),
                if request.starts_with("cuts 0") { 0 } else { 4 }
            );
            assert!(pairs.iter().all(|cut| cut["effect"] == "disconnected"));
        }
    }
}

#[test]
fn terrain_skeleton_profiles_weighted_trips_without_claiming_visits_or_a_budget() {
    let mut args = RunArgs {
        project: corpus_grid(),
        solver: "grid-astar".into(),
        levels: vec!["weighted-ridge-bands-24x24".into()],
        strict: true,
        ..Default::default()
    };
    let astar = execute_run(&args).expect("A*");
    let expected = &astar.document.levels[0].agents[0];
    assert!(expected.visits.is_some());
    args.solver = "grid-terrain-skeleton".into();
    args.budget_expansions = Some(0);
    let run = execute_run(&args).expect("Terrain Skeleton");
    assert!(!run.strict_failed);
    assert_eq!(run.document.solver, args.solver);
    let level = &run.document.levels[0];
    assert_eq!(level.outcome, "all_found");
    let agent = &level.agents[0];
    assert_eq!(agent.cost, expected.cost);
    assert_eq!(agent.steps, expected.steps);
    let row = serde_json::to_value(level).unwrap();
    assert!(row["agents"][0].get("visits").is_none());
    assert_eq!(
        row["budget_disclosure"],
        "expansion budget unavailable for this public adapter; run was unbudgeted"
    );
}

#[test]
fn fixture_level_zero_profiles_agents() {
    let result = execute_run(&RunArgs {
        project: fixtures().join("world.ldtk"),
        solver: "grid-astar".into(),
        levels: vec!["0".into()],
        ..RunArgs::default()
    })
    .expect("run");

    assert_eq!(result.document.schema, "condor-path-lab-run/v1");
    assert_eq!(result.document.solver, "grid-astar");
    assert_eq!(result.document.levels.len(), 1);
    assert_eq!(result.document.levels[0].index, 0);
    assert!(
        !result.document.levels[0].agents.is_empty()
            || matches!(
                result.document.levels[0].outcome.as_str(),
                "skipped" | "incompatible" | "all_failed"
            )
    );
}

#[test]
fn corpus_open_levels_by_glob_and_agent_prefix() {
    let world = WorldSession::open(corpus_grid()).expect("open corpus");
    let tokens = parse_level_selector("open-*").expect("parse");
    let indices = resolve_level_indices(&world.levels, &tokens).expect("resolve");
    assert!(!indices.is_empty(), "expected open-* levels in grid corpus");

    // Pick first open-* level and its first agent (if any) via a short prefix.
    let index = indices[0];
    let mut args = RunArgs {
        project: corpus_grid(),
        solver: "grid-astar".into(),
        levels: vec![world.levels[index].identifier.clone()],
        ..RunArgs::default()
    };

    // First run without agent filter.
    let full = execute_run(&args).expect("run open level");
    assert_eq!(full.document.levels.len(), 1);
    let level = &full.document.levels[0];
    if level.agents.is_empty() {
        // Some open levels may still profile with no agents depending on entity tags.
        return;
    }

    let agent_iid = level.agents[0].iid.clone();
    let prefix: String = agent_iid.chars().filter(|c| *c != '-').take(8).collect();
    args.agents = vec![prefix];
    let filtered = execute_run(&args).expect("run with agent prefix");
    assert_eq!(filtered.document.levels.len(), 1);
    let filtered_level = &filtered.document.levels[0];
    if filtered_level.outcome == "skipped" {
        // Prefix collision or miss is acceptable as long as JSON is valid.
        return;
    }
    assert_eq!(filtered_level.agents.len(), 1);
    assert_eq!(filtered_level.agents[0].iid, agent_iid);
}

#[test]
fn level_range_selects_contiguous_indices() {
    let world = WorldSession::open(corpus_grid()).expect("open");
    let tokens = parse_level_selector("0-2").expect("parse");
    let indices = resolve_level_indices(&world.levels, &tokens).expect("resolve");
    assert_eq!(indices, vec![0, 1, 2]);

    let result = execute_run(&RunArgs {
        project: corpus_grid(),
        solver: "grid-astar".into(),
        levels: vec!["0-2".into()],
        ..RunArgs::default()
    })
    .expect("run range");
    assert_eq!(result.document.levels.len(), 3);
    assert_eq!(result.document.summary.levels, 3);
}
