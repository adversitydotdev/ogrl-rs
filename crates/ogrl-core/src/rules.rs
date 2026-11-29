//! RFC 0001 section 7.6 `rule` runner evaluation (port of Fathom `fathom/kernel/rules.py`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use cel::common::types::{CelDuration, CelString, LIST_TYPE, STRING_TYPE};
use cel::common::value::{CowVal, Val};
use cel::objects::{Key, Map};
use cel::{Context, Env, ExecutionError, Program, Value};
use chrono::{DateTime, Utc};
use regex::Regex;
use serde::Serialize;
use serde_json::Value as JsonValue;
use std::collections::HashMap as StdHashMap;

use crate::ids;
use crate::model::RunSpec;

pub const SNAPSHOT_MEDIA_TYPE: &str = "application/vnd.ogrl.snapshot+json";

static BINDER: OnceLock<Regex> = OnceLock::new();
static DAYS: OnceLock<Regex> = OnceLock::new();
static CEL_ENV: OnceLock<Arc<Env>> = OnceLock::new();

fn binder_re() -> &'static Regex {
    BINDER.get_or_init(|| {
        Regex::new(r"\.(?:all|exists|exists_one|map|filter)\(\s*([A-Za-z_][A-Za-z0-9_]*)\s*,")
            .expect("binder regex")
    })
}

fn days_re() -> &'static Regex {
    DAYS.get_or_init(|| Regex::new(r"(?i)^\s*(\d+)\s*(?:days?)?\s*$").expect("days regex"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleSubject {
    pub kind: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleOutcomeKind {
    Pass,
    Fail,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleOutcome {
    pub outcome: RuleOutcomeKind,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<RuleSubject>,
    pub selected: usize,
}

#[derive(Debug, Clone)]
pub struct SnapshotDocument {
    pub items: Vec<JsonValue>,
    pub collected: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum RuleLoadError {
    #[error("{0}")]
    Message(String),
}

pub fn parse_snapshot(document: &JsonValue) -> Result<SnapshotDocument, RuleLoadError> {
    let items = document
        .get("items")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| RuleLoadError::Message("snapshot missing items array".into()))?
        .clone();
    let collected_raw = document
        .get("collected")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| RuleLoadError::Message("snapshot missing collected timestamp".into()))?;
    let collected = crate::time::parse_timestamp(collected_raw)
        .map_err(|e| RuleLoadError::Message(format!("snapshot collected: {e}")))?;
    Ok(SnapshotDocument { items, collected })
}

struct RuleFields<'a> {
    source: Option<&'a str>,
    select: Option<&'a str>,
    assert: Option<&'a str>,
    aggregate: Option<&'a str>,
    subject: Option<&'a str>,
    allow_empty: bool,
}

fn rule_fields(run: &RunSpec) -> RuleFields<'_> {
    let allow_empty = run
        .extra
        .get("allow_empty")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);
    RuleFields {
        source: run.extra.get("source").and_then(JsonValue::as_str),
        select: run.extra.get("select").and_then(JsonValue::as_str),
        assert: run.extra.get("assert").and_then(JsonValue::as_str),
        aggregate: run.extra.get("aggregate").and_then(JsonValue::as_str),
        subject: run.extra.get("subject").and_then(JsonValue::as_str),
        allow_empty,
    }
}

fn cel_env() -> Arc<Env> {
    CEL_ENV
        .get_or_init(|| {
            let mut env = Env::stdlib();
            cel::extensions::strings(&mut env).expect("strings extension");
            cel::extensions::lists(&mut env).expect("lists extension");
            env.add_member_overload(
                "duplicates",
                "list.duplicates()",
                LIST_TYPE,
                vec![],
                duplicates,
            )
            .expect("duplicates overload");
            env.add_overload("days", "days_string", vec![STRING_TYPE], days)
                .expect("days overload");
            Arc::new(env)
        })
        .clone()
}

