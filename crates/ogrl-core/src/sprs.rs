//! CMMC Level 2 SPRS score and POA&M eligibility (32 CFR 170.24 and 170.21).
//!
//! Weights and practice metadata come from the program baseline's `dev.ogrl.cmmc`
//! extension (the `ogrl-cmmc-l2` library baseline). Program assessment dates and
//! partial-credit attestations come from the program's `dev.ogrl.cmmc` extension.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::baselines::{self, EffectiveBaseline};
use crate::graph::Graph;
use crate::model::{Baseline, Program, RiskStatus};
use crate::status::{self, COVERED, Evaluator};

pub const EXTENSION: &str = "dev.ogrl.cmmc";
const MAX_ITEM_POINTS_DEFAULT: i32 = 1;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SprsError {
    #[error("program {0} is not on a CMMC Level 2 baseline")]
    NotCmmcLevel2(String),
    #[error("baseline {0} has no usable {EXTENSION} scoring extension")]
    MissingScoring(String),
    #[error("{EXTENSION}.{1} is not an ISO date: {0:?}")]
    InvalidDate(String, &'static str),
    #[error("{EXTENSION}.partial_credit: {0:?} is not a practice with partial credit")]
    InvalidPartialCredit(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reason {
    pub code: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoamItem {
    pub requirement_id: String,
    pub practice_id: String,
    pub state: String,
    pub points: i32,
    pub partial: bool,
    pub eligible: bool,
    pub reasons: Vec<Reason>,
    pub due: Option<NaiveDate>,
    pub risk_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conditional {
    pub status_date: NaiveDate,
    pub expires: NaiveDate,
    pub expired: bool,
    pub days_remaining: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poam {
    pub required: bool,
    pub eligible: bool,
    pub reasons: Vec<Reason>,
    pub items: Vec<PoamItem>,
    pub conditional: Option<Conditional>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SprsReport {
    pub program_id: String,
    pub at: DateTime<Utc>,
    pub max_score: i32,
    pub score: i32,
    pub assessable: bool,
    pub assessable_reason: Option<String>,
    pub met: i32,
    pub not_met: i32,
    pub poam: Poam,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RequirementRule {
    pub practice_id: String,
    pub points: i32,
    pub partial_points: Option<i32>,
    pub poam_eligible: bool,
    pub poam_eligible_at_partial: bool,
    pub ssp_required: bool,
}

#[derive(Debug, Clone)]
pub struct ScoringRules {
    pub max_score: i32,
    pub conditional_min_ratio: f64,
    pub poam_closeout_days: i32,
    pub max_item_points: i32,
    pub partial_exception_requirement: Option<String>,
    pub requirements: BTreeMap<String, RequirementRule>,
    pub ssp_requirement_id: Option<String>,
}

fn extension_map(extensions: &Option<BTreeMap<String, Value>>) -> Option<&Value> {
    extensions.as_ref()?.get(EXTENSION)
}

fn is_level_2(graph: &Graph, baseline: &Baseline) -> bool {
    let parent = baseline
        .extends_ref
        .as_deref()
        .and_then(|id| graph.baseline(id));
    for layer in parent.into_iter().chain(Some(baseline)) {
        if extension_map(&layer.extensions)
            .and_then(|v| v.get("level"))
            .and_then(Value::as_i64)
            == Some(2)
        {
            return true;
        }
    }
    false
}

fn scoring_extension<'a>(graph: &'a Graph, baseline: &'a Baseline) -> Option<&'a Value> {
    let parent = baseline
        .extends_ref
        .as_deref()
        .and_then(|id| graph.baseline(id));
    parent
        .and_then(|b| extension_map(&b.extensions))
        .or_else(|| extension_map(&baseline.extensions))
}

fn parse_requirement_rule(id: &str, entry: &Value) -> RequirementRule {
    let practice_id = entry
        .get("practice_id")
        .and_then(Value::as_str)
        .unwrap_or(id)
        .to_string();
    let points = entry.get("points").and_then(Value::as_i64).unwrap_or(0) as i32;
    let partial_points = entry
        .get("partial_points")
        .and_then(Value::as_i64)
        .map(|p| p as i32);
    let poam_eligible = entry
        .get("poam_eligible")
        .and_then(Value::as_bool)
        .unwrap_or(points <= MAX_ITEM_POINTS_DEFAULT);
    let poam_eligible_at_partial = entry
        .get("poam_eligible_at_partial")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let ssp_required = entry
        .get("ssp_required")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    RequirementRule {
        practice_id,
        points,
        partial_points,
        poam_eligible,
        poam_eligible_at_partial,
        ssp_required,
    }
}

fn scoring_rules_from_json(ext: &Value) -> Result<ScoringRules, SprsError> {
    let scoring = ext
        .get("scoring")
        .ok_or_else(|| SprsError::MissingScoring("baseline".into()))?;
    let max_score = scoring
        .get("max_score")
        .and_then(Value::as_i64)
        .unwrap_or(110) as i32;
    let conditional_min_ratio = scoring
        .get("conditional_min_ratio")
        .and_then(Value::as_f64)
        .unwrap_or(0.8);
    let poam_closeout_days = scoring
        .get("poam_closeout_days")
        .and_then(Value::as_i64)
        .unwrap_or(180) as i32;
    let max_item_points = scoring
        .get("max_item_points")
        .and_then(Value::as_i64)
        .unwrap_or(i64::from(MAX_ITEM_POINTS_DEFAULT)) as i32;

    let reqs_value = ext
        .get("requirements")
        .ok_or_else(|| SprsError::MissingScoring("baseline".into()))?;
    let reqs_obj = reqs_value
        .as_object()
        .ok_or_else(|| SprsError::MissingScoring("baseline".into()))?;

    let mut requirements = BTreeMap::new();
    let mut partial_exception_requirement = None;
    let mut ssp_requirement_id = None;
    for (id, entry) in reqs_obj {
        let rule = parse_requirement_rule(id, entry);
        if rule.poam_eligible_at_partial {
            partial_exception_requirement = Some(id.clone());
        }
        if rule.ssp_required {
            ssp_requirement_id = Some(id.clone());
        }
        requirements.insert(id.clone(), rule);
    }

    Ok(ScoringRules {
        max_score,
        conditional_min_ratio,
        poam_closeout_days,
        max_item_points,
        partial_exception_requirement,
        requirements,
        ssp_requirement_id,
    })
}

/// Build scoring rules from a JSON document shaped like Fathom's `cmmc_l2_scoring.json`
/// (used in unit tests; production uses the baseline `dev.ogrl.cmmc` extension).
pub fn scoring_rules_from_fixture(value: &Value) -> Result<ScoringRules, SprsError> {
    let requirements = value
        .get("requirements")
        .and_then(Value::as_object)
        .ok_or_else(|| SprsError::MissingScoring("fixture".into()))?;
    let poam = value.get("poam").and_then(Value::as_object);
    let never: HashSet<String> = poam
        .and_then(|p| p.get("never"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let partial_exception = poam
        .and_then(|p| p.get("partial_exception"))
        .and_then(Value::as_str)
        .map(str::to_string);

    let mut rules = BTreeMap::new();
    let mut ssp_requirement_id = None;
    for (id, entry) in requirements {
        let mut rule = parse_requirement_rule(id, entry);
        rule.poam_eligible = !never.contains(id);
        rule.poam_eligible_at_partial =
            partial_exception.as_deref() == Some(id.as_str()) || rule.poam_eligible_at_partial;
        if rule.ssp_required {
            ssp_requirement_id = Some(id.clone());
        }
        rules.insert(id.clone(), rule);
    }

    Ok(ScoringRules {
        max_score: value
            .get("max_score")
            .and_then(Value::as_i64)
            .unwrap_or(110) as i32,
        conditional_min_ratio: poam
            .and_then(|p| p.get("conditional_min_ratio"))
            .and_then(Value::as_f64)
            .unwrap_or(0.8),
        poam_closeout_days: poam
            .and_then(|p| p.get("closeout_days"))
            .and_then(Value::as_i64)
            .unwrap_or(180) as i32,
        max_item_points: poam
            .and_then(|p| p.get("max_item_points"))
            .and_then(Value::as_i64)
            .unwrap_or(i64::from(MAX_ITEM_POINTS_DEFAULT)) as i32,
        partial_exception_requirement: partial_exception,
        requirements: rules,
        ssp_requirement_id,
    })
}

fn baseline_scoring(graph: &Graph, program: &Program) -> Result<ScoringRules, SprsError> {
    let baseline = graph
        .baseline(&program.baseline_ref)
        .ok_or_else(|| SprsError::NotCmmcLevel2(program.id.clone()))?;
    if !is_level_2(graph, baseline) {
        return Err(SprsError::NotCmmcLevel2(program.id.clone()));
    }
    let ext = scoring_extension(graph, baseline)
        .ok_or_else(|| SprsError::MissingScoring(baseline.id.clone()))?;
    scoring_rules_from_json(ext)
}

fn parse_date(settings: &Value, key: &'static str) -> Result<Option<NaiveDate>, SprsError> {
    let Some(value) = settings.get(key) else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let text = match value {
        Value::String(s) if s.is_empty() => return Ok(None),
        Value::String(s) => s.as_str(),
        _ => return Err(SprsError::InvalidDate(format!("{value:?}"), key)),
    };
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| SprsError::InvalidDate(text.to_string(), key))
}

fn partial_requirements(
    settings: &Value,
    rules: &ScoringRules,
) -> Result<HashSet<String>, SprsError> {
    let Some(arr) = settings.get("partial_credit").and_then(Value::as_array) else {
        return Ok(HashSet::new());
    };
    let by_practice: HashMap<&str, &str> = rules
        .requirements
        .iter()
        .map(|(id, r)| (r.practice_id.as_str(), id.as_str()))
        .collect();
    let mut out = HashSet::new();
    for practice in arr {
        let Some(practice) = practice.as_str() else {
            continue;
        };
        let Some(requirement_id) = by_practice.get(practice).copied() else {
            return Err(SprsError::InvalidPartialCredit(practice.to_string()));
        };
        let entry = rules
            .requirements
            .get(requirement_id)
            .expect("practice map");
        if entry.partial_points.is_none() {
            return Err(SprsError::InvalidPartialCredit(practice.to_string()));
        }
        out.insert(requirement_id.to_string());
    }
    Ok(out)
}

fn poam_reasons_for_item(
    rules: &ScoringRules,
    requirement_id: &str,
    entry: &RequirementRule,
    points: i32,
    partial_set: &HashSet<String>,
) -> Vec<Reason> {
    let mut reasons = Vec::new();
    let partial = partial_set.contains(requirement_id);
    if !entry.poam_eligible && !(partial && entry.poam_eligible_at_partial) {
        reasons.push(Reason {
            code: "never-on-poam".into(),
            detail: format!("{} may never be on a POA&M", entry.practice_id),
        });
    }
    if points > rules.max_item_points {
        let partial_exc = rules.partial_exception_requirement.as_deref() == Some(requirement_id)
            && partial
            && entry.partial_points == Some(points);
        if !partial_exc {
            reasons.push(Reason {
                code: "points-exceed-limit".into(),
                detail: format!(
                    "{} is worth {points} points; a POA&M item may be worth at most {}",
                    entry.practice_id, rules.max_item_points
                ),
            });
        }
    }
    reasons
}

pub fn compute(
    graph: &Graph,
    program: &Program,
    at: DateTime<Utc>,
) -> Result<SprsReport, SprsError> {
    let rules = baseline_scoring(graph, program)?;
    let baseline = graph.baseline(&program.baseline_ref).expect("checked");
    let effective: EffectiveBaseline = baselines::effective(graph, baseline);
    let in_baseline: HashSet<&str> = effective
        .requirement_ids
        .iter()
        .map(String::as_str)
        .collect();

    let settings = extension_map(&program.extensions).unwrap_or(&Value::Null);
    let conditional_date = parse_date(settings, "conditional_status_date")?;

    let partial_set = partial_requirements(settings, &rules)?;

    let mut evaluator = Evaluator::new(graph, program, at);
    let evaluated = evaluator.evaluate(None);
    let coverage: HashMap<&str, &status::RequirementCoverage> = evaluated
        .requirements
        .iter()
        .map(|r| (r.requirement_id.as_str(), r))
        .collect();

    let state_of = |requirement_id: &str| -> String {
        if !in_baseline.contains(requirement_id) || !coverage.contains_key(requirement_id) {
            return "not-in-baseline".into();
        }
        coverage[requirement_id].state.clone()
    };

    let cost = |requirement_id: &str, entry: &RequirementRule| -> i32 {
        if partial_set.contains(requirement_id) {
            entry.partial_points.unwrap_or(entry.points)
        } else {
            entry.points
        }
    };

    let ssp_id = rules.ssp_requirement_id.clone().or_else(|| {
        rules
            .requirements
            .iter()
            .find(|(_, r)| r.ssp_required)
            .map(|(id, _)| id.clone())
    });
    let assessable = ssp_id.as_deref().is_some_and(|id| state_of(id) == COVERED);

    let deadline =
        conditional_date.map(|d| d + Duration::days(i64::from(rules.poam_closeout_days)));

    let open_risks: Vec<_> = graph
        .risks()
        .into_iter()
        .filter(|r| matches!(r.status, RiskStatus::Open | RiskStatus::Treating))
        .collect();

    let mut score = rules.max_score;
    let mut met = 0;
    let mut items = Vec::new();

    for (requirement_id, entry) in &rules.requirements {
        let rid = requirement_id.as_str();
        let state = state_of(rid);
        if state == COVERED {
            met += 1;
            continue;
        }
        let points = cost(rid, entry);
        score -= points;
        let reasons = poam_reasons_for_item(&rules, rid, entry, points, &partial_set);
        let controls: HashSet<&str> = if state != "not-in-baseline" {
            coverage
                .get(rid)
                .map(|cov| cov.unmet_control_ids.iter().map(String::as_str).collect())
                .unwrap_or_default()
        } else {
            HashSet::new()
        };
        let risk_ids: Vec<String> = open_risks
            .iter()
            .filter(|r| {
                r.control_refs
                    .as_deref()
                    .unwrap_or(&[])
                    .iter()
                    .any(|c| controls.contains(c.as_str()))
            })
            .map(|r| r.id.clone())
            .collect();

        items.push(PoamItem {
            requirement_id: requirement_id.clone(),
            practice_id: entry.practice_id.clone(),
            state,
            points,
            partial: partial_set.contains(requirement_id),
            eligible: reasons.is_empty(),
            reasons,
            due: deadline,
            risk_ids,
        });
    }

    let not_met = i32::try_from(items.len()).unwrap_or(i32::MAX);
    let ratio = f64::from(score) / f64::from(rules.max_score);

    let mut poam_reasons = Vec::new();
    if !assessable {
        let practice = ssp_id
            .as_deref()
            .and_then(|id| rules.requirements.get(id))
            .map(|r| r.practice_id.as_str())
            .unwrap_or("CA.L2-3.12.4");
        poam_reasons.push(Reason {
            code: "no-ssp".into(),
            detail: format!("{practice} is not met: no assessment can be completed"),
        });
    }
    if ratio < rules.conditional_min_ratio {
        poam_reasons.push(Reason {
            code: "score-below-threshold".into(),
            detail: format!(
                "score {score}/{} is below {:.0}% of the maximum",
                rules.max_score,
                rules.conditional_min_ratio * 100.0
            ),
        });
    }
    let blocked: Vec<_> = items.iter().filter(|i| !i.eligible).collect();
    if !blocked.is_empty() {
        poam_reasons.push(Reason {
            code: "ineligible-items".into(),
            detail: format!(
                "{} NOT MET requirements may not be on a POA&M (see items)",
                blocked.len()
            ),
        });
    }

    let conditional = conditional_date.map(|status_date| {
        let expires = deadline.expect("conditional date implies deadline");
        let days_remaining = (expires - at.date_naive()).num_days();
        Conditional {
            status_date,
            expires,
            expired: at.date_naive() > expires,
            days_remaining,
        }
    });

    let mut notes = Vec::new();
    if conditional_date.is_some() && !poam_reasons.is_empty() {
        notes.push("a conditional status date is set but the program is not POA&M eligible".into());
    }
    if !partial_set.is_empty() {
        let practices: Vec<_> = partial_set
            .iter()
            .filter_map(|id| rules.requirements.get(id).map(|r| r.practice_id.as_str()))
            .collect();
        notes.push(format!(
            "partial credit is attested for: {}",
            practices.join(", ")
        ));
    }
    if !assessable {
        notes.push(
            "the score is indicative: without an SSP (3.12.4) no assessment can be completed"
                .into(),
        );
    }

    let assessable_reason = if assessable {
        None
    } else {
        poam_reasons.first().map(|r| r.detail.clone())
    };

    Ok(SprsReport {
        program_id: program.id.clone(),
        at,
        max_score: rules.max_score,
        score,
        assessable,
        assessable_reason,
        met,
        not_met,
        poam: Poam {
            required: !items.is_empty(),
            eligible: poam_reasons.is_empty(),
            reasons: poam_reasons,
            items,
            conditional,
        },
        notes,
    })
}

/// `compute` with explicit scoring rules (unit tests and fixtures).
pub fn compute_with_rules(
    graph: &Graph,
    program: &Program,
    at: DateTime<Utc>,
    rules: &ScoringRules,
) -> SprsReport {
    let baseline = graph.baseline(&program.baseline_ref).expect("baseline");
    let effective = baselines::effective(graph, baseline);
    let in_baseline: HashSet<&str> = effective
        .requirement_ids
        .iter()
        .map(String::as_str)
        .collect();
    let settings = extension_map(&program.extensions).unwrap_or(&Value::Null);
    let conditional_date = parse_date(settings, "conditional_status_date").expect("dates");
    let partial_set = partial_requirements(settings, rules).expect("partial");

    let mut evaluator = Evaluator::new(graph, program, at);
    let evaluated = evaluator.evaluate(None);
    let coverage: HashMap<&str, &status::RequirementCoverage> = evaluated
        .requirements
        .iter()
        .map(|r| (r.requirement_id.as_str(), r))
        .collect();

    let state_of = |requirement_id: &str| -> String {
        if !in_baseline.contains(requirement_id) || !coverage.contains_key(requirement_id) {
            return "not-in-baseline".into();
        }
        coverage[requirement_id].state.clone()
    };

    let cost = |requirement_id: &str, entry: &RequirementRule| -> i32 {
        if partial_set.contains(requirement_id) {
            entry.partial_points.unwrap_or(entry.points)
        } else {
            entry.points
        }
    };

    let ssp_id = rules.ssp_requirement_id.clone().or_else(|| {
        rules
            .requirements
            .iter()
            .find(|(_, r)| r.ssp_required)
            .map(|(id, _)| id.clone())
    });
    let assessable = ssp_id.as_deref().is_some_and(|id| state_of(id) == COVERED);
    let deadline =
        conditional_date.map(|d| d + Duration::days(i64::from(rules.poam_closeout_days)));

    let open_risks: Vec<_> = graph
        .risks()
        .into_iter()
        .filter(|r| matches!(r.status, RiskStatus::Open | RiskStatus::Treating))
        .collect();

    let mut score = rules.max_score;
    let mut met = 0;
    let mut items = Vec::new();

    for (requirement_id, entry) in &rules.requirements {
        let state = state_of(requirement_id);
        if state == COVERED {
            met += 1;
            continue;
        }
        let points = cost(requirement_id, entry);
        score -= points;
        let reasons = poam_reasons_for_item(rules, requirement_id, entry, points, &partial_set);
        items.push(PoamItem {
            requirement_id: requirement_id.clone(),
            practice_id: entry.practice_id.clone(),
            state,
            points,
            partial: partial_set.contains(requirement_id),
            eligible: reasons.is_empty(),
            reasons,
            due: deadline,
            risk_ids: Vec::new(),
        });
        let _ = open_risks;
    }

    let not_met = i32::try_from(items.len()).unwrap_or(i32::MAX);
    let ratio = f64::from(score) / f64::from(rules.max_score);
    let mut poam_reasons = Vec::new();
    if !assessable {
        poam_reasons.push(Reason {
            code: "no-ssp".into(),
            detail: "CA.L2-3.12.4 is not met: no assessment can be completed".into(),
        });
    }
    if ratio < rules.conditional_min_ratio {
        poam_reasons.push(Reason {
            code: "score-below-threshold".into(),
            detail: format!(
                "score {score}/{} is below {:.0}% of the maximum",
                rules.max_score,
                rules.conditional_min_ratio * 100.0
            ),
        });
    }
    if items.iter().any(|i| !i.eligible) {
        poam_reasons.push(Reason {
            code: "ineligible-items".into(),
            detail: format!(
                "{} NOT MET requirements may not be on a POA&M (see items)",
                items.iter().filter(|i| !i.eligible).count()
            ),
        });
    }

    SprsReport {
        program_id: program.id.clone(),
        at,
        max_score: rules.max_score,
        score,
        assessable,
        assessable_reason: poam_reasons.first().map(|r| r.detail.clone()),
        met,
        not_met,
        poam: Poam {
            required: !items.is_empty(),
            eligible: poam_reasons.is_empty(),
            reasons: poam_reasons,
            items,
            conditional: None,
        },
        notes: Vec::new(),
    }
}

pub fn poam_item_by_requirement(report: &SprsReport) -> HashMap<&str, &PoamItem> {
    report
        .poam
        .items
        .iter()
        .map(|i| (i.requirement_id.as_str(), i))
        .collect()
}

pub fn cmmc_props_for_item(item: &PoamItem) -> Vec<Value> {
    let remarks = if item.eligible {
        "eligible".into()
    } else {
        item.reasons
            .iter()
            .map(|r| format!("{}: {}", r.code, r.detail))
            .collect::<Vec<_>>()
            .join("; ")
    };
    vec![serde_json::json!({
        "name": "cmmc-poam-eligible",
        "ns": "https://ogrl.dev/ns/cmmc",
        "value": if item.eligible { "true" } else { "false" },
        "remarks": remarks,
    })]
}

pub fn format_eligibility_summary(report: &SprsReport) -> String {
    let mut lines = Vec::new();
    lines.push(format!(
        "**SPRS score:** {} / {}",
        report.score, report.max_score
    ));
    lines.push(format!(
        "**Requirements met:** {} ({} not met)",
        report.met, report.not_met
    ));
    lines.push(format!(
        "**Assessable:** {}",
        if report.assessable { "yes" } else { "no" }
    ));
    if let Some(reason) = &report.assessable_reason {
        lines.push(format!("**Assessable detail:** {reason}"));
    }
    lines.push(format!(
        "**POA&M eligible (32 CFR 170.21):** {}",
        if report.poam.eligible { "yes" } else { "no" }
    ));
    for reason in &report.poam.reasons {
        lines.push(format!("- {}: {}", reason.code, reason.detail));
    }
    if let Some(c) = &report.poam.conditional {
        lines.push(format!(
            "**Conditional status:** through {} ({} days remaining)",
            c.expires, c.days_remaining
        ));
    }
    for note in &report.notes {
        lines.push(format!("- {note}"));
    }
    lines.join("\n")
}
