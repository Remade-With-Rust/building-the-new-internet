//! `newinternet learn`: list lessons, show one, and check an exercise.

use std::path::Path;
use std::process::Command;

use crate::content::{Lesson, lessons};
use crate::gates::{self, CheckOptions, Status};
use crate::project::{self, DepKind, LoadOptions};
use crate::rustscan;

pub fn list() -> String {
    let mut out = String::from("Lessons (run `newinternet learn show <id>` to start one):\n");
    let mut track = String::new();
    for l in lessons() {
        if l.meta.track != track {
            out.push_str(&format!("\n{}\n", l.meta.track_title));
            track = l.meta.track.clone();
        }
        let soon = if l.meta.status == "ready" {
            String::new()
        } else {
            "  (coming soon)".into()
        };
        out.push_str(&format!(
            "  {:<24} {:>3} min  {}{}\n",
            l.meta.id, l.meta.minutes, l.meta.title, soon
        ));
    }
    out
}

pub fn find(id: &str) -> Option<Lesson> {
    lessons().into_iter().find(|l| l.meta.id == id)
}

pub fn show(id: &str) -> Result<String, String> {
    let l = find(id).ok_or_else(|| unknown(id))?;
    Ok(format!(
        "# {}\n\n{} · about {} minutes\n\n{}",
        l.meta.title, l.meta.track_title, l.meta.minutes, l.body
    ))
}

fn unknown(id: &str) -> String {
    format!("no lesson called `{id}`. `newinternet learn` lists them.")
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Step {
    pub ok: bool,
    pub what: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

/// Check a lesson's exercise in `path`. Returns the steps and whether all passed.
pub fn check(id: &str, path: &Path, run_tests: bool) -> Result<(Vec<Step>, bool), String> {
    let l = find(id).ok_or_else(|| unknown(id))?;
    if l.meta.status != "ready" {
        return Err(format!(
            "`{id}` is coming soon; there is nothing to check yet."
        ));
    }
    let p = project::load(path, LoadOptions::default())?;
    let mut steps = Vec::new();

    for dep in &l.meta.check.deps {
        let has = p
            .deps()
            .any(|(_, d)| &d.package == dep && d.kind != DepKind::Dev);
        steps.push(Step {
            ok: has,
            what: format!("depends on `{dep}`"),
            fix: (!has).then(|| format!("run `cargo add {dep}`")),
        });
    }

    let sources: Vec<String> = p
        .rust_sources()
        .iter()
        .map(|f| std::fs::read_to_string(f).unwrap_or_default())
        .collect();
    for c in &l.meta.check.contains {
        let found = sources.iter().any(|s| {
            rustscan::strip_comments_and_strings(s).contains(&c.pattern) || s.contains(&c.pattern)
        });
        steps.push(Step {
            ok: found,
            what: format!("code uses `{}`", c.pattern),
            fix: (!found).then(|| c.why.clone()),
        });
    }

    let opts = CheckOptions {
        wasm: false,
        only: l.meta.check.gates.clone(),
    };
    for r in gates::run_all(&p, &opts) {
        let ok = matches!(r.status, Status::Pass | Status::Skip | Status::Warn);
        steps.push(Step {
            ok,
            what: format!("gate {}: {}", r.id, r.message),
            fix: (!ok).then(|| r.fix.clone()),
        });
    }

    if l.meta.check.run_tests && run_tests {
        let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
            .current_dir(&p.root)
            .args(["test", "--quiet"])
            .output()
            .map_err(|e| format!("could not run cargo test: {e}"))?;
        let ok = out.status.success();
        steps.push(Step {
            ok,
            what: "`cargo test` passes".into(),
            fix: (!ok).then(|| {
                let err = String::from_utf8_lossy(&out.stderr);
                let line = err
                    .lines()
                    .find(|l| {
                        l.starts_with("error") || l.contains("FAILED") || l.contains("panicked")
                    })
                    .unwrap_or("see `cargo test` output");
                format!("tests fail: {line}")
            }),
        });
    }

    let all = steps.iter().all(|s| s.ok);
    Ok((steps, all))
}

pub fn human_check(id: &str, steps: &[Step], all: bool) -> String {
    let mut out = format!("newinternet learn check {id}\n\n");
    for s in steps {
        out.push_str(&format!(
            "  {}  {}\n",
            if s.ok { "PASS" } else { "FAIL" },
            s.what
        ));
        if let Some(f) = &s.fix {
            out.push_str(&format!("        fix: {f}\n"));
        }
    }
    out.push('\n');
    if all {
        out.push_str("Lesson complete. `newinternet learn` shows the next one.\n");
    } else {
        out.push_str("Not yet. Paste the FAIL lines into your AI and ask it to fix them, then run this again.\n");
    }
    out
}
