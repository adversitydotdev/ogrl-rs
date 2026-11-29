//! Fixture-driven rule eval tests (source: adversitydotdev/fathom `tests/test_rules.py`).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use ogrl_core::model::OgrlObject;
use ogrl_core::rules::{RuleOutcomeKind, evaluate_rule, parse_snapshot};
use ogrl_core::yaml::{self, ParseOptions};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/rule_eval");

fn load_test(name: &str) -> ogrl_core::model::Test {
    let path = PathBuf::from(FIXTURES).join(name);
    let body = fs::read_to_string(&path).expect("fixture yaml");
    let (val, _) =
        yaml::parse_yaml_with_spans(&body, ParseOptions { strict: true }).expect("parse");
    let obj = OgrlObject::from_value(val).expect("object");
    match obj {
        OgrlObject::Test(test) => test,
        other => panic!("expected test, got {other:?}"),
    }
}

fn load_snapshot(name: &str) -> ogrl_core::rules::SnapshotDocument {
    let path = PathBuf::from(FIXTURES).join(name);
    let body = fs::read_to_string(&path).expect("fixture json");
    let doc: serde_json::Value = serde_json::from_str(&body).expect("json");
    parse_snapshot(&doc).expect("snapshot")
}

#[test]
fn uniqueness_fixture_matches_fathom() {
    let test = load_test("uniqueness_test.yaml");
    let snap = load_snapshot("uniqueness_snapshot.json");
    let run = test.run.expect("run");
    let out = evaluate_rule(&run, &snap.items, &BTreeMap::new(), snap.collected);
    assert_eq!(out.outcome, RuleOutcomeKind::Fail);
    assert_eq!(out.summary, "3 of 3 selected items pass; aggregate failed");
}

#[test]
fn days_fixture_matches_fathom() {
    let test = load_test("days_test.yaml");
    let snap = load_snapshot("days_snapshot.json");
    let run = test.run.expect("run");
    let params = BTreeMap::from([("rotation_period".into(), "90 days".into())]);
    let out = evaluate_rule(&run, &snap.items, &params, snap.collected);
    assert_eq!(out.outcome, RuleOutcomeKind::Fail);
    assert_eq!(
        out.subjects
            .iter()
            .map(|s| s.external_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("b")]
    );
}
