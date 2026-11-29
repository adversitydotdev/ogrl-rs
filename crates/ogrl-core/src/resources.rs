//! Policy/procedure resource file presence and digest checks (RFC 0002 §8, ogrl-rs#8).

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::bundle::LoadedBundle;
use crate::canonical::sha256_hex;
use crate::constraints::{Diagnostic, Severity};
use crate::ids;
use crate::model::{DigestAlgorithm, DocumentStatus, OgrlObject, Policy, Procedure, Resource};
use crate::yaml::{Span, SpanMap};

fn is_absolute_uri(uri: &str) -> bool {
    uri.contains("://")
}

pub fn object_body_path(object_id: &str) -> Option<String> {
    let (kind, remainder) = ids::split(object_id).ok()?;
    Some(format!("{kind}/{remainder}.body"))
}

/// Resolve `rel` under `root`. Returns `None` when the path escapes `root`.
fn resolve_under_root(root: &Path, rel: &str) -> Option<PathBuf> {
    let mut resolved = root.to_path_buf();
    let root_components: Vec<_> = root.components().collect();
    for component in Path::new(rel).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(seg) => resolved.push(seg),
            Component::ParentDir => {
                if resolved.components().count() <= root_components.len() {
                    return None;
                }
                resolved.pop();
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if !resolved.starts_with(root) {
        return None;
    }
    Some(resolved)
}

fn resource_severity(status: DocumentStatus) -> Severity {
    if status == DocumentStatus::Adopted {
        Severity::Error
    } else {
        Severity::Warning
    }
}

#[allow(clippy::too_many_arguments)]
fn push_diagnostic(
    out: &mut Vec<Diagnostic>,
    code: &str,
    severity: Severity,
    object_id: &str,
    file: Option<&PathBuf>,
    spans: Option<&SpanMap>,
    pointer: &str,
    detail: impl Into<String>,
) {
    let span = spans.and_then(|s| lookup_span(s, pointer));
    out.push(Diagnostic {
        severity,
        code: code.to_string(),
        object_id: Some(object_id.to_string()),
        file: file.cloned(),
        line: span.map(|sp| sp.line),
        col: span.map(|sp| sp.col),
        pointer: pointer.to_string(),
        detail: detail.into(),
        conflict: false,
    });
}

fn lookup_span(spans: &SpanMap, pointer: &str) -> Option<Span> {
    if let Some(sp) = spans.get(pointer) {
        return Some(*sp);
    }
    let mut cur = pointer;
    while let Some((parent, _)) = cur.rsplit_once('/') {
        if let Some(sp) = spans.get(parent) {
            return Some(*sp);
        }
        cur = parent;
    }
    spans.get("").copied()
}

enum ResolvedContent {
    Path(PathBuf),
    EscapesRoot,
    AbsoluteUri,
    NoLocation,
}

fn resolve_content_path(
    root: &Path,
    object_id: &str,
    resource: Option<&Resource>,
) -> ResolvedContent {
    if let Some(body_rel) = object_body_path(object_id) {
        let body = root.join(&body_rel);
        if body.is_file() {
            return ResolvedContent::Path(body);
        }
    }

    let Some(resource) = resource else {
        return ResolvedContent::NoLocation;
    };
    let Some(uri) = resource.uri.as_deref() else {
        return ResolvedContent::NoLocation;
    };

    if is_absolute_uri(uri) {
        return ResolvedContent::AbsoluteUri;
    }

    match resolve_under_root(root, uri) {
        Some(path) => ResolvedContent::Path(path),
        None => ResolvedContent::EscapesRoot,
    }
}

fn check_document(
    out: &mut Vec<Diagnostic>,
    root: &Path,
    object_id: &str,
    status: DocumentStatus,
    resource: Option<&Resource>,
    file: Option<&PathBuf>,
    spans: Option<&SpanMap>,
) {
    let sev = resource_severity(status);
    match resolve_content_path(root, object_id, resource) {
        ResolvedContent::AbsoluteUri => {}
        ResolvedContent::EscapesRoot => {
            push_diagnostic(
                out,
                "uri-escapes-root",
                Severity::Warning,
                object_id,
                file,
                spans,
                "/resource/uri",
                "resource.uri resolves outside the bundle root",
            );
        }
        ResolvedContent::NoLocation => {
            push_diagnostic(
                out,
                "missing-resource",
                sev,
                object_id,
                file,
                spans,
                "/resource/uri",
                "resource content file not found under the bundle root",
            );
        }
        ResolvedContent::Path(path) => {
            if !path.is_file() {
                push_diagnostic(
                    out,
                    "missing-resource",
                    sev,
                    object_id,
                    file,
                    spans,
                    "/resource/uri",
                    format!(
                        "resource content file not found: {}",
                        path.strip_prefix(root).unwrap_or(&path).display()
                    ),
                );
                return;
            }
            let Some(resource) = resource else {
                return;
            };
            let Some(digest) = resource.digest.as_ref() else {
                return;
            };
            if digest.algorithm != DigestAlgorithm::Sha256 {
                return;
            }
            let bytes = match fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    push_diagnostic(
                        out,
                        "missing-resource",
                        sev,
                        object_id,
                        file,
                        spans,
                        "/resource/uri",
                        format!("could not read resource file: {e}"),
                    );
                    return;
                }
            };
            let got = sha256_hex(&bytes);
            if !got.eq_ignore_ascii_case(digest.value.trim()) {
                push_diagnostic(
                    out,
                    "digest-mismatch",
                    sev,
                    object_id,
                    file,
                    spans,
                    "/resource/digest/value",
                    "resource.digest does not match file contents",
                );
            }
        }
    }
}

