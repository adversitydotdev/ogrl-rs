//! CLI tests for `ogrl fmt` comment preservation and `--drop-comments`.

use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

fn ogrl() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ogrl"))
}

fn write_file(dir: &Path, name: &str, body: &str) {
    fs::write(dir.join(name), body).unwrap();
}

const IMPL: &str = "\
---
# top comment
type: implementation
id: implementation--com.acme.x
spec_version: \"0.1.0\"
created: 2026-11-08T00:00:00Z
modified: 2026-11-08T00:00:00Z
status: implemented
responsibility: provider
# moves with component_ref
component_ref: component--dev.x.y
narrative: x  # trailing
";

#[test]
fn fmt_preserves_comments_and_is_idempotent() {
    let dir = TempDir::new().unwrap();
    write_file(dir.path(), "impl.yaml", IMPL);

    let out = ogrl()
        .args(["fmt", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let formatted = fs::read_to_string(dir.path().join("impl.yaml")).unwrap();
    assert!(formatted.starts_with("# top comment\n"), "{formatted}");
    assert!(formatted.contains("# moves with component_ref\ncomponent_ref:"));
    assert!(formatted.contains("narrative: x  # trailing"));
    assert!(!formatted.starts_with("---"));

    let check = ogrl()
        .args(["fmt", "--check", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
    assert!(String::from_utf8_lossy(&check.stdout).contains("ok:"));
}

#[test]
fn fmt_check_reports_would_reformat_without_dropping() {
    let dir = TempDir::new().unwrap();
    write_file(dir.path(), "impl.yaml", IMPL);
    let check = ogrl()
        .args([
            "fmt",
            "--check",
            dir.path().join("impl.yaml").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!check.status.success());
    let stdout = String::from_utf8_lossy(&check.stdout);
    assert!(stdout.contains("would reformat impl.yaml"), "{stdout}");
    assert!(!stdout.contains("would drop"), "{stdout}");
    // File is unchanged in check mode.
    assert_eq!(
        fs::read_to_string(dir.path().join("impl.yaml")).unwrap(),
        IMPL
    );
}

#[test]
fn fmt_lists_changed_paths_then_summary() {
    let dir = TempDir::new().unwrap();
    write_file(dir.path(), "impl.yaml", IMPL);

    let out = ogrl()
        .args(["fmt", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("formatted impl.yaml\n"), "{stdout}");
    assert!(stdout.contains("formatted 1 of 1 file(s)"), "{stdout}");
}

#[test]
fn fmt_quiet_omits_per_file_lines() {
    let dir = TempDir::new().unwrap();
    write_file(dir.path(), "impl.yaml", IMPL);

    let out = ogrl()
        .args(["fmt", "--quiet", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("formatted impl.yaml"), "{stdout}");
    assert!(stdout.contains("formatted 1 of 1 file(s)"), "{stdout}");
}

#[test]
fn fmt_check_quiet_omits_would_reformat_lines() {
    let dir = TempDir::new().unwrap();
    write_file(dir.path(), "impl.yaml", IMPL);
    let check = ogrl()
        .args([
            "fmt",
            "--check",
            "--quiet",
            dir.path().join("impl.yaml").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!check.status.success());
    let stdout = String::from_utf8_lossy(&check.stdout);
    assert!(!stdout.contains("would reformat"), "{stdout}");
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(stderr.contains("need formatting"), "{stderr}");
}

#[test]
fn fmt_drop_comments_strips_body_comments() {
    let dir = TempDir::new().unwrap();
    write_file(dir.path(), "impl.yaml", IMPL);
    let out = ogrl()
        .args([
            "fmt",
            "--drop-comments",
            dir.path().join("impl.yaml").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let formatted = fs::read_to_string(dir.path().join("impl.yaml")).unwrap();
    assert!(formatted.starts_with("# top comment\n"), "{formatted}");
    assert!(
        !formatted.contains("# moves with component_ref"),
        "{formatted}"
    );
    assert!(!formatted.contains("# trailing"), "{formatted}");
}

const DIGEST_HEX: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

const POLICY_BARE_DIGEST: &str = "\
type: policy
id: policy--com.example.p
spec_version: \"0.1.0\"
created: \"2026-11-08T00:00:00Z\"
modified: \"2026-11-08T00:00:00Z\"
name: Example
resource:
  digest:
    algorithm: sha-256
    value: ";
// status follows resource in canonical key order (alphabetical after envelope).
const POLICY_BARE_DIGEST_TAIL: &str = "status: adopted\n";

const POLICY_QUOTED_DIGEST: &str = "\
type: policy
id: policy--com.example.p
spec_version: \"0.1.0\"
created: \"2026-11-08T00:00:00Z\"
modified: \"2026-11-08T00:00:00Z\"
name: Example
resource:
  digest:
    algorithm: sha-256
    value: \"abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789\"
status: adopted
";

#[test]
fn fmt_quotes_resource_digest_value() {
    let dir = TempDir::new().unwrap();
    write_file(
        dir.path(),
        "policy.yaml",
        &format!("{POLICY_BARE_DIGEST}{DIGEST_HEX}\n{POLICY_BARE_DIGEST_TAIL}"),
    );

    let out = ogrl()
        .args(["fmt", dir.path().join("policy.yaml").to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let formatted = fs::read_to_string(dir.path().join("policy.yaml")).unwrap();
    assert!(
        formatted.contains(&format!("value: \"{DIGEST_HEX}\"")),
        "{formatted}"
    );

    let check = ogrl()
        .args([
            "fmt",
            "--check",
            dir.path().join("policy.yaml").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "stdout: {}",
        String::from_utf8_lossy(&check.stdout)
    );
}

#[test]
fn fmt_check_flags_bare_resource_digest_value() {
    let dir = TempDir::new().unwrap();
    write_file(
        dir.path(),
        "policy.yaml",
        &format!("{POLICY_BARE_DIGEST}{DIGEST_HEX}\n{POLICY_BARE_DIGEST_TAIL}"),
    );

    let check = ogrl()
        .args([
            "fmt",
            "--check",
            dir.path().join("policy.yaml").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!check.status.success());
    let stdout = String::from_utf8_lossy(&check.stdout);
    assert!(stdout.contains("would reformat"), "{stdout}");
}

#[test]
fn fmt_check_accepts_quoted_resource_digest_value() {
    let dir = TempDir::new().unwrap();
    write_file(dir.path(), "policy.yaml", POLICY_QUOTED_DIGEST);

    let check = ogrl()
        .args([
            "fmt",
            "--check",
            dir.path().join("policy.yaml").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
}
