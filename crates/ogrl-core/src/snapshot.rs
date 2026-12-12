//! Repository-form bundle snapshot (RFC 0002 section 8, ogrl-rs#11).

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::Value;
use tar::{Builder, Header};
use thiserror::Error;

use crate::bundle::LoadedBundle;
use crate::constraints::{Diagnostic, Severity};
use crate::model::{ObjectType, OgrlObject};
use crate::resources::{check_policy_procedure_resources, object_body_path, read_document_bytes};

const SNAPSHOT_MTIME: u64 = 0;

#[derive(Debug, Error)]
pub enum SnapshotError {
    #[error("bundle snapshot requires a repository-form directory root")]
    MissingBundleRoot,
    #[error("bundle.yaml is missing under {0}")]
    MissingManifest(PathBuf),
    #[error("{path}: {detail}")]
    Io { path: PathBuf, detail: String },
    #[error("{0}")]
    Tar(String),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SnapshotOptions {
    pub allow_placeholders: bool,
}

pub fn collect_snapshot_diagnostics(
    bundle: &LoadedBundle,
    options: SnapshotOptions,
) -> Vec<Diagnostic> {
    let mut out = check_policy_procedure_resources(bundle);
    if !options.allow_placeholders {
        out.extend(check_unrendered_placeholders(bundle));
    }
    out.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.line.cmp(&b.line))
            .then(a.object_id.cmp(&b.object_id))
            .then(a.pointer.cmp(&b.pointer))
    });
    out
}

pub fn build_snapshot_tar_gz(bundle: &LoadedBundle) -> Result<Vec<u8>, SnapshotError> {
    let root = bundle
        .bundle_root
        .as_deref()
        .ok_or(SnapshotError::MissingBundleRoot)?;

    let manifest_path = root.join("bundle.yaml");
    if !manifest_path.is_file() {
        return Err(SnapshotError::MissingManifest(manifest_path));
    }

    let mut entries: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    let manifest_bytes = fs::read(&manifest_path).map_err(|e| SnapshotError::Io {
        path: manifest_path.clone(),
        detail: e.to_string(),
    })?;
    entries.insert("bundle.yaml".into(), manifest_bytes);

    for lo in &bundle.objects {
        let Some(file) = lo.file.as_ref() else {
            continue;
        };
        let rel = file
            .strip_prefix(root)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");
        let bytes = fs::read(file).map_err(|e| SnapshotError::Io {
            path: file.clone(),
            detail: e.to_string(),
        })?;
        entries.insert(rel, bytes);

        let (body_rel, body_bytes) = match &lo.object {
            OgrlObject::Policy(p) => {
                policy_procedure_body(root, p.id.as_str(), p.resource.as_ref())
            }
            OgrlObject::Procedure(p) => {
                policy_procedure_body(root, p.id.as_str(), p.resource.as_ref())
            }
            _ => (None, None),
        };
        if let (Some(rel), Some(bytes)) = (body_rel, body_bytes) {
            entries.insert(rel, bytes);
        }
    }

    encode_tar_gz(&entries).map_err(SnapshotError::Tar)
}

fn policy_procedure_body(
    root: &Path,
    object_id: &str,
    resource: Option<&crate::model::Resource>,
) -> (Option<String>, Option<Vec<u8>>) {
    let Some(rel) = object_body_path(object_id) else {
        return (None, None);
    };
    let Some(bytes) = read_document_bytes(root, object_id, resource) else {
        return (Some(rel), None);
    };
    (Some(rel), Some(bytes))
}

fn encode_tar_gz(entries: &BTreeMap<String, Vec<u8>>) -> Result<Vec<u8>, String> {
    let mut tar_buf = Vec::new();
    {
        let mut builder = Builder::new(&mut tar_buf);
        for (path, bytes) in entries {
            let mut header = Header::new_gnu();
            header.set_path(path).map_err(|e| e.to_string())?;
            header.set_size(bytes.len() as u64);
            header.set_mtime(SNAPSHOT_MTIME);
            header.set_uid(0);
            header.set_gid(0);
            header.set_mode(0o644);
            header.set_cksum();
            builder
                .append(&header, &bytes[..])
                .map_err(|e| e.to_string())?;
        }
        builder.finish().map_err(|e| e.to_string())?;
    }

    let mut gz_buf = Vec::new();
    {
        let mut enc = GzEncoder::new(&mut gz_buf, Compression::new(9));
        enc.write_all(&tar_buf).map_err(|e| e.to_string())?;
        enc.finish().map_err(|e| e.to_string())?;
    }
    Ok(gz_buf)
}

fn check_unrendered_placeholders(bundle: &LoadedBundle) -> Vec<Diagnostic> {
    let root = match bundle.bundle_root.as_deref() {
        Some(r) => r,
        None => return Vec::new(),
    };

    let mut out = Vec::new();
    for lo in &bundle.objects {
        let object_type = lo.object.object_type();
        let value = lo.object.to_json_value();
        scan_value_for_placeholders(
            &mut out,
            &value,
            "",
            object_type,
            lo.object.id(),
            lo.file.as_ref(),
        );

        let body_scan = match &lo.object {
            OgrlObject::Policy(p) => scan_document_body(root, &p.id, p.resource.as_ref(), lo),
            OgrlObject::Procedure(p) => scan_document_body(root, &p.id, p.resource.as_ref(), lo),
            _ => Vec::new(),
        };
        out.extend(body_scan);
    }
    out
}

