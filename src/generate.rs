//! Write once, generate the rest. Everything under `skills/`, the plugin's
//! copy of the skill, the Cursor rule and `src/embedded.rs` is produced from
//! `content/` and `templates/` by [`expected`]. The drift test compares these
//! against the files on disk; `UPDATE_GENERATED=1 cargo test` rewrites them.
//!
//! One skill is written by hand instead: [`AUDIT_SKILL_DIR`]. Its source is the
//! folder itself, and only the plugin's copy of it is generated.

use std::collections::BTreeMap;
use std::path::Path;

use crate::content::{self, Fit, GateKind};

pub const SKILL_DIR: &str = "skills/building-the-new-internet";
pub const PLUGIN_SKILL_DIR: &str = "plugin/skills/building-the-new-internet";
/// The security audit skill, edited in place. It needs its scripts and
/// templates beside it, so it does not come from `content/`.
pub const AUDIT_SKILL_DIR: &str = "skills/use-protection-please";
pub const PLUGIN_AUDIT_SKILL_DIR: &str = "plugin/skills/use-protection-please";
pub const CURSOR_RULE: &str = ".cursor/rules/building-the-new-internet.mdc";
pub const EMBEDDED_RS: &str = "src/embedded.rs";

const GENERATED_MD: &str = "<!-- Generated from content/ by `UPDATE_GENERATED=1 cargo test`. Edit the source file, not this one. -->";

/// Read every file under `content/` and `templates/` from `root`, with
/// forward-slash relative paths, sorted.
pub fn source_files(root: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for top in ["content", "templates"] {
        collect(root, &root.join(top), &mut out);
    }
    out.sort();
    out
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            collect(root, &p, out);
        } else if let Ok(text) = std::fs::read_to_string(&p) {
            let rel = p
                .strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, text.replace("\r\n", "\n")));
        }
    }
}

/// Every generated file, keyed by path relative to the repo root.
pub fn expected(files: &[(String, String)]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    out.insert(EMBEDDED_RS.to_string(), embedded_rs(files));

    let skill = skill_files(files);
    for (rel, text) in &skill {
        out.insert(format!("{SKILL_DIR}/{rel}"), text.clone());
        out.insert(format!("{PLUGIN_SKILL_DIR}/{rel}"), text.clone());
    }
    out.insert(CURSOR_RULE.to_string(), cursor_rule(files));
    out
}

fn embedded_rs(files: &[(String, String)]) -> String {
    let mut s = String::from(
        "// @generated from content/ and templates/ by `UPDATE_GENERATED=1 cargo test`.\n\
         // Do not edit: add or change files under content/ or templates/ instead.\n\n\
         /// Every content and template file, by repo-relative path.\n\
         #[rustfmt::skip]\n\
         pub const FILES: &[(&str, &str)] = &[\n",
    );
    for (path, _) in files {
        s.push_str(&format!(
            "    (\n        {path:?},\n        include_str!(\"../{path}\"),\n    ),\n"
        ));
    }
    s.push_str("];\n");
    s
}

/// The Agent Skill: `SKILL.md` plus one reference file per playbook page,
/// the catalogue, the gates and the lessons.
fn skill_files(files: &[(String, String)]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let (meta, body) = content::skill_front_in(files);
    let pages = content::playbook_in(files);

    let mut skill = format!(
        "---\nname: {}\ndescription: >-\n{}\n---\n\n{GENERATED_MD}\n\n{}",
        meta.name,
        wrap(&meta.description, 90, "  "),
        body.trim_start()
    );
    if !skill.ends_with('\n') {
        skill.push('\n');
    }
    skill.push_str("\n## Reference files: read the one your task touches\n\n");
    for p in &pages {
        skill.push_str(&format!(
            "- **`references/{}.md`** ({}): {}\n",
            p.slug, p.meta.title, p.meta.summary
        ));
    }
    skill.push_str("- **`references/crates.md`**: the house crate catalogue, with fit ratings, measured numbers and their methods.\n");
    skill.push_str("- **`references/gates.md`**: every gate `newinternet check` runs, and the ones a person must tick.\n");
    skill.push_str(
        "- **`references/learn.md`**: the tutorials, for a person new to Rust working with you.\n",
    );
    out.insert("SKILL.md".to_string(), skill);

    for p in &pages {
        out.insert(
            format!("references/{}.md", p.slug),
            format!(
                "# {}\n\n{GENERATED_MD}\n\n{}",
                p.meta.title,
                p.body.trim_start()
            ),
        );
    }
    out.insert("references/crates.md".to_string(), crates_md(files));
    out.insert("references/gates.md".to_string(), gates_md(files));
    out.insert("references/learn.md".to_string(), learn_md(files));
    out
}

