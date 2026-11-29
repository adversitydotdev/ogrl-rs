//! SPRS scoring and POA&M eligibility (shared expectations with Fathom `tests/test_sprs.py`).

use std::collections::{HashMap, HashSet};
use std::fs;

use chrono::{TimeZone, Utc};
use serde_json::{Value, json};

use ogrl_core::graph::Graph;
use ogrl_core::model::OgrlObject;
use ogrl_core::sprs::{self, ScoringRules, scoring_rules_from_fixture};

const STAMP: &str = "2026-11-08T00:00:00Z";
const FW: &str = "framework--nist-sp-800-171-r2";
const BASELINE: &str = "baseline--ogrl-cmmc-l2";
const SYSTEM: &str = "system--com.acme.enclave";
const PROGRAM: &str = "program--com.acme.cmmc";

fn fixture_rules() -> ScoringRules {
    let raw = include_str!("fixtures/cmmc_l2_scoring.json");
    let value: Value = serde_json::from_str(raw).unwrap();
    scoring_rules_from_fixture(&value).unwrap()
}

fn req(number: &str) -> String {
    format!(
        "requirement--nist-sp-800-171-r2-{}",
        number.replace('.', "-")
    )
}

fn control_of(requirement_id: &str) -> String {
    format!(
        "control--ogrl-t-{}",
        requirement_id.split("r2-").nth(1).unwrap()
    )
}

fn library(rules: &ScoringRules) -> Vec<Value> {
    let mut objects = vec![json!({
        "type": "framework",
        "id": FW,
        "spec_version": "0.1.0",
        "created": STAMP,
        "modified": STAMP,
        "name": "NIST SP 800-171 Revision 2",
        "publisher": "NIST",
        "version": "2",
        "reproduction": "permitted"
    })];
    for rid in rules.requirements.keys() {
        let number = rid.split("r2-").nth(1).unwrap().replace('-', ".");
        let cid = control_of(rid);
        objects.push(json!({
            "type": "requirement",
            "id": rid,
            "spec_version": "0.1.0",
            "created": STAMP,
            "modified": STAMP,
            "display_id": number,
            "name": format!("Requirement {number}"),
            "framework_ref": FW,
            "class": "control"
        }));
        objects.push(json!({
            "type": "control",
            "id": cid,
            "spec_version": "0.1.0",
            "created": STAMP,
            "modified": STAMP,
            "display_id": cid.split("ogrl-").nth(1).unwrap().to_uppercase(),
            "name": format!("Control {number}"),
            "origin": "standard",
            "family": "ac",
            "statement": "Do the thing.",
            "objective": "The thing is done."
        }));
        objects.push(json!({
            "type": "mapping",
            "id": format!("mapping--{}_to_{}", cid.split("--").nth(1).unwrap(), rid.split("--").nth(1).unwrap()),
            "spec_version": "0.1.0",
            "created": STAMP,
            "modified": STAMP,
            "source_ref": cid,
            "target_ref": rid,
            "relationship": "equal-to",
            "rationale": "functional",
            "review_status": "reviewed"
        }));
    }

    let mut requirements_ext = serde_json::Map::new();
    for (id, rule) in &rules.requirements {
        let mut entry = serde_json::Map::new();
        entry.insert("practice_id".into(), json!(rule.practice_id));
        if rule.points > 0 {
            entry.insert("points".into(), json!(rule.points));
        }
        if let Some(p) = rule.partial_points {
            entry.insert("partial_points".into(), json!(p));
        }
        entry.insert("poam_eligible".into(), json!(rule.poam_eligible));
        if rule.poam_eligible_at_partial {
            entry.insert("poam_eligible_at_partial".into(), json!(true));
        }
        if rule.ssp_required {
            entry.insert("ssp_required".into(), json!(true));
        }
        requirements_ext.insert(id.clone(), Value::Object(entry));
    }

    objects.push(json!({
        "type": "baseline",
        "id": BASELINE,
        "spec_version": "0.1.0",
        "created": STAMP,
        "modified": STAMP,
        "name": "CMMC Level 2",
        "framework_refs": [FW],
        "control_refs": rules.requirements.keys().map(|id| control_of(id.as_str())).collect::<Vec<_>>(),
        "requirement_refs": rules.requirements.keys().cloned().collect::<Vec<_>>(),
        "extensions": {
            "dev.ogrl.cmmc": {
                "level": 2,
                "scoring": {
                    "max_score": rules.max_score,
                    "conditional_min_ratio": rules.conditional_min_ratio,
                    "poam_closeout_days": rules.poam_closeout_days,
                    "max_item_points": rules.max_item_points
                },
                "requirements": requirements_ext
            }
        }
    }));
    objects
}