fn duplicates<'b, 'v>(args: Vec<CowVal<'b, 'v>>) -> Result<CowVal<'b, 'v>, ExecutionError> {
    if args.len() != 1 {
        return Err(ExecutionError::InvalidArgumentCount {
            expected: 1,
            actual: args.len(),
        });
    }
    let list = args[0].as_ref();
    let Some(iterable) = list.as_iterable() else {
        return Err(ExecutionError::UnexpectedType {
            got: list.get_type().name().to_owned(),
            want: "list".to_owned(),
        });
    };
    let mut elements = iterable.iter();
    let mut seen: Vec<&dyn Val> = Vec::new();
    let mut out: Vec<Box<dyn Val + 'v>> = Vec::new();
    while let Some(element) = elements.next() {
        if seen.iter().any(|v| element.equals(*v)) {
            if !out.iter().any(|v| element.equals(v.as_ref())) {
                out.push(element.clone_as_boxed());
            }
        } else {
            seen.push(element);
        }
    }
    assemble_list(out).map_err(|e| ExecutionError::FunctionError {
        function: "duplicates".into(),
        message: e,
    })
}

fn assemble_list<'v>(elements: Vec<Box<dyn Val + 'v>>) -> Result<CowVal<'_, 'v>, String> {
    let env = cel_env();
    let mut ctx = Context::with_env(Arc::clone(&env));
    let mut combined = env
        .compile("[]")
        .map_err(|e| e.to_string())?
        .execute(&ctx)
        .map_err(|e| e.to_string())?;
    for el in elements {
        ctx.add_variable_as_val("__el", el);
        let one = env
            .compile("[__el]")
            .map_err(|e| e.to_string())?
            .execute(&ctx)
            .map_err(|e| e.to_string())?;
        ctx.add_variable_from_value("combined", combined.clone());
        ctx.add_variable_from_value("one", one);
        combined = env
            .compile("combined + one")
            .map_err(|e| e.to_string())?
            .execute(&ctx)
            .map_err(|e| e.to_string())?;
    }
    Box::<dyn Val>::try_from(combined)
        .map(CowVal::Owned)
        .map_err(|_| "internal list conversion".to_string())
}

fn days<'b, 'v>(args: Vec<CowVal<'b, 'v>>) -> Result<CowVal<'b, 'v>, ExecutionError> {
    if args.len() != 1 {
        return Err(ExecutionError::InvalidArgumentCount {
            expected: 1,
            actual: args.len(),
        });
    }
    let arg = args[0].as_ref();
    let text = arg
        .downcast_ref::<CelString>()
        .map(|s| s.to_string())
        .ok_or_else(|| ExecutionError::UnexpectedType {
            got: arg.get_type().name().to_owned(),
            want: STRING_TYPE.name().to_owned(),
        })?;
    let caps = days_re()
        .captures(&text)
        .ok_or_else(|| ExecutionError::FunctionError {
            function: "days".into(),
            message: format!("days() expects a value such as '90 days', got {text:?}"),
        })?;
    let n: i64 = caps[1].parse().map_err(|_| ExecutionError::FunctionError {
        function: "days".into(),
        message: format!("days() expects a value such as '90 days', got {text:?}"),
    })?;
    Ok(CowVal::owned(CelDuration::from(chrono::Duration::days(n))))
}

const ITEM_VARIABLES: &[&str] = &["item", "snapshot", "params", "observed"];
const SET_VARIABLES: &[&str] = &["items", "snapshot", "params", "observed"];

fn allowed_variables(field: &str) -> &'static [&'static str] {
    match field {
        "select" | "assert" | "subject" => ITEM_VARIABLES,
        "aggregate" => SET_VARIABLES,
        _ => &[],
    }
}

fn compile_expression(field: &str, source: &str) -> Result<Program, String> {
    let env = cel_env();
    let program = env.compile(source).map_err(|e| {
        e.to_string()
            .lines()
            .next()
            .unwrap_or("compile error")
            .to_string()
    })?;
    let bound: HashSet<String> = binder_re()
        .captures_iter(source)
        .map(|c| c[1].to_string())
        .collect();
    let allowed: HashSet<&str> = allowed_variables(field).iter().copied().collect();
    let mut unknown: Vec<String> = program
        .references()
        .variables()
        .into_iter()
        .map(str::to_string)
        .filter(|name| !allowed.contains(name.as_str()) && !bound.contains(name))
        .collect();
    unknown.sort();
    if !unknown.is_empty() {
        let allowed_list = allowed_variables(field).join(", ");
        return Err(format!(
            "unknown variable {}; {field} may use {allowed_list}",
            unknown.join(", ")
        ));
    }
    Ok(program)
}

