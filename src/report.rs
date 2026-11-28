//! Rendering a check: for people (`human`), for agents and scripts (`json`,
//! schema `newinternet/check@1`), and for code-scanning UIs (`sarif`, 2.1.0).

use serde_json::{Value, json};

use crate::content::{Gate, GateKind};
use crate::gates::{GateResult, Level, Status};
use crate::project::{Project, display};

pub const JSON_SCHEMA: &str = "newinternet/check@1";
pub const INFO_URI: &str = "https://github.com/Remade-With-Rust/building-the-new-internet";

pub struct Summary {
    pub passed: usize,
    pub failed: usize,
    pub warnings: usize,
    pub skipped: usize,
}

pub fn summarize(results: &[GateResult]) -> Summary {
    let count = |s: Status| results.iter().filter(|r| r.status == s).count();
    Summary {
        passed: count(Status::Pass),
        failed: count(Status::Fail),
        warnings: count(Status::Warn),
        skipped: count(Status::Skip),
    }
}

fn manual_gates() -> Vec<Gate> {
    crate::content::gates()
        .into_iter()
        .filter(|g| g.meta.kind == GateKind::Manual)
        .collect()
}

pub fn human(project: &Project, results: &[GateResult], verbose: bool) -> String {
    let mut out = String::new();
    let bins: usize = project.members.iter().map(|m| m.bins().count()).sum();
    out.push_str(&format!(
        "newinternet check: {} ({} package{}, {} binar{})\n\n",
        display(&project.root),
        project.members.len(),
        if project.members.len() == 1 { "" } else { "s" },
        bins,
        if bins == 1 { "y" } else { "ies" }
    ));
    let width = results.iter().map(|r| r.id.len()).max().unwrap_or(10);
    for r in results {
        out.push_str(&format!(
            "  {}  {:<width$}  {}\n",
            r.status.label(),
            r.id,
            r.message
        ));
        let shown: Vec<_> = r
            .issues
            .iter()
            .filter(|i| verbose || i.level != Level::Info)
            .collect();
        let loc = |i: &crate::gates::Issue| match (&i.file, i.line) {
            (Some(f), Some(l)) => format!("{f}:{l}"),
            (Some(f), None) => f.clone(),
            _ => String::new(),
        };
        if verbose || (r.status != Status::Pass && shown.len() > 1) {
            for i in shown.iter().take(if verbose { usize::MAX } else { 8 }) {
                let l = loc(i);
                let prefix = if l.is_empty() {
                    String::new()
                } else {
                    format!("{l}: ")
                };
                out.push_str(&format!(
                    "        {prefix}{}
",
                    i.message
                ));
            }
            if !verbose && shown.len() > 8 {
                out.push_str(&format!(
                    "        ... {} more (use --verbose)
",
                    shown.len() - 8
                ));
            }
        } else if r.status != Status::Pass
            && let Some(i) = shown.first()
        {
            let l = loc(i);
            if !l.is_empty() {
                out.push_str(&format!(
                    "        at {l}
"
                ));
            }
        }
        if !r.fix.is_empty() {
            out.push_str(&format!("        fix: {}\n", r.fix));
        }
    }
    let manual = manual_gates();
    if !manual.is_empty() {
        out.push_str("\nCheck these yourself (a machine cannot decide them):\n");
        for g in manual {
            let cmd = g
                .meta
                .command
                .as_deref()
                .map(|c| format!("  `{c}`"))
                .unwrap_or_default();
            out.push_str(&format!("  [ ] {}{}\n", g.meta.title, cmd));
        }
    }
    let s = summarize(results);
    out.push_str(&format!(
        "\n{} passed, {} failed, {} warning{}, {} skipped.\n",
        s.passed,
        s.failed,
        s.warnings,
        if s.warnings == 1 { "" } else { "s" },
        s.skipped
    ));
    if s.failed == 0 {
        out.push_str("Ready for the next step. Run `newinternet learn` for what to build next.\n");
    } else {
        out.push_str(
            "Each FAIL has a one-line fix above. Ask your AI to apply them, then run this again.\n",
        );
    }
    out
}

pub fn json(project: &Project, results: &[GateResult]) -> Value {
    let s = summarize(results);
    let manual: Vec<Value> = manual_gates()
        .into_iter()
        .map(|g| {
            json!({
                "id": g.meta.id,
                "code": g.meta.code,
                "title": g.meta.title,
                "command": g.meta.command,
                "playbook": g.meta.playbook,
            })
        })
        .collect();
    json!({
        "schema": JSON_SCHEMA,
        "tool": { "name": "newinternet", "version": env!("CARGO_PKG_VERSION") },
        "root": display(&project.root),
        "graph": project.graph.is_some(),
        "results": results,
        "manual": manual,
        "summary": {
            "passed": s.passed,
            "failed": s.failed,
            "warnings": s.warnings,
            "skipped": s.skipped,
        },
    })
}

pub fn sarif(project: &Project, results: &[GateResult]) -> Value {
    let gates = crate::content::gates();
    let rules: Vec<Value> = gates
        .iter()
        .filter(|g| g.meta.kind != GateKind::Manual)
        .map(|g| {
            json!({
                "id": g.meta.code,
                "name": g.meta.id,
                "shortDescription": { "text": g.meta.title },
                "fullDescription": { "text": g.why() },
                "help": { "text": g.meta.fix },
                "helpUri": format!("{INFO_URI}/blob/main/{}", g.path),
                "defaultConfiguration": {
                    "level": match g.meta.severity {
                        crate::content::Severity::Error => "error",
                        crate::content::Severity::Warning => "warning",
                    }
                },
                "properties": { "playbook": g.meta.playbook },
            })
        })
        .collect();
    let mut sarif_results = Vec::new();
    for r in results {
        if !matches!(r.status, Status::Fail | Status::Warn) {
            continue;
        }
        for i in r.issues.iter().filter(|i| i.level != Level::Info) {
            let file = i.file.clone().unwrap_or_else(|| "Cargo.toml".into());
            let mut loc = json!({
                "physicalLocation": {
                    "artifactLocation": { "uri": file, "uriBaseId": "SRCROOT" }
                }
            });
            if let Some(l) = i.line {
                loc["physicalLocation"]["region"] = json!({ "startLine": l });
            }
            sarif_results.push(json!({
                "ruleId": r.code,
                "level": if i.level == Level::Error { "error" } else { "warning" },
                "message": { "text": format!("{} Fix: {}", i.message, r.fix) },
                "locations": [loc],
            }));
        }
    }
    let root_uri = format!(
        "file:///{}/",
        display(&project.root)
            .replace('\\', "/")
            .trim_start_matches('/')
    );
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "newinternet",
                    "version": env!("CARGO_PKG_VERSION"),
                    "informationUri": INFO_URI,
                    "rules": rules,
                }
            },
            "originalUriBaseIds": { "SRCROOT": { "uri": root_uri } },
            "results": sarif_results,
        }]
    })
}