fn organization(not_met: &HashSet<&str>, settings: Option<&Value>) -> Vec<Value> {
    let rules = fixture_rules();
    let unmet: HashSet<String> = not_met.iter().map(|n| req(n)).collect();
    let mut objects = vec![
        json!({
            "type": "system",
            "id": SYSTEM,
            "spec_version": "0.1.0",
            "created": STAMP,
            "modified": STAMP,
            "name": "Enclave"
        }),
        match settings {
            Some(s) => json!({
                "type": "program",
                "id": PROGRAM,
                "spec_version": "0.1.0",
                "created": STAMP,
                "modified": STAMP,
                "name": "CMMC L2",
                "system_ref": SYSTEM,
                "baseline_ref": BASELINE,
                "extensions": {"dev.ogrl.cmmc": s}
            }),
            None => json!({
                "type": "program",
                "id": PROGRAM,
                "spec_version": "0.1.0",
                "created": STAMP,
                "modified": STAMP,
                "name": "CMMC L2",
                "system_ref": SYSTEM,
                "baseline_ref": BASELINE
            }),
        },
    ];
    for rid in rules.requirements.keys() {
        if unmet.contains(rid) {
            continue;
        }
        let slug = rid.split("r2-").nth(1).unwrap();
        let impl_id = format!("implementation--com.acme.t-{slug}");
        objects.push(json!({
            "type": "implementation",
            "id": impl_id,
            "spec_version": "0.1.0",
            "created": STAMP,
            "modified": STAMP,
            "system_ref": SYSTEM,
            "control_ref": control_of(rid),
            "status": "implemented",
            "responsibility": "provider"
        }));
        objects.push(json!({
            "type": "evidence",
            "id": format!("evidence--com.acme.t-{slug}"),
            "spec_version": "0.1.0",
            "created": STAMP,
            "modified": STAMP,
            "name": "proof",
            "method": "link",
            "implementation_ref": impl_id,
            "valid_until": "2027-12-31"
        }));
    }
    objects
}

fn graph(not_met: &HashSet<&str>, settings: Option<&Value>) -> (Graph, String) {
    let rules = fixture_rules();
    let lib: Vec<OgrlObject> = library(&rules)
        .into_iter()
        .map(|v| OgrlObject::from_value(v).unwrap())
        .collect();
    let lib_ids: Vec<String> = lib.iter().map(|o| o.id().to_string()).collect();
    let org: Vec<OgrlObject> = organization(not_met, settings)
        .into_iter()
        .map(|v| OgrlObject::from_value(v).unwrap())
        .collect();
    let mut all = lib;
    all.extend(org);
    (Graph::new(all, lib_ids, Vec::new()), PROGRAM.into())
}

fn at() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 24, 12, 0, 0).unwrap()
}

#[test]
fn hand_worked_example_matches_shared_fixture() {
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/sprs_hand_worked_expected.json")).unwrap();
    let not_met: HashSet<&str> = ["3.1.1", "3.14.1", "3.3.2", "3.1.3", "3.13.11", "3.5.3"]
        .into_iter()
        .collect();
    let settings = json!({"partial_credit": ["IA.L2-3.5.3"]});
    let (g, program_id) = graph(&not_met, Some(&settings));
    let program = g.program(&program_id).unwrap();
    let report = sprs::compute(&g, program, at()).unwrap();
    assert_eq!(report.score, expected["score"].as_i64().unwrap() as i32);
    assert_eq!(report.met, expected["met"].as_i64().unwrap() as i32);
    assert_eq!(report.not_met, expected["not_met"].as_i64().unwrap() as i32);
    assert_eq!(report.assessable, expected["assessable"].as_bool().unwrap());
    assert_eq!(
        report.poam.eligible,
        expected["poam_eligible"].as_bool().unwrap()
    );

    let by_practice: HashMap<String, bool> = report
        .poam
        .items
        .iter()
        .map(|i| (i.practice_id.clone(), i.eligible))
        .collect();
    let exp_map = expected["poam_item_eligibility_by_practice"]
        .as_object()
        .unwrap();
    for (practice, eligible) in exp_map {
        assert_eq!(
            by_practice.get(practice).copied(),
            Some(eligible.as_bool().unwrap())
        );
    }
}

#[test]
fn baseline_extension_compute_agrees_with_rules_fixture() {
    let not_met: HashSet<&str> = ["3.1.3"].into_iter().collect();
    let (g, program_id) = graph(&not_met, None);
    let program = g.program(&program_id).unwrap();
    let from_baseline = sprs::compute(&g, program, at()).unwrap();
    let rules = fixture_rules();
    let from_rules = sprs::compute_with_rules(&g, program, at(), &rules);
    assert_eq!(from_baseline.score, from_rules.score);
}

#[test]
fn eighty_percent_boundary() {
    let rules = fixture_rules();
    let never: HashSet<String> = serde_json::from_str::<Value>(include_str!(
        "fixtures/cmmc_l2_scoring.json"
    ))
    .unwrap()["poam"]["never"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    let one_pointers: Vec<String> = rules
        .requirements
        .iter()
        .filter(|(id, r)| r.points == 1 && !never.contains(*id))
        .map(|(id, _)| id.split("r2-").nth(1).unwrap().replace('-', "."))
        .collect();
    assert!(one_pointers.len() >= 23);
    let at_line_set: HashSet<&str> = one_pointers.iter().take(22).map(String::as_str).collect();
    let below_set: HashSet<&str> = one_pointers.iter().take(23).map(String::as_str).collect();
    let (g1, p1) = graph(&at_line_set, None);
    let r1 = sprs::compute(&g1, g1.program(&p1).unwrap(), at()).unwrap();
    assert_eq!(r1.score, 88);
    assert!(r1.poam.eligible);
    let (g2, p2) = graph(&below_set, None);
    let r2 = sprs::compute(&g2, g2.program(&p2).unwrap(), at()).unwrap();
    assert_eq!(r2.score, 87);
    assert!(!r2.poam.eligible);
}

#[test]
fn fixture_file_matches_fathom_kernel_data() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/cmmc_l2_scoring.json");
    let on_disk = fs::read_to_string(&path).unwrap();
    assert!(on_disk.contains("\"max_score\": 110"));
    assert!(on_disk.contains("requirement--nist-sp-800-171-r2-3-12-4"));
}