fn execution_detail(err: &ExecutionError) -> String {
    match err {
        ExecutionError::NoSuchKey(key) => format!("no such key {key}"),
        other => other.to_string(),
    }
}

fn json_to_cel(value: &JsonValue) -> Value {
    match value {
        JsonValue::Null => Value::Null,
        JsonValue::Bool(b) => Value::Bool(*b),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::Int(i)
            } else if let Some(u) = n.as_u64() {
                Value::UInt(u)
            } else {
                Value::Float(n.as_f64().unwrap_or(0.0))
            }
        }
        JsonValue::String(s) => Value::from(s.as_str()),
        JsonValue::Array(items) => Value::List(Arc::new(items.iter().map(json_to_cel).collect())),
        JsonValue::Object(map) => {
            let entries: StdHashMap<Key, Value> = map
                .iter()
                .map(|(k, v)| (Key::from(k.as_str()), json_to_cel(v)))
                .collect();
            Value::Map(Map::from(entries))
        }
    }
}

fn run_program(
    program: &Program,
    variables: &HashMap<String, JsonValue>,
    where_: &str,
) -> Result<Value, String> {
    let env = cel_env();
    let mut ctx = Context::with_env(env);
    for (name, value) in variables {
        if name == "observed" {
            let Some(text) = value.as_str() else {
                return Err(format!("{where_}: observed must be a timestamp string"));
            };
            let observed = crate::time::parse_timestamp(text)
                .map_err(|e| format!("{where_}: {e}"))?
                .fixed_offset();
            ctx.add_variable_from_value(name, observed);
            continue;
        }
        let cel = json_to_cel(value);
        let boxed = Box::<dyn Val>::try_from(cel)
            .map_err(|_| format!("{where_}: could not bind variable {name}"))?;
        ctx.add_variable_as_val(name, boxed);
    }
    program
        .execute(&ctx)
        .map_err(|e| format!("{where_}: {}", execution_detail(&e)))
}

fn run_boolean(
    program: &Program,
    variables: &HashMap<String, JsonValue>,
    where_: &str,
) -> Result<bool, String> {
    let value = run_program(program, variables, where_)?;
    match value {
        Value::Bool(b) => Ok(b),
        other => Err(format!("{where_}: expected a boolean, got {other:?}")),
    }
}

fn json_scalar_string(value: &JsonValue) -> Option<String> {
    match value {
        JsonValue::Null => None,
        JsonValue::Bool(b) => Some(if *b {
            "true".to_string()
        } else {
            "false".to_string()
        }),
        JsonValue::Number(n) => Some(n.to_string()),
        JsonValue::String(s) => Some(s.clone()),
        JsonValue::Array(_) | JsonValue::Object(_) => None,
    }
}

fn default_subject(kind: &str, item: &JsonValue, index: usize) -> RuleSubject {
    let item = item.as_object();
    let external_id = item.and_then(|m| m.get("id")).and_then(json_scalar_string);
    let name = item
        .and_then(|m| m.get("name"))
        .and_then(json_scalar_string);
    RuleSubject {
        kind: kind.to_string(),
        name: name
            .or(external_id.clone())
            .unwrap_or_else(|| format!("item {index}")),
        external_id,
    }
}