fn scan_document_body(
    root: &Path,
    object_id: &str,
    resource: Option<&crate::model::Resource>,
    lo: &crate::bundle::LoadedObject,
) -> Vec<Diagnostic> {
    let Some(bytes) = read_document_bytes(root, object_id, resource) else {
        return Vec::new();
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let body_rel = object_body_path(object_id).unwrap_or_default();
    push_placeholder_hits(
        &mut out,
        text,
        "/body",
        ObjectType::Policy,
        object_id,
        lo.file.as_ref(),
        &body_rel,
    );
    out
}

fn scan_value_for_placeholders(
    out: &mut Vec<Diagnostic>,
    value: &Value,
    pointer: &str,
    object_type: ObjectType,
    object_id: &str,
    file: Option<&PathBuf>,
) {
    match value {
        Value::String(s) => {
            push_placeholder_hits(out, s, pointer, object_type, object_id, file, pointer);
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let child = if pointer.is_empty() {
                    format!("/{i}")
                } else {
                    format!("{pointer}/{i}")
                };
                scan_value_for_placeholders(out, item, &child, object_type, object_id, file);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                if key == "type" {
                    continue;
                }
                let child = if pointer.is_empty() {
                    format!("/{key}")
                } else {
                    format!("{pointer}/{key}")
                };
                scan_value_for_placeholders(out, item, &child, object_type, object_id, file);
            }
        }
        _ => {}
    }
}

fn push_placeholder_hits(
    out: &mut Vec<Diagnostic>,
    text: &str,
    pointer: &str,
    object_type: ObjectType,
    object_id: &str,
    file: Option<&PathBuf>,
    detail_pointer: &str,
) {
    if text.contains("{{ $") {
        out.push(Diagnostic {
            severity: Severity::Error,
            code: "template-placeholder".into(),
            object_id: Some(object_id.to_string()),
            file: file.cloned(),
            line: None,
            col: None,
            pointer: detail_pointer.to_string(),
            detail: "unrendered template placeholder (`{{ $`)".into(),
            conflict: false,
        });
    }
    if text.contains("{{ ") && !placeholder_allowed(pointer, object_type) {
        out.push(Diagnostic {
            severity: Severity::Error,
            code: "unrendered-placeholder".into(),
            object_id: Some(object_id.to_string()),
            file: file.cloned(),
            line: None,
            col: None,
            pointer: detail_pointer.to_string(),
            detail: "unrendered placeholder (`{{ `)".into(),
            conflict: false,
        });
    }
}

