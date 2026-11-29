//! Merge repository-form or exchange-form bundles by object `id` (RFC 0002 §7 imports).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use serde_json::Value;
use thiserror::Error;

use crate::bundle::{BundleError, BundleManifest, LoadedBundle, read_path, write_directory};
use crate::canonical::{canonical_json, projection_digest};
use crate::model::OgrlObject;
use crate::yaml::ParseOptions;

#[derive(Debug, Error)]
pub enum MergeError {
    #[error("{0}")]
    Message(String),
    #[error(transparent)]
    Bundle(#[from] BundleError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeInputStats {
    pub path: PathBuf,
    /// Objects first introduced from this input (not counting identical duplicates).
    pub contributed: usize,
    /// Objects skipped here because an earlier input already had the same id and body.
    pub deduplicated: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergeReport {
    pub objects: Vec<OgrlObject>,
    pub manifest: Option<BundleManifest>,
    pub input_stats: Vec<MergeInputStats>,
    /// Sorted ids that appeared more than once with identical content.
    pub deduplicated_ids: Vec<String>,
}

fn is_provider_manifest(manifest: &BundleManifest) -> bool {
    manifest.library.is_some() && manifest.providers.is_none()
}

fn manifest_library_pin(manifest: &BundleManifest) -> Option<&Value> {
    manifest.library.as_ref()
}

fn canonical_pin_bytes(pin: &Value) -> Vec<u8> {
    canonical_json(pin)
}

fn library_pin_from_manifest(manifest: &BundleManifest) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("id".into(), Value::String(manifest.id.clone()));
    if let Some(version) = &manifest.version {
        map.insert("version".into(), Value::String(version.clone()));
    }
    Value::Object(map)
}

fn object_body_bytes(obj: &OgrlObject) -> Vec<u8> {
    canonical_json(&obj.to_json_value())
}

fn object_source(input: &Path, file: Option<&PathBuf>) -> String {
    match file {
        Some(f) => format!("{} ({})", input.display(), f.display()),
        None => input.display().to_string(),
    }
}

#[derive(Clone)]
struct SeenObject {
    body: Vec<u8>,
    source: String,
}

fn provider_manifest_entry(manifest: &BundleManifest, objects: &[OgrlObject]) -> Value {
    let digest = projection_digest(objects.iter());
    json_provider_pin(manifest.id.clone(), manifest.version.clone(), digest)
}

fn json_provider_pin(id: String, version: Option<String>, digest: String) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("id".into(), Value::String(id));
    if let Some(version) = version {
        map.insert("version".into(), Value::String(version));
    }
    map.insert("digest".into(), Value::String(digest));
    Value::Object(map)
}

fn merge_provider_pins(existing: &[Value], additions: &[Value]) -> Vec<Value> {
    let mut by_id: BTreeMap<String, Value> = BTreeMap::new();
    for pin in existing.iter().chain(additions.iter()) {
        if let Some(id) = pin.get("id").and_then(Value::as_str) {
            by_id.insert(id.to_string(), pin.clone());
        }
    }
    by_id.into_values().collect()
}

fn build_output_manifest(
    inputs: &[(PathBuf, LoadedBundle)],
    library_pin: Option<Value>,
) -> Option<BundleManifest> {
    let mut template: Option<BundleManifest> = None;
    for (_, bundle) in inputs {
        let Some(manifest) = &bundle.manifest else {
            continue;
        };
        if manifest.providers.is_some() {
            template = Some(manifest.clone());
            break;
        }
    }
    if template.is_none() {
        for (_, bundle) in inputs {
            if let Some(manifest) = &bundle.manifest {
                if !is_provider_manifest(manifest) {
                    template = Some(manifest.clone());
                    break;
                }
            }
        }
    }

    let mut provider_pins: Vec<Value> = Vec::new();
    for (_, bundle) in inputs {
        let Some(manifest) = &bundle.manifest else {
            continue;
        };
        if is_provider_manifest(manifest) {
            let objs: Vec<OgrlObject> = bundle.objects.iter().map(|lo| lo.object.clone()).collect();
            provider_pins.push(provider_manifest_entry(manifest, &objs));
        }
    }

    let library_pin = library_pin.or_else(|| {
        inputs.iter().find_map(|(_, bundle)| {
            bundle
                .manifest
                .as_ref()
                .and_then(manifest_library_pin)
                .cloned()
        })
    });

    match template {
        Some(mut manifest) => {
            if let Some(pin) = library_pin {
                manifest.library = Some(pin);
            }
            if !provider_pins.is_empty() {
                let existing = manifest.providers.clone().unwrap_or_default();
                manifest.providers = Some(merge_provider_pins(&existing, &provider_pins));
            }
            Some(manifest)
        }
        None if library_pin.is_some() || !provider_pins.is_empty() => {
            let stamp = inputs
                .iter()
                .find_map(|(_, b)| b.manifest.as_ref())
                .and_then(|m| m.modified.clone());
            Some(BundleManifest {
                object_type: "bundle".into(),
                id: crate::ids::mint("bundle"),
                spec_version: crate::model::SPEC_VERSION.into(),
                created: stamp.clone(),
                modified: stamp,
                name: Some("Merged bundle".into()),
                version: None,
                library: library_pin,
                providers: if provider_pins.is_empty() {
                    None
                } else {
                    Some(provider_pins)
                },
                extra: BTreeMap::new(),
            })
        }
        None => None,
    }
}

