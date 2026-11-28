//! The content is well-formed and the code agrees with it.

use std::collections::BTreeSet;

use newinternet::content::{self, GateKind};

#[test]
fn every_mechanical_gate_has_logic_and_every_logic_has_a_gate() {
    let gates = content::gates();
    let implemented: BTreeSet<&str> = newinternet::gates::implemented_ids().into_iter().collect();
    let declared: BTreeSet<String> = gates
        .iter()
        .filter(|g| g.meta.kind != GateKind::Manual)
        .map(|g| g.meta.id.clone())
        .collect();
    for id in &declared {
        assert!(
            implemented.contains(id.as_str()),
            "gate {id} has no implementation"
        );
    }
    for id in &implemented {
        assert!(
            declared.contains(*id),
            "implementation {id} has no content/gates file"
        );
    }
}

#[test]
fn gate_ids_and_codes_are_unique_and_documented() {
    let gates = content::gates();
    let ids: BTreeSet<_> = gates.iter().map(|g| g.meta.id.clone()).collect();
    let codes: BTreeSet<_> = gates.iter().map(|g| g.meta.code.clone()).collect();
    assert_eq!(ids.len(), gates.len());
    assert_eq!(codes.len(), gates.len());
    for g in &gates {
        assert!(
            !g.why().is_empty(),
            "{} needs a plain-language body",
            g.meta.id
        );
        assert!(!g.meta.fix.is_empty(), "{} needs a one-line fix", g.meta.id);
        assert!(
            g.path.contains(&format!("{}-{}", g.meta.code, g.meta.id)),
            "{} should be named <code>-<id>.md",
            g.path
        );
    }
}

#[test]
fn catalogue_entries_are_public_and_complete() {
    let cat = content::catalogue();
    assert!(
        cat.len() >= 60,
        "the catalogue should cover every public house crate"
    );
    let mut names = BTreeSet::new();
    for item in &cat {
        let e = &item.entry;
        assert!(names.insert(e.name.clone()), "duplicate entry {}", e.name);
        assert!(
            e.repository
                .to_lowercase()
                .starts_with("https://github.com/remade-with-rust/"),
            "{}: repository must be under Remade-With-Rust",
            e.name
        );
        assert!(
            matches!(e.status.as_str(), "published" | "git" | "coming-soon"),
            "{}: status {}",
            e.name,
            e.status
        );
        if e.status == "published" {
            assert!(
                e.version_checked.is_some(),
                "{}: record the version checked",
                e.name
            );
        }
        for m in &e.measured {
            assert!(
                !m.method.is_empty() && !m.source.is_empty(),
                "{}: every number needs a method and a source",
                e.name
            );
        }
    }
}

#[test]
fn swap_never_suggests_a_stranger_crate() {
    let traps = content::gates()
        .into_iter()
        .find(|g| g.meta.id == "name-traps")
        .unwrap()
        .data_table("traps");
    for item in content::catalogue()
        .into_iter()
        .filter(|i| i.entry.status == "published")
    {
        assert!(
            !traps.contains_key(&item.entry.name),
            "{} is a stranger's name on crates.io",
            item.entry.name
        );
    }
}

#[test]
fn lessons_have_the_five_parts() {
    let lessons = content::lessons();
    let mut ids = BTreeSet::new();
    for track in ["first-app", "sign-in", "sync"] {
        assert!(
            lessons
                .iter()
                .any(|l| l.meta.track == track && l.meta.status == "ready"),
            "track {track} needs a ready lesson"
        );
    }
    for l in &lessons {
        assert!(
            ids.insert(l.meta.id.clone()),
            "duplicate lesson {}",
            l.meta.id
        );
        assert!(matches!(l.meta.status.as_str(), "ready" | "coming-soon"));
        if l.meta.status == "ready" {
            for part in [
                "## What you'll build",
                "## The prompt to give your AI",
                "## What good output looks like",
                "## Check it",
                "## Why this matters",
            ] {
                assert!(l.body.contains(part), "{} is missing `{part}`", l.meta.id);
            }
            assert!(
                l.body.contains("newinternet check"),
                "{} must verify with newinternet check",
                l.meta.id
            );
        } else {
            assert!(
                l.body.contains("## Coming soon"),
                "{} should say what is not available yet",
                l.meta.id
            );
        }
        for g in &l.meta.check.gates {
            assert!(
                content::gates().iter().any(|x| &x.meta.id == g),
                "{}: unknown gate {g}",
                l.meta.id
            );
        }
    }
}

#[test]
fn the_deploy_page_carries_the_status_table() {
    let deploy = content::playbook()
        .into_iter()
        .find(|p| p.slug == "deploy")
        .unwrap();
    assert!(deploy.body.contains("<!-- status:start -->"));
    assert!(deploy.body.contains("| identity | **Available**"));
    for preview in [
        "hosting",
        "edge-functions",
        "object-storage",
        "cdn",
        "bandwidth",
        "dns",
        "managed-db",
    ] {
        assert!(
            deploy.body.contains(&format!("| {preview} | Preview")),
            "{preview} must be listed as Preview"
        );
    }
}

#[test]
fn templates_exist() {
    let names: Vec<String> = newinternet::scaffold::templates()
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert!(names.contains(&"cli".to_string()));
    assert!(names.contains(&"service".to_string()));
}