fn custom_subject(
    program: &Program,
    variables: &HashMap<String, JsonValue>,
    where_: &str,
) -> Result<RuleSubject, String> {
    let value = run_program(program, variables, where_)?;
    let map = value
        .json()
        .map_err(|e| format!("{where_}: {e}"))?
        .as_object()
        .cloned()
        .ok_or_else(|| format!("{where_}: expected a map with kind and name"))?;
    let kind = map
        .get("kind")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| format!("{where_}: kind and name must be strings"))?;
    let name = map
        .get("name")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| format!("{where_}: kind and name must be strings"))?;
    let external_id = match map.get("external_id") {
        None | Some(JsonValue::Null) => None,
        Some(JsonValue::String(s)) => Some(s.clone()),
        _ => return Err(format!("{where_}: external_id must be a string")),
    };
    Ok(RuleSubject {
        kind: kind.to_string(),
        name: name.to_string(),
        external_id,
    })
}

fn shared_variables(
    items: &[JsonValue],
    parameters: &BTreeMap<String, String>,
    observed: DateTime<Utc>,
) -> HashMap<String, JsonValue> {
    let mut params = serde_json::Map::new();
    for (k, v) in parameters {
        params.insert(k.clone(), JsonValue::String(v.clone()));
    }
    HashMap::from([
        (
            "snapshot".into(),
            JsonValue::Object(serde_json::Map::from_iter([(
                "items".into(),
                JsonValue::Array(items.to_vec()),
            )])),
        ),
        ("params".into(), JsonValue::Object(params)),
        (
            "observed".into(),
            JsonValue::String(crate::time::format_timestamp(&observed)),
        ),
    ])
}

fn source_name(source: &str) -> &str {
    source
        .split('/')
        .nth(1)
        .and_then(|s| s.split('@').next())
        .unwrap_or("item")
}

/// Evaluate a `rule` run block over snapshot items (RFC 0001 section 7.6).
pub fn evaluate_rule(
    run: &RunSpec,
    items: &[JsonValue],
    parameters: &BTreeMap<String, String>,
    observed: DateTime<Utc>,
) -> RuleOutcome {
    if run.runner != "rule" {
        return RuleOutcome {
            outcome: RuleOutcomeKind::Error,
            summary: "run.runner must be rule".into(),
            subjects: Vec::new(),
            selected: 0,
        };
    }
    let fields = rule_fields(run);
    let Some(source) = fields.source else {
        return RuleOutcome {
            outcome: RuleOutcomeKind::Error,
            summary: "runner rule requires source".into(),
            subjects: Vec::new(),
            selected: 0,
        };
    };
    if !ids::is_run_source(source) {
        return RuleOutcome {
            outcome: RuleOutcomeKind::Error,
            summary: format!("invalid source {source:?}"),
            subjects: Vec::new(),
            selected: 0,
        };
    }
    if fields.assert.is_none() && fields.aggregate.is_none() {
        return RuleOutcome {
            outcome: RuleOutcomeKind::Error,
            summary: "a rule needs assert or aggregate".into(),
            subjects: Vec::new(),
            selected: 0,
        };
    }

    let mut programs: HashMap<&str, Program> = HashMap::new();
    for (field, expr) in [
        ("select", fields.select),
        ("assert", fields.assert),
        ("aggregate", fields.aggregate),
        ("subject", fields.subject),
    ] {
        if let Some(text) = expr {
            match compile_expression(field, text) {
                Ok(program) => {
                    programs.insert(field, program);
                }
                Err(message) => {
                    return RuleOutcome {
                        outcome: RuleOutcomeKind::Error,
                        summary: message,
                        subjects: Vec::new(),
                        selected: 0,
                    };
                }
            }
        }
    }

    let shared = shared_variables(items, parameters, observed);
    let resource = source_name(source);

    let mut selected: Vec<(usize, &JsonValue)> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if !programs.contains_key("select") {
            selected.push((index, item));
            continue;
        }
        let mut scope = shared.clone();
        scope.insert("item".into(), item.clone());
        match run_boolean(
            programs.get("select").expect("select program"),
            &scope,
            &format!("select: item {index}"),
        ) {
            Ok(true) => selected.push((index, item)),
            Ok(false) => {}
            Err(message) => {
                return RuleOutcome {
                    outcome: RuleOutcomeKind::Error,
                    summary: truncate_summary(message),
                    subjects: Vec::new(),
                    selected: 0,
                };
            }
        }
    }

    if selected.is_empty() && !fields.allow_empty {
        return RuleOutcome {
            outcome: RuleOutcomeKind::Error,
            summary: format!("no items selected from {source}"),
            subjects: Vec::new(),
            selected: 0,
        };
    }

    let mut subjects = Vec::new();
    let mut failed = 0usize;
    if let Some(assert) = programs.get("assert") {
        for (index, item) in &selected {
            let mut scope = shared.clone();
            scope.insert("item".into(), (*item).clone());
            match run_boolean(assert, &scope, &format!("assert: item {index}")) {
                Ok(true) => {}
                Ok(false) => {
                    failed += 1;
                    if let Some(subject) = programs.get("subject") {
                        match custom_subject(subject, &scope, &format!("subject: item {index}")) {
                            Ok(s) => subjects.push(s),
                            Err(message) => {
                                return RuleOutcome {
                                    outcome: RuleOutcomeKind::Error,
                                    summary: truncate_summary(message),
                                    subjects: Vec::new(),
                                    selected: selected.len(),
                                };
                            }
                        }
                    } else {
                        subjects.push(default_subject(resource, item, *index));
                    }
                }
                Err(message) => {
                    return RuleOutcome {
                        outcome: RuleOutcomeKind::Error,
                        summary: truncate_summary(message),
                        subjects: Vec::new(),
                        selected: selected.len(),
                    };
                }
            }
        }
    }

    let mut aggregate_ok = true;
    if let Some(aggregate) = programs.get("aggregate") {
        let selected_items: Vec<JsonValue> = selected.iter().map(|(_, i)| (*i).clone()).collect();
        let mut scope = shared.clone();
        scope.insert("items".into(), JsonValue::Array(selected_items));
        match run_boolean(aggregate, &scope, "aggregate") {
            Ok(ok) => aggregate_ok = ok,
            Err(message) => {
                return RuleOutcome {
                    outcome: RuleOutcomeKind::Error,
                    summary: truncate_summary(message),
                    subjects: Vec::new(),
                    selected: selected.len(),
                };
            }
        }
    }

    let total = selected.len();
    let mut summary = format!(
        "{} of {total} selected items pass",
        total.saturating_sub(failed)
    );
    if !aggregate_ok {
        summary.push_str("; aggregate failed");
    }
    let outcome = if failed == 0 && aggregate_ok {
        RuleOutcomeKind::Pass
    } else {
        RuleOutcomeKind::Fail
    };
    RuleOutcome {
        outcome,
        summary,
        subjects,
        selected: total,
    }
}