/// Merge bundles in order by object `id` (RFC 0002 §7 import rules).
pub fn merge_bundles(
    inputs: &[&Path],
    library: Option<&Path>,
    options: ParseOptions,
) -> Result<MergeReport, MergeError> {
    if inputs.is_empty() {
        return Err(MergeError::Message(
            "at least one input bundle is required".into(),
        ));
    }

    let mut loaded_inputs: Vec<(PathBuf, LoadedBundle)> = Vec::with_capacity(inputs.len());
    for path in inputs {
        let bundle = read_path(path, options, None)?;
        if !bundle.diagnostics.is_empty() {
            return Err(MergeError::Message(format!(
                "refusing to merge {}: {} parse/schema error(s); run `ogrl lint` first",
                path.display(),
                bundle.diagnostics.len()
            )));
        }
        loaded_inputs.push((path.to_path_buf(), bundle));
    }

    let mut expected_pin: Option<Vec<u8>> = None;
    if let Some(lib_path) = library {
        let lib = read_path(
            lib_path,
            options,
            Some(crate::constraints::StorageOrigin::Library),
        )?;
        if !lib.diagnostics.is_empty() {
            return Err(MergeError::Message(format!(
                "library {}: {} parse/schema error(s)",
                lib_path.display(),
                lib.diagnostics.len()
            )));
        }
        let Some(manifest) = lib.manifest.as_ref() else {
            return Err(MergeError::Message(format!(
                "library {} has no bundle manifest",
                lib_path.display()
            )));
        };
        let pin = library_pin_from_manifest(manifest);
        expected_pin = Some(canonical_pin_bytes(&pin));
    }

    let mut pin_sources: Vec<(String, Vec<u8>)> = Vec::new();
    let mut saw_provider = false;
    for (path, bundle) in &loaded_inputs {
        let Some(manifest) = &bundle.manifest else {
            continue;
        };
        if is_provider_manifest(manifest) {
            saw_provider = true;
            let Some(pin) = manifest_library_pin(manifest) else {
                return Err(MergeError::Message(format!(
                    "provider bundle {} is missing a library pin",
                    path.display()
                )));
            };
            pin_sources.push((path.display().to_string(), canonical_pin_bytes(pin)));
        } else if let Some(pin) = manifest_library_pin(manifest) {
            pin_sources.push((path.display().to_string(), canonical_pin_bytes(pin)));
        }
    }

    if saw_provider && pin_sources.is_empty() {
        return Err(MergeError::Message(
            "provider bundles are missing library pins".into(),
        ));
    }

    if let Some(expected) = &expected_pin {
        for (source, pin) in &pin_sources {
            if pin != expected {
                return Err(MergeError::Message(format!(
                    "library pin mismatch: {source} does not match --library {}",
                    library.map(|p| p.display().to_string()).unwrap_or_default()
                )));
            }
        }
    } else if pin_sources.len() > 1 {
        let first = &pin_sources[0].1;
        for (source, pin) in &pin_sources[1..] {
            if pin != first {
                return Err(MergeError::Message(format!(
                    "library pin mismatch between inputs (first disagreement at {source})"
                )));
            }
        }
    }

    let mut seen: HashMap<String, SeenObject> = HashMap::new();
    let mut merged: Vec<OgrlObject> = Vec::new();
    let mut input_stats: Vec<MergeInputStats> = inputs
        .iter()
        .map(|p| MergeInputStats {
            path: p.to_path_buf(),
            contributed: 0,
            deduplicated: 0,
        })
        .collect();
    let mut dedup_ids: BTreeSet<String> = BTreeSet::new();

    for (idx, (path, bundle)) in loaded_inputs.iter().enumerate() {
        for lo in &bundle.objects {
            let id = lo.object.id().to_string();
            let body = object_body_bytes(&lo.object);
            let source = object_source(path, lo.file.as_ref());
            match seen.get(&id) {
                None => {
                    seen.insert(
                        id.clone(),
                        SeenObject {
                            body: body.clone(),
                            source: source.clone(),
                        },
                    );
                    merged.push(lo.object.clone());
                    input_stats[idx].contributed += 1;
                }
                Some(prev) if prev.body == body => {
                    input_stats[idx].deduplicated += 1;
                    dedup_ids.insert(id);
                }
                Some(prev) => {
                    return Err(MergeError::Message(format!(
                        "object id conflict for {id}: {} vs {}",
                        prev.source, source
                    )));
                }
            }
        }
    }

    merged.sort_by(|a, b| a.id().cmp(b.id()));

    let library_pin = pin_sources
        .first()
        .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).expect("library pin JSON"));
    let manifest = build_output_manifest(&loaded_inputs, library_pin);

    Ok(MergeReport {
        objects: merged,
        manifest,
        input_stats,
        deduplicated_ids: dedup_ids.into_iter().collect(),
    })
}