fn wrap(text: &str, width: usize, indent: &str) -> String {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for w in text.split_whitespace() {
        if !cur.is_empty() && cur.len() + 1 + w.len() > width {
            lines.push(format!("{indent}{cur}"));
            cur.clear();
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    if !cur.is_empty() {
        lines.push(format!("{indent}{cur}"));
    }
    lines.join("\n")
}

fn crates_md(files: &[(String, String)]) -> String {
    let cat = content::catalogue_in(files);
    let mut s = format!(
        "# The house crate catalogue\n\n{GENERATED_MD}\n\n\
         Every crate here is public: published on crates.io, or a public repository under \
         github.com/Remade-With-Rust used by release tag. Add crates with `cargo add <name>` so you \
         get today's version; versions below are what crates.io served on the date checked, kept as \
         a record, not a pin.\n\n\
         **Fit**: `good` = does the job of what it replaces for most users today; `partial` = the \
         common case, check the README for the rest; `not-yet` = do not switch yet.\n\n\
         `newinternet swap` reads this catalogue and suggests replacements for the dependencies a \
         project already has.\n\n"
    );
    let mut last = String::new();
    for item in &cat {
        let e = &item.entry;
        if e.category != last {
            s.push_str(&format!("## {}\n\n", e.category));
            last = e.category.clone();
        }
        s.push_str(&format!(
            "### `{}` ({})\n\n{}\n\n- **Fit:** {}\n- **Status:** {}{}\n- **Link:** {}\n",
            e.name,
            fit_word(e.fit),
            e.title,
            e.fit.label(),
            e.status,
            e.version_checked
                .as_ref()
                .map(|v| format!(" ({v} on {})", e.checked))
                .unwrap_or_default(),
            e.link()
        ));
        if !e.replaces.is_empty() {
            s.push_str(&format!(
                "- **Stands in for:** {}\n",
                e.replaces
                    .iter()
                    .map(|r| format!("`{r}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        for m in &e.measured {
            s.push_str(&format!(
                "- **Measured:** {} *Method:* {} *Source:* {}\n",
                m.claim, m.method, m.source
            ));
        }
        if let Some(a) = &e.alternative {
            s.push_str(&format!("- **The established alternative:** {a}\n"));
        }
        if let Some(c) = &e.caveat {
            s.push_str(&format!("- **Before you rely on it:** {c}\n"));
        }
        let body = item.body.trim();
        if !body.is_empty() {
            s.push_str(&format!("\n{body}\n"));
        }
        s.push('\n');
    }
    s
}

fn fit_word(f: Fit) -> &'static str {
    match f {
        Fit::Good => "good fit",
        Fit::Partial => "partial fit",
        Fit::NotYet => "not yet",
    }
}

fn gates_md(files: &[(String, String)]) -> String {
    let gates = content::gates_in(files);
    let mut s = format!(
        "# Gates\n\n{GENERATED_MD}\n\n\
         `newinternet check [path]` runs every mechanical gate and prints PASS, FAIL, WARN or SKIP \
         with a one-line fix. `--json` and `--sarif` give the same result to agents and code \
         scanning. The manual gates are printed as a checklist, because no machine can decide them.\n\n\
         A project can state an exception with a reason in `Cargo.toml`, which the check reports \
         instead of failing:\n\n\
         ```toml\n[workspace.metadata.newinternet]   # or [package.metadata.newinternet]\n\
         allow-c = {{ ring = \"pulled in by <crate>; tracked upstream at <link>\" }}\n\
         allow = {{ wasm32-builds = \"a server binary; never runs in a browser\" }}\n```\n\n\
         | Code | Gate | Kind | Severity | Playbook |\n|---|---|---|---|---|\n"
    );
    for g in &gates {
        s.push_str(&format!(
            "| {} | `{}` {} | {} | {} | {} |\n",
            g.meta.code,
            g.meta.id,
            g.meta.title,
            match g.meta.kind {
                GateKind::Mechanical => "mechanical",
                GateKind::Optional => "mechanical, opt-in",
                GateKind::Manual => "manual",
            },
            match g.meta.severity {
                content::Severity::Error => "error",
                content::Severity::Warning => "warning",
            },
            g.meta.playbook.join(", ")
        ));
    }
    s.push('\n');
    for g in &gates {
        s.push_str(&format!(
            "## {} `{}`: {}\n\n{}\n\n",
            g.meta.code,
            g.meta.id,
            g.meta.title,
            g.body.trim()
        ));
        s.push_str(&format!("**Fix:** {}\n\n", g.meta.fix));
        if let Some(c) = &g.meta.command {
            s.push_str(&format!("**Check it with:** `{c}`\n\n"));
        }
    }
    s
}

fn learn_md(files: &[(String, String)]) -> String {
    let lessons = content::lessons_in(files);
    let mut s = format!(
        "# Lessons\n\n{GENERATED_MD}\n\n\
         The tutorials are written for a person who drives an AI coding tool rather than writing \
         Rust by hand. When you are that AI: follow the lesson's prompt, keep the person's app \
         passing `newinternet check`, and explain each fix in plain words. \
         `newinternet learn check <id>` verifies an exercise.\n\n"
    );
    let mut track = String::new();
    for l in &lessons {
        if l.meta.track != track {
            s.push_str(&format!("## {}\n\n", l.meta.track_title));
            track = l.meta.track.clone();
        }
        let soon = if l.meta.status == "ready" {
            ""
        } else {
            " (coming soon)"
        };
        s.push_str(&format!(
            "- `{}`: {} ({} min){soon}. Source: `{}`\n",
            l.meta.id, l.meta.title, l.meta.minutes, l.path
        ));
    }
    s
}

fn cursor_rule(files: &[(String, String)]) -> String {
    let (meta, body) = content::skill_front_in(files);
    format!(
        "---\ndescription: {}\nglobs: [\"**/Cargo.toml\", \"**/*.rs\"]\nalwaysApply: false\n---\n\n{GENERATED_MD}\n\n{}\n\
         The full playbook, catalogue and gates are in `skills/building-the-new-internet/` of \
         https://github.com/Remade-With-Rust/building-the-new-internet; run `newinternet check` before you finish.\n",
        meta.description
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        body.trim()
    )
}

/// Compare `expected` with disk. With `write`, fix the differences and return them.
pub fn sync(root: &Path, write: bool) -> Vec<String> {
    let files = source_files(root);
    let mut want = expected(&files);
    let mut audit = Vec::new();
    collect(root, &root.join(AUDIT_SKILL_DIR), &mut audit);
    for (rel, text) in audit {
        want.insert(format!("plugin/{rel}"), text);
    }
    let mut drift = Vec::new();
    for (rel, text) in &want {
        let path = root.join(rel);
        let have = std::fs::read_to_string(&path)
            .map(|s| s.replace("\r\n", "\n"))
            .unwrap_or_default();
        if &have != text {
            drift.push(rel.clone());
            if write {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(&path, text);
            }
        }
    }
    // files in the generated skill folders that the content no longer produces
    for dir in [SKILL_DIR, PLUGIN_SKILL_DIR, PLUGIN_AUDIT_SKILL_DIR] {
        let mut on_disk = Vec::new();
        collect(root, &root.join(dir), &mut on_disk);
        for (rel, _) in on_disk {
            if !want.contains_key(&rel) {
                drift.push(format!("{rel} (stale)"));
                if write {
                    let _ = std::fs::remove_file(root.join(&rel));
                }
            }
        }
    }
    drift
}
