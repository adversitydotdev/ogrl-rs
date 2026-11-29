//! Shared / customer responsibility matrix renderer (RFC 0001 §8 evaluated set).

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use serde_json::Value;

use ogrl_core::graph::Graph;
use ogrl_core::model::{Baseline, Implementation, Program, Requirement, Responsibility};
use ogrl_core::status::Evaluator;
use ogrl_core::time::format_timestamp;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrmCell {
    pub responsibility: String,
    pub authored_status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrmRow {
    pub requirement_id: String,
    pub requirement_title: String,
    pub requirement_display: String,
    pub control_id: String,
    pub control_display: String,
    pub control_status: String,
    pub system_level: SrmCell,
    pub columns: Vec<SrmCell>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrmTable {
    pub at: DateTime<Utc>,
    pub program_id: String,
    pub component_ids: Vec<String>,
    pub component_names: Vec<String>,
    pub rows: Vec<SrmRow>,
}

fn cmmc_practice_name(baseline: &Baseline, requirement_id: &str) -> Option<String> {
    let ext = baseline.extensions.as_ref()?;
    let cmmc = ext.get("dev.ogrl.cmmc")?;
    let reqs = cmmc.get("requirements")?;
    let entry = reqs.get(requirement_id)?;
    entry
        .get("practice")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            entry
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
}

fn requirement_title(_graph: &Graph, baseline: Option<&Baseline>, req: &Requirement) -> String {
    if let Some(b) = baseline {
        if let Some(name) = cmmc_practice_name(b, &req.id) {
            return name;
        }
    }
    req.display_id.clone().unwrap_or_else(|| req.name.clone())
}

fn requirement_display(req: &Requirement) -> String {
    req.display_id.clone().unwrap_or_else(|| req.id.clone())
}

fn party_label(graph: &Graph, imp: &Implementation) -> String {
    if let Some(ref sub) = imp.subservice_ref {
        if let Some(party) = graph.party(sub) {
            return party.name.clone();
        }
        return sub.clone();
    }
    if let Some(ref comp_id) = imp.component_ref {
        if let Some(comp) = graph.component(comp_id) {
            return comp.name.clone();
        }
    }
    imp.owner_ref
        .as_ref()
        .and_then(|id| graph.party(id).map(|p| p.name.clone()))
        .unwrap_or_else(|| "party".into())
}

fn responsibility_label(graph: &Graph, imp: &Implementation) -> String {
    if imp.is_provider() || graph.is_provider(&imp.id) {
        return format!("inherited ({})", party_label(graph, imp));
    }
    match imp.responsibility {
        Responsibility::Provider => "company".into(),
        Responsibility::Shared => "shared".into(),
        Responsibility::Subservice => format!("inherited ({})", party_label(graph, imp)),
        Responsibility::Customer => "our customers".into(),
    }
}

fn empty_cell() -> SrmCell {
    SrmCell {
        responsibility: String::new(),
        authored_status: String::new(),
    }
}

fn cell_for(imp: &Implementation, graph: &Graph) -> SrmCell {
    SrmCell {
        responsibility: responsibility_label(graph, imp),
        authored_status: imp.status.as_str().into(),
    }
}

fn impl_for_system<'a>(
    eval: &ogrl_core::status::Evaluation<'a>,
    system_id: &str,
) -> Option<&'a Implementation> {
    eval.implementations
        .iter()
        .find(|i| i.system_ref.as_deref() == Some(system_id) && i.component_ref.is_none())
        .copied()
}

fn impl_for_component<'a>(
    eval: &ogrl_core::status::Evaluation<'a>,
    component_id: &str,
) -> Option<&'a Implementation> {
    if let Some(imp) = eval
        .implementations
        .iter()
        .find(|i| i.component_ref.as_deref() == Some(component_id))
        .copied()
    {
        return Some(imp);
    }
    eval.provider_halves
        .iter()
        .find(|i| i.component_ref.as_deref() == Some(component_id))
        .copied()
}

fn mapped_controls(evaluator: &Evaluator<'_>, requirement_id: &str) -> BTreeSet<String> {
    let mut controls = BTreeSet::new();
    for mapping in evaluator.graph.mappings_by_target(requirement_id) {
        if evaluator.counts(mapping) {
            controls.insert(mapping.source_ref.clone());
        }
    }
    controls
}