fn placeholder_allowed(pointer: &str, object_type: ObjectType) -> bool {
    match object_type {
        ObjectType::Control => pointer == "/statement" || pointer == "/objective",
        ObjectType::Requirement => {
            pointer.starts_with("/objectives/")
                && pointer.ends_with("/statement")
                && pointer.split('/').nth(2).is_some_and(|seg| !seg.is_empty())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::{LoadedBundle, LoadedObject};
    use crate::canonical::sha256_hex;
    use crate::constraints::StorageOrigin;
    use crate::model::OgrlObject;
    use crate::yaml::SpanMap;
    use flate2::read::GzDecoder;
    use serde_json::json;
    use std::io::Read;
    use tar::Archive;
    use tempfile::TempDir;

    const STAMP: &str = "2026-11-08T00:00:00Z";

    fn write_minimal_bundle(root: &Path, body: &[u8], include_placeholder: bool) {
        fs::write(
            root.join("bundle.yaml"),
            "type: bundle\nid: bundle--test\nspec_version: 0.2.0\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("policy")).unwrap();
        let digest = sha256_hex(body);
        let stmt = if include_placeholder {
            "Title with {{ BAD }} text"
        } else {
            "Adopted policy"
        };
        let yaml = format!(
            "type: policy\nid: policy--com.example.snapshot\nspec_version: 0.2.0\ncreated: {STAMP}\nmodified: {STAMP}\nname: {stmt}\nstatus: adopted\nresource:\n  uri: policy/doc.md\n  digest:\n    algorithm: sha-256\n    value: {digest}\n"
        );
        fs::write(root.join("policy/com.example.snapshot.yaml"), yaml).unwrap();
        fs::write(root.join("policy/doc.md"), body).unwrap();
    }

    fn load_repo(root: &Path) -> LoadedBundle {
        crate::bundle::read_directory(root, crate::yaml::ParseOptions::default(), None).unwrap()
    }

    #[test]
    fn snapshot_bytes_are_deterministic() {
        let dir = TempDir::new().unwrap();
        write_minimal_bundle(dir.path(), b"deterministic body", false);
        let bundle = load_repo(dir.path());
        let a = build_snapshot_tar_gz(&bundle).unwrap();
        let b = build_snapshot_tar_gz(&bundle).unwrap();
        assert_eq!(a, b);
        assert!(!a.is_empty());
    }

    #[test]
    fn fathom_restore_layout_has_body_beside_object() {
        let dir = TempDir::new().unwrap();
        let body = b"# Policy\n\nHello Fathom restore.\n";
        write_minimal_bundle(dir.path(), body, false);
        let bundle = load_repo(dir.path());
        let archive = build_snapshot_tar_gz(&bundle).unwrap();

        let decoder = GzDecoder::new(&archive[..]);
        let mut tar = Archive::new(decoder);
        let mut names: Vec<String> = Vec::new();
        let mut bodies: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for entry in tar.entries().unwrap() {
            let mut entry = entry.unwrap();
            let path = entry.path().unwrap().to_string_lossy().into_owned();
            names.push(path.clone());
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).unwrap();
            bodies.insert(path, buf);
        }
        names.sort();

        assert!(names.contains(&"bundle.yaml".to_string()));
        assert!(names.contains(&"policy/com.example.snapshot.yaml".to_string()));
        assert!(names.contains(&"policy/com.example.snapshot.body".to_string()));

        assert_eq!(
            object_body_path("policy--com.example.snapshot").as_deref(),
            Some("policy/com.example.snapshot.body")
        );
        assert_eq!(
            bodies.get("policy/com.example.snapshot.body").unwrap(),
            body
        );
    }

    #[test]
    fn refuses_unrendered_placeholder_in_policy_field() {
        let dir = TempDir::new().unwrap();
        write_minimal_bundle(dir.path(), b"ok", true);
        let bundle = load_repo(dir.path());
        let diags = collect_snapshot_diagnostics(&bundle, SnapshotOptions::default());
        assert!(
            diags
                .iter()
                .any(|d| d.code == "unrendered-placeholder" && d.severity == Severity::Error)
        );
    }

    #[test]
    fn allow_placeholders_skips_placeholder_scan() {
        let dir = TempDir::new().unwrap();
        write_minimal_bundle(dir.path(), b"ok", true);
        let bundle = load_repo(dir.path());
        let diags = collect_snapshot_diagnostics(
            &bundle,
            SnapshotOptions {
                allow_placeholders: true,
            },
        );
        assert!(!diags.iter().any(|d| d.code == "unrendered-placeholder"));
    }

    #[test]
    fn prefers_existing_body_file_for_tar_entry() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("bundle.yaml"),
            "type: bundle\nid: bundle--test\nspec_version: 0.2.0\n",
        )
        .unwrap();
        fs::create_dir_all(dir.path().join("policy")).unwrap();
        fs::write(
            dir.path().join("policy/com.example.snapshot.body"),
            b"from-body-file",
        )
        .unwrap();
        fs::write(dir.path().join("policy/other.md"), b"from-uri").unwrap();
        let digest = sha256_hex(b"from-body-file");
        let yaml = format!(
            "type: policy\nid: policy--com.example.snapshot\nspec_version: 0.2.0\ncreated: {STAMP}\nmodified: {STAMP}\nname: Test\nstatus: adopted\nresource:\n  uri: policy/other.md\n  digest:\n    algorithm: sha-256\n    value: {digest}\n"
        );
        fs::write(dir.path().join("policy/com.example.snapshot.yaml"), yaml).unwrap();

        let bundle = load_repo(dir.path());
        let archive = build_snapshot_tar_gz(&bundle).unwrap();
        let decoder = GzDecoder::new(&archive[..]);
        let mut tar = Archive::new(decoder);
        let mut body = None;
        for entry in tar.entries().unwrap() {
            let mut entry = entry.unwrap();
            if entry.path().unwrap().to_string_lossy() == "policy/com.example.snapshot.body" {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).unwrap();
                body = Some(buf);
            }
        }
        assert_eq!(body.as_deref(), Some(b"from-body-file".as_slice()));
    }

    #[test]
    fn control_statement_allows_brace_placeholders() {
        let dir = TempDir::new().unwrap();
        let bundle = LoadedBundle {
            manifest: None,
            objects: vec![LoadedObject {
                object: OgrlObject::from_value(json!({
                    "type": "control",
                    "id": "control--com.example.c",
                    "spec_version": "0.2.0",
                    "created": STAMP,
                    "modified": STAMP,
                    "name": "Ctrl",
                    "origin": "standard",
                    "statement": "Do {{ param }} daily",
                    "objective": "Meet {{ param }}",
                }))
                .unwrap(),
                file: None,
                spans: SpanMap::new(),
                origin: StorageOrigin::Library,
            }],
            diagnostics: Vec::new(),
            bundle_root: Some(dir.path().to_path_buf()),
        };
        let diags = collect_snapshot_diagnostics(&bundle, SnapshotOptions::default());
        assert!(!diags.iter().any(|d| d.code == "unrendered-placeholder"));
    }
}