/// Verify policy and procedure resource files for repository-form bundles.
pub fn check_policy_procedure_resources(bundle: &LoadedBundle) -> Vec<Diagnostic> {
    let Some(root) = bundle.bundle_root.as_deref() else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for lo in &bundle.objects {
        match &lo.object {
            OgrlObject::Policy(p) => {
                check_policy(&mut out, root, p, lo.file.as_ref(), Some(&lo.spans))
            }
            OgrlObject::Procedure(p) => {
                check_procedure(&mut out, root, p, lo.file.as_ref(), Some(&lo.spans))
            }
            _ => {}
        }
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

fn check_policy(
    out: &mut Vec<Diagnostic>,
    root: &Path,
    p: &Policy,
    file: Option<&PathBuf>,
    spans: Option<&SpanMap>,
) {
    check_document(out, root, &p.id, p.status, p.resource.as_ref(), file, spans);
}

fn check_procedure(
    out: &mut Vec<Diagnostic>,
    root: &Path,
    p: &Procedure,
    file: Option<&PathBuf>,
    spans: Option<&SpanMap>,
) {
    check_document(out, root, &p.id, p.status, p.resource.as_ref(), file, spans);
}

/// Read policy or procedure document bytes (`.body` beside the object, then relative `resource.uri`).
pub fn read_document_bytes(
    root: &Path,
    object_id: &str,
    resource: Option<&Resource>,
) -> Option<Vec<u8>> {
    match resolve_content_path(root, object_id, resource) {
        ResolvedContent::Path(path) => fs::read(path).ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::{LoadedBundle, LoadedObject};
    use crate::constraints::StorageOrigin;
    use crate::model::OgrlObject;
    use serde_json::json;
    use tempfile::TempDir;

    const STAMP: &str = "2026-11-08T00:00:00Z";

    fn policy_json(status: &str, uri: Option<&str>, digest_hex: Option<&str>) -> serde_json::Value {
        let mut resource = serde_json::Map::new();
        if let Some(u) = uri {
            resource.insert("uri".into(), json!(u));
        }
        if let Some(hex) = digest_hex {
            resource.insert(
                "digest".into(),
                json!({ "algorithm": "sha-256", "value": hex }),
            );
        }
        json!({
            "type": "policy",
            "id": "policy--com.example.test",
            "spec_version": "0.1.0",
            "created": STAMP,
            "modified": STAMP,
            "name": "Test",
            "status": status,
            "resource": serde_json::Value::Object(resource),
        })
    }

    fn loaded_policy(
        root: &Path,
        status: &str,
        uri: Option<&str>,
        digest_hex: Option<&str>,
    ) -> LoadedBundle {
        let object = OgrlObject::from_value(policy_json(status, uri, digest_hex)).unwrap();
        LoadedBundle {
            manifest: None,
            objects: vec![LoadedObject {
                object,
                file: Some(root.join("policy/com.example.test.yaml")),
                spans: SpanMap::new(),
                origin: StorageOrigin::Organization,
            }],
            diagnostics: Vec::new(),
            bundle_root: Some(root.to_path_buf()),
        }
    }

    #[test]
    fn missing_resource_is_error_when_adopted() {
        let dir = TempDir::new().unwrap();
        let bundle = loaded_policy(dir.path(), "adopted", Some("policy/doc.md"), Some("aa"));
        let diags = check_policy_procedure_resources(&bundle);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "missing-resource");
        assert_eq!(diags[0].severity, Severity::Error);
    }

    #[test]
    fn missing_resource_is_warning_when_draft() {
        let dir = TempDir::new().unwrap();
        let bundle = loaded_policy(dir.path(), "draft", Some("policy/doc.md"), None);
        let diags = check_policy_procedure_resources(&bundle);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "missing-resource");
        assert_eq!(diags[0].severity, Severity::Warning);
    }

    #[test]
    fn digest_mismatch_severity_follows_status() {
        let dir = TempDir::new().unwrap();
        let doc = dir.path().join("policy/doc.md");
        fs::create_dir_all(doc.parent().unwrap()).unwrap();
        fs::write(&doc, b"hello").unwrap();

        let adopted = loaded_policy(dir.path(), "adopted", Some("policy/doc.md"), Some("00"));
        let draft = loaded_policy(dir.path(), "draft", Some("policy/doc.md"), Some("00"));

        let adopted_diags = check_policy_procedure_resources(&adopted);
        assert_eq!(adopted_diags[0].code, "digest-mismatch");
        assert_eq!(adopted_diags[0].severity, Severity::Error);

        let draft_diags = check_policy_procedure_resources(&draft);
        assert_eq!(draft_diags[0].code, "digest-mismatch");
        assert_eq!(draft_diags[0].severity, Severity::Warning);
    }

    #[test]
    fn uri_escapes_root_is_warning_only() {
        let dir = TempDir::new().unwrap();
        let bundle = loaded_policy(dir.path(), "adopted", Some("../outside.md"), Some("00"));
        let diags = check_policy_procedure_resources(&bundle);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "uri-escapes-root");
        assert_eq!(diags[0].severity, Severity::Warning);
    }

    #[test]
    fn prefers_body_beside_file_over_uri() {
        let dir = TempDir::new().unwrap();
        let body = dir.path().join("policy/com.example.test.body");
        fs::create_dir_all(body.parent().unwrap()).unwrap();
        fs::write(&body, b"from-body").unwrap();
        let wrong_uri = dir.path().join("policy/wrong.md");
        fs::write(&wrong_uri, b"wrong").unwrap();

        let good = sha256_hex(b"from-body");
        let bundle = loaded_policy(dir.path(), "adopted", Some("policy/wrong.md"), Some(&good));
        let diags = check_policy_procedure_resources(&bundle);
        assert!(
            diags.is_empty(),
            "expected digest match via .body, got {diags:?}"
        );
    }

    #[test]
    fn absolute_uri_is_skipped() {
        let dir = TempDir::new().unwrap();
        let bundle = loaded_policy(dir.path(), "adopted", Some("s3://bucket/key"), Some("00"));
        assert!(check_policy_procedure_resources(&bundle).is_empty());
    }

    #[test]
    fn skips_without_bundle_root() {
        let bundle = LoadedBundle {
            manifest: None,
            objects: vec![LoadedObject {
                object: OgrlObject::from_value(policy_json(
                    "adopted",
                    Some("policy/doc.md"),
                    Some("00"),
                ))
                .unwrap(),
                file: None,
                spans: SpanMap::new(),
                origin: StorageOrigin::Organization,
            }],
            diagnostics: Vec::new(),
            bundle_root: None,
        };
        assert!(check_policy_procedure_resources(&bundle).is_empty());
    }
}
