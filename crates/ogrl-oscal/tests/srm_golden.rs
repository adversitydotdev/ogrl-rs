//! Golden tests for the shared responsibility matrix renderer.

use chrono::{TimeZone, Utc};
use serde_json::json;

use ogrl_core::graph::Graph;
use ogrl_core::model::OgrlObject;
use ogrl_oscal::{build_srm_table, render_srm_csv, render_srm_markdown};

const STAMP: &str = "2026-11-08T00:00:00Z";
const FW: &str = "framework--nist-sp-800-53-r5";
const REQ_AC2: &str = "requirement--nist-sp-800-53-r5-ac-2";
const C1: &str = "control--ogrl-ac-01";
const C2: &str = "control--ogrl-ac-02";
const C3: &str = "control--ogrl-ac-03";
const BASELINE: &str = "baseline--ogrl-srm-fixture";
const MAP_AC2: &str = "mapping--ogrl-ac-01_to_ac-2";
const MAP_AC2_C2: &str = "mapping--ogrl-ac-02_to_ac-2";
const COMP: &str = "component--com.example.idp";
const PARTY_SUB: &str = "party--com.example.msp";

fn library() -> Vec<OgrlObject> {
    vec![
        OgrlObject::from_value(json!({
            "type": "framework", "id": FW, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "name": "NIST SP 800-53 r5", "publisher": "NIST", "version": "5.2.0",
            "reproduction": "permitted"
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "requirement", "id": REQ_AC2, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "name": "Account Management", "display_id": "AC-2",
            "framework_ref": FW, "class": "control",
            "statement": "Manage accounts."
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "control", "id": C1, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "display_id": "OGRL-AC-01", "name": "Unique identities",
            "origin": "standard", "statement": "Assign unique identities.",
            "objective": "One owner per account."
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "control", "id": C2, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "display_id": "OGRL-AC-02", "name": "Access review",
            "origin": "standard", "statement": "Review accounts.",
            "objective": "Stale accounts removed."
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "control", "id": C3, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "display_id": "OGRL-AC-03", "name": "Subservice control",
            "origin": "standard", "statement": "Delegate review.",
            "objective": "Subservice performs review."
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "mapping", "id": MAP_AC2, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "source_ref": C1, "target_ref": REQ_AC2,
            "relationship": "equal-to", "review_status": "reviewed"
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "mapping", "id": MAP_AC2_C2, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "source_ref": C2, "target_ref": REQ_AC2,
            "relationship": "subset-of", "review_status": "reviewed"
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "mapping", "id": "mapping--ogrl-ac-03_to_ac-2",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "source_ref": C3, "target_ref": REQ_AC2,
            "relationship": "subset-of", "review_status": "reviewed"
        }))
        .unwrap(),
        OgrlObject::from_value(json!({
            "type": "baseline", "id": BASELINE, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "name": "SRM fixture",
            "framework_refs": [FW],
            "control_refs": [C1, C2, C3],
            "requirement_refs": [REQ_AC2],
            "extensions": {
                "dev.ogrl.cmmc": {
                    "requirements": {
                        REQ_AC2: { "practice": "AC.L2-3.1.7" }
                    }
                }
            }
        }))
        .unwrap(),
    ]
}