/// Write a merge report to a repository-form directory tree.
pub fn write_merge_output(report: &MergeReport, out_dir: &Path) -> Result<(), BundleError> {
    write_directory(out_dir, report.manifest.as_ref(), &report.objects, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yaml::format_yaml;
    use serde_json::json;
    use std::fs;
    use tempfile::TempDir;

    use crate::model::SPEC_VERSION;

    const STAMP: &str = "2026-11-08T00:00:00Z";

    fn write_manifest(dir: &Path, manifest: &BundleManifest) {
        let val = serde_json::to_value(manifest).unwrap();
        fs::write(dir.join("bundle.yaml"), format_yaml(&val, None)).unwrap();
    }

    fn write_object(dir: &Path, relative: &str, body: &serde_json::Value) {
        let path = dir.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, format_yaml(body, None)).unwrap();
    }

    fn provider_manifest(id: &str, library_version: &str) -> BundleManifest {
        BundleManifest {
            object_type: "bundle".into(),
            id: id.into(),
            spec_version: SPEC_VERSION.into(),
            created: Some(STAMP.into()),
            modified: Some(STAMP.into()),
            name: Some("Provider".into()),
            version: Some("1".into()),
            library: Some(json!({
                "id": "bundle--ogrl-library",
                "version": library_version
            })),
            providers: None,
            extra: BTreeMap::new(),
        }
    }

    fn party(id: &str, name: &str) -> serde_json::Value {
        json!({
            "type": "party",
            "id": id,
            "spec_version": SPEC_VERSION,
            "created": STAMP,
            "modified": STAMP,
            "name": name,
            "kind": "organization"
        })
    }

    #[test]
    fn identical_duplicate_is_deduplicated() {
        let a = TempDir::new().unwrap();
        let b = TempDir::new().unwrap();
        write_manifest(a.path(), &provider_manifest("bundle--prov-a", "0.1.0"));
        write_manifest(b.path(), &provider_manifest("bundle--prov-b", "0.1.0"));
        let body = party("party--com.example", "Example");
        write_object(a.path(), "party/com.example.yaml", &body);
        write_object(b.path(), "party/com.example.yaml", &body);

        let report = merge_bundles(&[a.path(), b.path()], None, ParseOptions::default()).unwrap();
        assert_eq!(report.objects.len(), 1);
        assert_eq!(report.input_stats[0].contributed, 1);
        assert_eq!(report.input_stats[1].deduplicated, 1);
        assert_eq!(report.deduplicated_ids, vec!["party--com.example"]);
    }

    #[test]
    fn conflicting_duplicate_errors() {
        let a = TempDir::new().unwrap();
        let b = TempDir::new().unwrap();
        write_manifest(a.path(), &provider_manifest("bundle--prov-a", "0.1.0"));
        write_manifest(b.path(), &provider_manifest("bundle--prov-b", "0.1.0"));
        write_object(
            a.path(),
            "party/com.example.yaml",
            &party("party--com.example", "One"),
        );
        write_object(
            b.path(),
            "party/com.example.yaml",
            &party("party--com.example", "Two"),
        );

        let err = merge_bundles(&[a.path(), b.path()], None, ParseOptions::default())
            .unwrap_err()
            .to_string();
        assert!(err.contains("object id conflict"));
        assert!(err.contains("party--com.example"));
    }

    #[test]
    fn pin_mismatch_errors() {
        let a = TempDir::new().unwrap();
        let b = TempDir::new().unwrap();
        write_manifest(a.path(), &provider_manifest("bundle--prov-a", "0.1.0"));
        write_manifest(b.path(), &provider_manifest("bundle--prov-b", "0.2.0"));
        write_object(a.path(), "party/a.yaml", &party("party--com.vendor-a", "A"));
        write_object(b.path(), "party/b.yaml", &party("party--com.vendor-b", "B"));

        let err = merge_bundles(&[a.path(), b.path()], None, ParseOptions::default())
            .unwrap_err()
            .to_string();
        assert!(err.contains("library pin mismatch"));
    }

    #[test]
    fn merge_is_deterministic() {
        let a = TempDir::new().unwrap();
        let b = TempDir::new().unwrap();
        write_manifest(a.path(), &provider_manifest("bundle--prov-a", "0.1.0"));
        write_manifest(b.path(), &provider_manifest("bundle--prov-b", "0.1.0"));
        write_object(
            a.path(),
            "party/a.yaml",
            &party("party--com.vendor-a", "AWS A"),
        );
        write_object(
            b.path(),
            "party/b.yaml",
            &party("party--com.vendor-b", "AWS B"),
        );

        let first = merge_bundles(&[a.path(), b.path()], None, ParseOptions::default()).unwrap();
        let second = merge_bundles(&[a.path(), b.path()], None, ParseOptions::default()).unwrap();
        assert_eq!(
            projection_digest(first.objects.iter()),
            projection_digest(second.objects.iter())
        );
    }

    #[test]
    fn merged_output_reloads_without_parse_errors() {
        let a = TempDir::new().unwrap();
        let b = TempDir::new().unwrap();
        write_manifest(a.path(), &provider_manifest("bundle--prov-a", "0.1.0"));
        write_manifest(b.path(), &provider_manifest("bundle--prov-b", "0.1.0"));
        write_object(
            a.path(),
            "party/com.example.yaml",
            &party("party--com.example", "Example"),
        );

        let out = TempDir::new().unwrap();
        let report = merge_bundles(&[a.path(), b.path()], None, ParseOptions::default()).unwrap();
        write_merge_output(&report, out.path()).unwrap();
        let loaded = read_path(out.path(), ParseOptions::default(), None).unwrap();
        assert!(
            loaded.diagnostics.is_empty(),
            "diagnostics: {:?}",
            loaded.diagnostics
        );
    }

    #[test]
    fn file_name_collision_with_different_ids() {
        let a = TempDir::new().unwrap();
        let b = TempDir::new().unwrap();
        write_manifest(a.path(), &provider_manifest("bundle--prov-a", "0.1.0"));
        write_manifest(b.path(), &provider_manifest("bundle--prov-b", "0.1.0"));
        write_object(
            a.path(),
            "party/aws.yaml",
            &party("party--com.vendor-a", "AWS A"),
        );
        write_object(
            b.path(),
            "party/aws.yaml",
            &party("party--com.vendor-b", "AWS B"),
        );

        let out = TempDir::new().unwrap();
        let report = merge_bundles(&[a.path(), b.path()], None, ParseOptions::default()).unwrap();
        write_merge_output(&report, out.path()).unwrap();
        assert!(out.path().join("party/com.vendor-a.yaml").is_file());
        assert!(out.path().join("party/com.vendor-b.yaml").is_file());
        assert_eq!(report.objects.len(), 2);
    }
}
