//! CLI tests for `ogrl bundle snapshot`.

use std::fs;
use std::io::Read;
use std::process::Command;

use flate2::read::GzDecoder;
use ogrl_core::canonical::sha256_hex;
use tar::Archive;
use tempfile::TempDir;

fn ogrl() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ogrl"))
}

const STAMP: &str = "2026-11-08T00:00:00Z";

fn write_minimal_repo(dir: &tempfile::TempDir, body: &[u8], bad_placeholder: bool) {
    fs::write(
        dir.path().join("bundle.yaml"),
        "type: bundle\nid: bundle--test\nspec_version: 0.2.0\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join("policy")).unwrap();
    let digest = sha256_hex(body);
    let name = if bad_placeholder {
        "Has {{ BAD }} placeholder"
    } else {
        "Clean policy"
    };
    let yaml = format!(
        "type: policy\nid: policy--com.example.cli\nspec_version: 0.2.0\ncreated: {STAMP}\nmodified: {STAMP}\nname: {name}\nstatus: adopted\nresource:\n  uri: policy/doc.md\n  digest:\n    algorithm: sha-256\n    value: {digest}\n"
    );
    fs::write(dir.path().join("policy/com.example.cli.yaml"), yaml).unwrap();
    fs::write(dir.path().join("policy/doc.md"), body).unwrap();
}

#[test]
fn bundle_snapshot_writes_tar_gz_with_body_beside_object() {
    let dir = TempDir::new().unwrap();
    let body = b"cli integration body bytes";
    write_minimal_repo(&dir, body, false);

    let out = dir.path().join("snap.tar.gz");
    let run = ogrl()
        .args([
            "bundle",
            "snapshot",
            dir.path().to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "stderr: {}\nstdout: {}",
        String::from_utf8_lossy(&run.stderr),
        String::from_utf8_lossy(&run.stdout)
    );
    assert!(out.is_file());

    let bytes = fs::read(&out).unwrap();
    let decoder = GzDecoder::new(&bytes[..]);
    let mut tar = Archive::new(decoder);
    let mut paths = Vec::new();
    let mut body_bytes = None;
    for entry in tar.entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().to_string_lossy().into_owned();
        if path == "policy/com.example.cli.body" {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).unwrap();
            body_bytes = Some(buf);
        }
        paths.push(path);
    }
    paths.sort();
    assert!(paths.contains(&"bundle.yaml".to_string()));
    assert!(paths.contains(&"policy/com.example.cli.yaml".to_string()));
    assert!(paths.contains(&"policy/com.example.cli.body".to_string()));
    assert_eq!(body_bytes.as_deref(), Some(body.as_slice()));
}

#[test]
fn bundle_snapshot_refuses_unrendered_placeholder() {
    let dir = TempDir::new().unwrap();
    write_minimal_repo(&dir, b"ok", true);
    let out = dir.path().join("snap.tar.gz");
    let run = ogrl()
        .args([
            "bundle",
            "snapshot",
            dir.path().to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!run.status.success());
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        stderr.contains("unrendered-placeholder"),
        "stderr: {stderr}"
    );
    assert!(!out.exists());
}