fn graph() -> Graph {
    let lib = library();
    let lib_ids: Vec<String> = lib.iter().map(|o| o.id().to_string()).collect();
    let mut objs = lib;
    let mut prov_ids = Vec::new();

    let org = vec![
        json!({
            "type": "party", "id": PARTY_SUB, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "name": "ManagedSec", "kind": "organization"
        }),
        json!({
            "type": "component", "id": COMP, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "name": "IdP", "kind": "service"
        }),
        json!({
            "type": "system", "id": "system--com.acme.prod",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "Prod", "component_refs": [COMP]
        }),
        json!({
            "type": "program", "id": "program--com.acme.p",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "P", "system_ref": "system--com.acme.prod",
            "baseline_ref": BASELINE
        }),
        // Org company row at system level for C1.
        json!({
            "type": "implementation", "id": "implementation--com.acme.ac-01",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "system_ref": "system--com.acme.prod", "control_ref": C1,
            "status": "implemented", "responsibility": "provider"
        }),
        // Shared provider half on component for C2.
        json!({
            "type": "implementation", "id": "implementation--com.example.idp-ac-02",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "origin": "provider", "component_ref": COMP,
            "control_ref": C2, "status": "implemented", "responsibility": "shared",
            "customer_responsibility": "Review guests."
        }),
        json!({
            "type": "implementation", "id": "implementation--com.acme.ac-02",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "system_ref": "system--com.acme.prod", "control_ref": C2,
            "status": "implemented", "responsibility": "shared"
        }),
        json!({
            "type": "evidence", "id": "evidence--com.acme.review",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "Review", "method": "link",
            "implementation_ref": "implementation--com.acme.ac-02",
            "valid_until": "2027-01-01"
        }),
        json!({
            "type": "evidence", "id": "evidence--com.example.idp-ev",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "IdP attestation", "method": "attestation",
            "implementation_ref": "implementation--com.example.idp-ac-02",
            "valid_until": "2027-06-01",
            "resource": {
                "uri": "https://example.com/soc2.pdf",
                "digest": { "algorithm": "sha-256", "value": "00" }
            }
        }),
        // Subservice row on component for C3.
        json!({
            "type": "implementation", "id": "implementation--com.acme.ac-03",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "component_ref": COMP, "control_ref": C3,
            "status": "implemented", "responsibility": "subservice",
            "subservice_ref": PARTY_SUB
        }),
    ];

    for v in org {
        let is_prov = v.get("origin").and_then(|x| x.as_str()) == Some("provider");
        let obj = OgrlObject::from_value(v).unwrap();
        if is_prov {
            prov_ids.push(obj.id().to_string());
        }
        objs.push(obj);
    }

    Graph::new(objs, lib_ids, prov_ids)
}

#[test]
fn srm_golden_labels_and_statuses() {
    let g = graph();
    let prog = g.program("program--com.acme.p").unwrap();
    let at = Utc.with_ymd_and_hms(2026, 11, 9, 0, 0, 0).unwrap();
    let table = build_srm_table(&g, prog, at);

    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.component_names, vec!["IdP".to_string()]);

    let c1 = table
        .rows
        .iter()
        .find(|r| r.control_id == C1)
        .expect("C1 row");
    assert_eq!(c1.requirement_title, "AC.L2-3.1.7");
    assert_eq!(c1.system_level.responsibility, "company");
    assert_eq!(c1.system_level.authored_status, "implemented");

    let c2 = table
        .rows
        .iter()
        .find(|r| r.control_id == C2)
        .expect("C2 row");
    assert_eq!(c2.system_level.responsibility, "shared");
    assert_eq!(c2.columns[0].responsibility, "inherited (IdP)");
    assert_eq!(c2.columns[0].authored_status, "implemented");
    assert_eq!(c2.control_status, "met");

    let c3 = table
        .rows
        .iter()
        .find(|r| r.control_id == C3)
        .expect("C3 row");
    assert_eq!(c3.columns[0].responsibility, "inherited (ManagedSec)");
}

#[test]
fn srm_golden_csv_and_markdown_stable() {
    let g = graph();
    let prog = g.program("program--com.acme.p").unwrap();
    let at = Utc.with_ymd_and_hms(2026, 11, 9, 0, 0, 0).unwrap();
    let table = build_srm_table(&g, prog, at);

    let csv = render_srm_csv(&table);
    let md = render_srm_markdown(&table);

    assert!(csv.contains("company"));
    assert!(csv.contains("inherited (IdP)"));
    assert!(csv.contains("inherited (ManagedSec)"));
    assert!(md.contains("AC.L2-3.1.7"));
    assert_eq!(csv, render_srm_csv(&table));
    assert_eq!(md, render_srm_markdown(&table));
    assert_eq!(table.rows[0].requirement_display, "AC-2");
}
