//! Lint `reference-without-description` on implementation external_references (ogrl-rs#21).

use std::fs;

use ogrl_core::bundle::read_directory;
use ogrl_core::constraints::{
    REFERENCE_WITHOUT_DESCRIPTION, Severity, StorageOrigin, Violation, check, check_graph_parallel,
};
use ogrl_core::graph::Graph;
use ogrl_core::model::OgrlObject;
use ogrl_core::yaml::ParseOptions;
use serde_json::{Value, json};
use tempfile::TempDir;

const STAMP: &str = "2026-11-08T00:00:00Z";
const C1: &str = "control--ogrl-ac-01";
const LIB_BASELINE: &str = "baseline--ogrl-soc2";

fn library_objects() -> Vec<OgrlObject> {
    let raw = vec![
        json!({
            "type": "control", "id": C1, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "display_id": "OGRL-AC-01", "name": "Unique identities",
            "origin": "standard", "statement": "Assign unique identities.",
            "objective": "One owner per account."
        }),
        json!({
            "type": "baseline", "id": LIB_BASELINE, "spec_version": "0.1.0",
            "created": STAMP, "modified": STAMP,
            "name": "Test", "control_refs": [C1]
        }),
    ];
    raw.into_iter()
        .map(|v| OgrlObject::from_value(v).unwrap())
        .collect()
}

fn base_org() -> Vec<Value> {
    vec![
        json!({
            "type": "component", "id": "component--com.example.idp",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "IdP", "kind": "service"
        }),
        json!({
            "type": "system", "id": "system--com.acme.prod",
            "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
            "name": "Prod", "component_refs": ["component--com.example.idp"]
        }),
    ]
}

fn implementation_with_references(origin: &str) -> Value {
    json!({
        "type": "implementation", "id": "implementation--com.acme.ac-01",
        "spec_version": "0.1.0", "created": STAMP, "modified": STAMP,
        "origin": origin,
        "system_ref": "system--com.acme.prod",
        "control_ref": C1, "status": "implemented", "responsibility": "provider",
        "external_references": [
            {
                "source": "Security register",
                "description": "supports: Shared accounts are listed and reviewed quarterly (register p. 12)"
            },
            {
                "source": "AWS",
                "url": "https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials.html"
            }
        ]
    })
}

fn graph_with_impl(origin: &str) -> Graph {
    let lib = library_objects();
    let lib_ids: Vec<String> = lib.iter().map(|o| o.id().to_string()).collect();
    let mut objs = lib;
    let mut extra = base_org();
    extra.push(implementation_with_references(origin));
    for v in extra {
        objs.push(OgrlObject::from_value(v).unwrap());
    }
    Graph::new(objs, lib_ids, vec![])
}

fn reference_without_description_diags(v: &[Violation]) -> Vec<&Violation> {
    v.iter()
        .filter(|x| x.code.as_deref() == Some(REFERENCE_WITHOUT_DESCRIPTION))
        .collect()
}

#[test]
fn organization_implementation_warns_once_per_undescribed_reference() {
    let g = graph_with_impl("organization");
    let obj = g.get("implementation--com.acme.ac-01").unwrap();
    let v = check(obj, &g, StorageOrigin::Organization);
    let refs = reference_without_description_diags(&v);
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].severity, Severity::Warning);
    assert_eq!(refs[0].pointer, "/external_references/1/description");
    assert!(refs[0].detail.contains("supports:"));
}

#[test]
fn provider_implementation_same_warning_as_organization() {
    let lib = library_objects();
    let lib_ids: Vec<String> = lib.iter().map(|o| o.id().to_string()).collect();
    let mut objs = lib;
    let mut extra = base_org();
    extra.push(implementation_with_references("provider"));
    for v in extra {
        objs.push(OgrlObject::from_value(v).unwrap());
    }
    let prov_ids = vec!["implementation--com.acme.ac-01".to_string()];
    let g = Graph::new(objs, lib_ids, prov_ids);

    let obj = g.get("implementation--com.acme.ac-01").unwrap();
    let v = check(obj, &g, StorageOrigin::Provider);
    let refs = reference_without_description_diags(&v);
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].severity, Severity::Warning);
}

#[test]
fn directory_bundle_fixture_emits_reference_without_description() {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("bundle.yaml"),
        format!(
            r#"
type: bundle
id: bundle--test
spec_version: "0.1.0"
created: {STAMP}
modified: {STAMP}
"#
        ),
    )
    .unwrap();
    fs::create_dir_all(dir.path().join("implementation")).unwrap();
    fs::write(
        dir.path().join("implementation/com.acme.ac-01.yaml"),
        format!(
            r#"
type: implementation
id: implementation--com.acme.ac-01
spec_version: "0.1.0"
created: {STAMP}
modified: {STAMP}
system_ref: system--com.acme.prod
control_ref: {C1}
status: implemented
responsibility: provider
external_references:
  - source: Security register
    description: "supports: quarterly review (register p. 12)"
  - source: Vendor guide
    url: https://example.com/guide
"#
        ),
    )
    .unwrap();
    fs::write(
        dir.path().join("system.yaml"),
        format!(
            r#"
type: system
id: system--com.acme.prod
spec_version: "0.1.0"
created: {STAMP}
modified: {STAMP}
name: Prod
"#
        ),
    )
    .unwrap();
    fs::write(
        dir.path().join("control.yaml"),
        format!(
            r#"
type: control
id: {C1}
spec_version: "0.1.0"
created: {STAMP}
modified: {STAMP}
display_id: OGRL-AC-01
name: Unique identities
origin: standard
statement: Assign unique identities.
objective: One owner per account.
"#
        ),
    )
    .unwrap();

    let bundle = read_directory(dir.path(), ParseOptions { strict: true }, None).unwrap();
    let graph = bundle.to_graph();
    let meta: std::collections::HashMap<_, _> = bundle
        .objects
        .iter()
        .map(|lo| {
            (
                lo.object.id().to_string(),
                (lo.file.clone(), Some(&lo.spans), lo.origin),
            )
        })
        .collect();

    let diags = check_graph_parallel(
        &graph,
        |id| {
            meta.get(id)
                .map(|(_, _, o)| *o)
                .unwrap_or(StorageOrigin::Library)
        },
        |id| match meta.get(id) {
            Some((f, spans, _)) => (f.clone(), *spans),
            None => (None, None),
        },
    );
    let hits: Vec<_> = diags
        .iter()
        .filter(|d| d.code == REFERENCE_WITHOUT_DESCRIPTION)
        .collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].severity, Severity::Warning);
    assert_eq!(
        hits[0].object_id.as_deref(),
        Some("implementation--com.acme.ac-01")
    );
    assert_eq!(hits[0].pointer, "/external_references/1/description");
}
