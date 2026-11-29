//! Integration fixtures for policy/procedure resource lint (ogrl-rs#8).

use std::fs;

use ogrl_core::bundle::read_directory;
use ogrl_core::canonical::sha256_hex;
use ogrl_core::check_policy_procedure_resources;
use ogrl_core::constraints::Severity;
use ogrl_core::yaml::ParseOptions;
use tempfile::TempDir;

const STAMP: &str = "2026-11-08T00:00:00Z";

fn write_bundle(dir: &TempDir, policy_yaml: &str) {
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
    fs::create_dir_all(dir.path().join("procedure")).unwrap();
    fs::create_dir_all(dir.path().join("policy")).unwrap();
    fs::write(dir.path().join("policy/com.example.test.yaml"), policy_yaml).unwrap();
}

#[test]
fn read_directory_bundle_runs_resource_lint() {
    let dir = TempDir::new().unwrap();
    write_bundle(
        &dir,
        &format!(
            r#"
type: policy
id: policy--com.example.test
spec_version: "0.1.0"
created: {STAMP}
modified: {STAMP}
name: Test
status: adopted
resource:
  uri: policy/missing.md
  digest:
    algorithm: sha-256
    value: "00"
"#
        ),
    );

    let bundle = read_directory(dir.path(), ParseOptions { strict: true }, None).unwrap();
    let diags = check_policy_procedure_resources(&bundle);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "missing-resource");
    assert_eq!(diags[0].severity, Severity::Error);
}

#[test]
fn procedure_digest_mismatch_in_directory_bundle() {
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
    fs::create_dir_all(dir.path().join("procedure")).unwrap();
    let doc = dir.path().join("procedure/runbook.md");
    fs::write(&doc, b"actual bytes").unwrap();
    fs::write(
        dir.path().join("procedure/com.example.run.yaml"),
        format!(
            r#"
type: procedure
id: procedure--com.example.run
spec_version: "0.1.0"
created: {STAMP}
modified: {STAMP}
name: Run
status: draft
resource:
  uri: procedure/runbook.md
  digest:
    algorithm: sha-256
    value: "deadbeef"
"#
        ),
    )
    .unwrap();

    let bundle = read_directory(dir.path(), ParseOptions { strict: true }, None).unwrap();
    let diags = check_policy_procedure_resources(&bundle);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "digest-mismatch");
    assert_eq!(diags[0].severity, Severity::Warning);

    let expected = sha256_hex(b"actual bytes");
    fs::write(
        dir.path().join("procedure/com.example.run.yaml"),
        format!(
            r#"
type: procedure
id: procedure--com.example.run
spec_version: "0.1.0"
created: {STAMP}
modified: {STAMP}
name: Run
status: draft
resource:
  uri: procedure/runbook.md
  digest:
    algorithm: sha-256
    value: "{expected}"
"#
        ),
    )
    .unwrap();
    let bundle = read_directory(dir.path(), ParseOptions { strict: true }, None).unwrap();
    assert!(check_policy_procedure_resources(&bundle).is_empty());
}
