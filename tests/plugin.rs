//! The plugin ships exactly the skills in `skills/`, at the crate's version.

use std::path::{Path, PathBuf};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

fn files(dir: &Path, base: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_path_buf());
        }
    }
}

const SKILLS: [&str; 2] = ["building-the-new-internet", "use-protection-please"];

#[test]
fn the_plugin_ships_the_same_skills() {
    for name in SKILLS {
        same_skill(name);
    }
}

fn same_skill(name: &str) {
    let skills = root().join(format!("skills/{name}"));
    let plugin = root().join(format!("plugin/skills/{name}"));
    let (mut a, mut b) = (Vec::new(), Vec::new());
    files(&skills, &skills, &mut a);
    files(&plugin, &plugin, &mut b);
    a.sort();
    b.sort();
    assert_eq!(
        a, b,
        "plugin/skills/{name} and skills/{name} list different files"
    );
    assert!(a.iter().any(|p| p.ends_with("SKILL.md")));
    for rel in a {
        let rel = rel.to_string_lossy().replace('\\', "/");
        assert_eq!(
            read(&format!("plugin/skills/{name}/{rel}")),
            read(&format!("skills/{name}/{rel}")),
            "plugin/skills/{name}/{rel} differs from skills/"
        );
    }
}

#[test]
fn the_plugin_version_is_the_crate_version() {
    for f in [
        "plugin/.claude-plugin/plugin.json",
        "plugin/.codex-plugin/plugin.json",
    ] {
        let v: serde_json::Value = serde_json::from_str(&read(f)).unwrap();
        assert_eq!(v["version"], env!("CARGO_PKG_VERSION"), "{f}");
        assert_eq!(v["name"], "building-the-new-internet", "{f}");
        assert_eq!(v["license"], env!("CARGO_PKG_LICENSE"), "{f}");
    }
}

#[test]
fn the_marketplaces_point_at_the_plugin() {
    let claude: serde_json::Value =
        serde_json::from_str(&read(".claude-plugin/marketplace.json")).unwrap();
    assert_eq!(claude["plugins"][0]["source"], "./plugin");
    let codex: serde_json::Value =
        serde_json::from_str(&read(".agents/plugins/marketplace.json")).unwrap();
    assert_eq!(codex["plugins"][0]["source"]["path"], "./plugin");
}

#[test]
fn the_skills_have_agent_skill_front_matter() {
    for name in SKILLS {
        let skill = read(&format!("skills/{name}/SKILL.md"));
        assert!(skill.starts_with(&format!("---\nname: {name}\ndescription: >-\n")));
        let end = skill[4..].find("\n---\n").expect("front matter closes");
        assert!(
            end < 1200,
            "{name}: the description should stay short enough to load cheaply"
        );
    }
}

#[test]
fn the_action_runs_check() {
    let action = read("action.yml");
    assert!(action.contains("newinternet check"));
    assert!(action.contains("cargo install newinternet"));
}