pub fn build_srm_table(graph: &Graph, program: &Program, at: DateTime<Utc>) -> SrmTable {
    let baseline = graph.baseline(&program.baseline_ref);
    let Some(system) = graph.system(&program.system_ref) else {
        return SrmTable {
            at,
            program_id: program.id.clone(),
            component_ids: Vec::new(),
            component_names: Vec::new(),
            rows: Vec::new(),
        };
    };
    let component_ids: Vec<String> = system.component_refs.clone().unwrap_or_default();
    let component_names: Vec<String> = component_ids
        .iter()
        .map(|id| {
            graph
                .component(id)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| id.clone())
        })
        .collect();

    let mut evaluator = Evaluator::new(graph, program, at);

    let mut rows = Vec::new();
    let requirement_ids = evaluator.baseline.requirement_ids.clone();
    for req_id in requirement_ids {
        let Some(req) = graph.requirement(&req_id) else {
            continue;
        };
        let controls = mapped_controls(&evaluator, &req_id);
        if controls.is_empty() {
            continue;
        }
        let title = requirement_title(graph, baseline, req);
        let req_disp = requirement_display(req);
        for control_id in controls {
            let control_display = graph
                .control(&control_id)
                .and_then(|c| c.display_id.clone())
                .unwrap_or_else(|| control_id.clone());
            let eval = evaluator.under_evaluation(&control_id);
            let system_cell = impl_for_system(&eval, &program.system_ref)
                .map(|i| cell_for(i, graph))
                .unwrap_or_else(empty_cell);
            let column_cells: Vec<SrmCell> = component_ids
                .iter()
                .map(|comp| {
                    impl_for_component(&eval, comp)
                        .map(|i| cell_for(i, graph))
                        .unwrap_or_else(empty_cell)
                })
                .collect();
            rows.push(SrmRow {
                requirement_id: req_id.clone(),
                requirement_title: title.clone(),
                requirement_display: req_disp.clone(),
                control_id: control_id.clone(),
                control_display,
                control_status: evaluator.control_status(&control_id).state,
                system_level: system_cell,
                columns: column_cells,
            });
        }
    }

    rows.sort_by(|a, b| {
        a.requirement_display
            .cmp(&b.requirement_display)
            .then(a.requirement_id.cmp(&b.requirement_id))
            .then(a.control_display.cmp(&b.control_display))
            .then(a.control_id.cmp(&b.control_id))
    });

    SrmTable {
        at,
        program_id: program.id.clone(),
        component_ids,
        component_names,
        rows,
    }
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

pub fn render_srm_csv(table: &SrmTable) -> String {
    let mut out = String::new();
    out.push_str("requirement_display,requirement_title,control_display,control_id,control_status");
    out.push_str(",system_level_responsibility,system_level_status");
    for name in &table.component_names {
        out.push(',');
        out.push_str(&csv_escape(&format!("{name} responsibility")));
        out.push(',');
        out.push_str(&csv_escape(&format!("{name} status")));
    }
    out.push('\n');

    for row in &table.rows {
        let fields = [
            &row.requirement_display,
            &row.requirement_title,
            &row.control_display,
            &row.control_id,
            &row.control_status,
            &row.system_level.responsibility,
            &row.system_level.authored_status,
        ];
        for f in fields {
            out.push_str(&csv_escape(f));
            out.push(',');
        }
        for cell in &row.columns {
            out.push_str(&csv_escape(&cell.responsibility));
            out.push(',');
            out.push_str(&csv_escape(&cell.authored_status));
            out.push(',');
        }
        if out.ends_with(',') {
            out.pop();
        }
        out.push('\n');
    }
    out
}

pub fn render_srm_markdown(table: &SrmTable) -> String {
    let mut lines = Vec::new();
    lines.push("# Shared responsibility matrix".into());
    lines.push(String::new());
    lines.push(format!("Program: {}", table.program_id));
    lines.push(format!("Evaluated at: {}", format_timestamp(&table.at)));
    lines.push(String::new());
    lines.push(
        "Cell labels follow origin-aware responsibility vocabulary: company, shared, \
         inherited (party), our customers."
            .into(),
    );
    lines.push(String::new());

    let mut header = vec![
        "Requirement".into(),
        "Title".into(),
        "Control".into(),
        "Control status".into(),
        "System-level".into(),
        "System status".into(),
    ];
    for name in &table.component_names {
        header.push(name.clone());
        header.push(format!("{name} status"));
    }
    lines.push(format!("| {} |", header.join(" | ")));
    lines.push(format!(
        "|{}|",
        header.iter().map(|_| " --- ").collect::<Vec<_>>().join("|")
    ));

    for row in &table.rows {
        let mut cells = vec![
            row.requirement_display.clone(),
            row.requirement_title.clone(),
            row.control_display.clone(),
            row.control_status.clone(),
            row.system_level.responsibility.clone(),
            row.system_level.authored_status.clone(),
        ];
        for col in &row.columns {
            cells.push(col.responsibility.clone());
            cells.push(col.authored_status.clone());
        }
        lines.push(format!("| {} |", cells.join(" | ")));
    }
    lines.join("\n")
}

pub fn render_srm_bytes(table: &SrmTable, markdown: bool) -> Vec<u8> {
    if markdown {
        render_srm_markdown(table).into_bytes()
    } else {
        render_srm_csv(table).into_bytes()
    }
}