fn truncate_summary(message: String) -> String {
    if message.len() <= 2048 {
        message
    } else {
        message[..2048].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::OgrlObject;

    const OBSERVED: &str = "2026-11-21T00:00:00Z";
    const USERS: &str = "dev.adversity.okta/users@1";

    fn rule_run(extra: serde_json::Map<String, JsonValue>) -> RunSpec {
        let mut map = serde_json::Map::new();
        map.insert("runner".into(), JsonValue::String("rule".into()));
        map.insert("source".into(), JsonValue::String(USERS.into()));
        map.extend(extra);
        serde_json::from_value(JsonValue::Object(map)).expect("run spec")
    }

    fn observed() -> DateTime<Utc> {
        crate::time::parse_timestamp(OBSERVED).unwrap()
    }

    // Fixtures mirrored from adversitydotdev/fathom `tests/test_rules.py`.
    #[test]
    fn aggregate_detects_duplicates_after_lower_ascii() {
        let run = rule_run(serde_json::Map::from_iter([(
            "aggregate".into(),
            JsonValue::String("items.map(u, u.e.lowerAscii()).duplicates().size() == 0".into()),
        )]));
        let items = vec![
            serde_json::json!({"id": "1", "e": "A"}),
            serde_json::json!({"id": "2", "e": "b"}),
            serde_json::json!({"id": "3", "e": "a"}),
        ];
        let out = evaluate_rule(&run, &items, &BTreeMap::new(), observed());
        assert_eq!(
            out.outcome,
            RuleOutcomeKind::Fail,
            "unexpected rule outcome: {:?}",
            out
        );
        assert_eq!(out.summary, "3 of 3 selected items pass; aggregate failed");

        let out = evaluate_rule(&run, &items[..2], &BTreeMap::new(), observed());
        assert_eq!(out.outcome, RuleOutcomeKind::Pass);
    }

    #[test]
    fn days_reads_prose_parameters() {
        let run = rule_run(serde_json::Map::from_iter([(
            "assert".into(),
            JsonValue::String(
                "observed - timestamp(item.rotated) <= days(params.rotation_period)".into(),
            ),
        )]));
        let items = vec![
            serde_json::json!({"id": "a", "rotated": "2026-10-01T00:00:00Z"}),
            serde_json::json!({"id": "b", "rotated": "2026-01-01T00:00:00Z"}),
        ];
        let params = BTreeMap::from([("rotation_period".into(), "90 days".into())]);
        let out = evaluate_rule(&run, &items, &params, observed());
        assert_eq!(out.outcome, RuleOutcomeKind::Fail);
        assert_eq!(
            out.subjects
                .iter()
                .map(|s| s.external_id.as_deref())
                .collect::<Vec<_>>(),
            vec![Some("b")]
        );

        let bad = evaluate_rule(
            &run,
            &items,
            &BTreeMap::from([("rotation_period".into(), "quarterly".into())]),
            observed(),
        );
        assert_eq!(bad.outcome, RuleOutcomeKind::Error);
        assert!(bad.summary.contains("days()"));
    }

    #[test]
    fn pass_and_fail_with_default_subjects() {
        let run = rule_run(serde_json::Map::from_iter([
            (
                "select".into(),
                JsonValue::String(r#"item.status == "ACTIVE""#.into()),
            ),
            ("assert".into(), JsonValue::String("item.mfa".into())),
        ]));
        let items = vec![
            serde_json::json!({"id": "u1", "name": "alice@x.com", "status": "ACTIVE", "mfa": true}),
            serde_json::json!({"id": "u2", "name": "bob@x.com", "status": "ACTIVE", "mfa": false}),
            serde_json::json!({"id": "u3", "name": "carol@x.com", "status": "DEPROVISIONED", "mfa": false}),
        ];
        let out = evaluate_rule(&run, &items, &BTreeMap::new(), observed());
        assert_eq!(out.outcome, RuleOutcomeKind::Fail);
        assert_eq!(out.summary, "1 of 2 selected items pass");
        assert_eq!(out.subjects.len(), 1);
        assert_eq!(out.subjects[0].name, "bob@x.com");
        assert_eq!(out.subjects[0].external_id.as_deref(), Some("u2"));
    }

    #[test]
    fn snapshot_collected_is_observed() {
        let document = serde_json::json!({
            "source": USERS,
            "collected": OBSERVED,
            "complete": true,
            "items": [{"id": "1", "mfa": true}]
        });
        let snap = parse_snapshot(&document).unwrap();
        let run = rule_run(serde_json::Map::from_iter([(
            "assert".into(),
            JsonValue::String("item.mfa".into()),
        )]));
        let out = evaluate_rule(&run, &snap.items, &BTreeMap::new(), snap.collected);
        assert_eq!(out.outcome, RuleOutcomeKind::Pass);
    }

    #[test]
    fn loads_test_yaml_run_block() {
        let val = serde_json::json!({
            "type": "test",
            "id": "test--com.acme.mfa",
            "spec_version": "0.1.0",
            "created": OBSERVED,
            "modified": OBSERVED,
            "name": "MFA",
            "control_ref": "control--ogrl-ac-01",
            "method": "automated",
            "run": {
                "runner": "rule",
                "source": USERS,
                "select": "item.status == \"ACTIVE\"",
                "assert": "item.mfa"
            }
        });
        let obj = OgrlObject::from_value(val).expect("test");
        let OgrlObject::Test(test) = obj else {
            panic!("expected test");
        };
        let run = test.run.expect("run");
        assert_eq!(run.runner, "rule");
    }
}
