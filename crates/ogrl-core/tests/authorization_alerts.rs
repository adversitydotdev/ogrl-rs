//! RFC 0001 0.3.0 authorization alerts (shared fixture with Fathom).

use std::fs;

use chrono::{TimeZone, Utc};
use serde::Deserialize;
use serde_json::{Value, json};

use ogrl_core::graph::Graph;
use ogrl_core::model::{Authorization, OgrlObject, readable_spec_version};
use ogrl_core::status::{authorization_alert, summarize};
use ogrl_core::time::parse_date;

const STAMP: &str = "2026-11-08T00:00:00Z";
const LIB_BASELINE: &str = "baseline--ogrl-test-auth";
const CTRL: &str = "control--ogrl-ac-01";

#[derive(Debug, Deserialize)]
struct FixtureCase {
    name: String,
    authorization: Value,
    expect_alert: bool,
}

#[derive(Debug, Deserialize)]
struct Fixture {
    evaluation_date: String,
    horizon_days: i64,
    cases: Vec<FixtureCase>,
}

#[test]
fn shared_authorization_alert_fixture() {
    let raw = include_str!("fixtures/authorization_alerts_expected.json");
    let fixture: Fixture = serde_json::from_str(raw).unwrap();
    let eval_date = parse_date(&fixture.evaluation_date).unwrap();
    let horizon = eval_date + chrono::Duration::days(fixture.horizon_days);

    for case in &fixture.cases {
        let auth: Authorization = serde_json::from_value(case.authorization.clone()).unwrap();
        let got = authorization_alert(&auth, horizon);
        assert_eq!(got, case.expect_alert, "case {:?}", case.name);
    }
}

#[test]
fn accepts_spec_version_0_3_0_and_optional_authorization_expires() {
    assert!(readable_spec_version("0.3.0"));
    let obj = OgrlObject::from_value(json!({
        "type": "system", "id": "system--com.acme.prod",
        "spec_version": "0.3.0", "created": STAMP, "modified": STAMP,
        "name": "Prod",
        "parties": [{
            "party_ref": "party--com.example.saas",
            "role": "subservice",
            "authorization": {
                "identifier": "FR-1234567890",
                "authorized": "2025-06-01",
                "review_by": "2026-06-01"
            }
        }]
    }))
    .expect("0.3.0 system with authorization lacking expires");
    assert_eq!(obj.spec_version(), "0.3.0");
}

fn minimal_program_graph(system_parties: Value) -> Graph {
    let library = vec![
        json!({
            "type": "control", "id": CTRL, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "display_id": "OGRL-AC-01", "name": "Unique identities",
            "origin": "standard", "statement": "Assign unique identities.",
            "objective": "One owner per account."
        }),
        json!({
            "type": "baseline", "id": LIB_BASELINE, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "name": "Test", "control_refs": [CTRL]
        }),
    ];
    let lib_ids: Vec<String> = library
        .iter()
        .filter_map(|v| v.get("id").and_then(|x| x.as_str()).map(str::to_string))
        .collect();
    let org = vec![
        json!({
            "type": "component", "id": "component--com.example.idp",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "IdP", "kind": "service"
        }),
        json!({
            "type": "system", "id": "system--com.acme.prod",
            "spec_version": "0.3.0", "created": STAMP, "modified": STAMP,
            "name": "Prod",
            "component_refs": ["component--com.example.idp"],
            "parties": system_parties
        }),
        json!({
            "type": "program", "id": "program--com.acme.p",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "P", "system_ref": "system--com.acme.prod",
            "baseline_ref": LIB_BASELINE
        }),
        json!({
            "type": "implementation", "id": "implementation--com.example.idp-ac-01",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "origin": "provider", "component_ref": "component--com.example.idp",
            "control_ref": CTRL, "status": "implemented", "responsibility": "provider"
        }),
        json!({
            "type": "evidence", "id": "evidence--com.example.soc2",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "SOC 2", "method": "attestation",
            "implementation_ref": "implementation--com.example.idp-ac-01",
            "valid_until": "2027-06-01",
            "resource": {
                "uri": "https://example.com/soc2.pdf",
                "digest": { "algorithm": "sha-256", "value": "00" }
            }
        }),
    ];
    let objs: Vec<OgrlObject> = library
        .into_iter()
        .chain(org)
        .map(|v| OgrlObject::from_value(v).unwrap())
        .collect();
    Graph::new(objs, lib_ids, vec![])
}

#[test]
fn past_expires_alerts_without_changing_control_status() {
    let parties = json!([{
        "party_ref": "party--com.example.saas",
        "role": "subservice",
        "authorization": {
            "identifier": "FR-past",
            "authorized": "2024-01-01",
            "expires": "2026-01-01"
        }
    }]);
    let graph = minimal_program_graph(parties);
    let at = Utc.with_ymd_and_hms(2026, 11, 9, 0, 0, 0).unwrap();
    let program = graph.program("program--com.acme.p").unwrap();
    let sum = summarize(&graph, program, at);
    assert_eq!(sum.authorization_alerts, 1);
    let st = ogrl_core::status::evaluate(&graph, program, at, None);
    let c = st.controls.iter().find(|c| c.control_id == CTRL).unwrap();
    assert_eq!(c.state, "met");
}

#[test]
fn fixture_file_on_disk_matches_embedded_copy() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/authorization_alerts_expected.json");
    let disk = fs::read_to_string(path).unwrap();
    let embedded = include_str!("fixtures/authorization_alerts_expected.json");
    assert_eq!(disk, embedded);
}
