//! The content model. Everything the CLI knows (gates, the crate catalogue,
//! lessons, templates) is read from `content/` and `templates/`, embedded into
//! the binary by the generated `embedded.rs`. Front matter is TOML between
//! `+++` lines, so one parser (the `toml` crate) covers every file.

use serde::Deserialize;

use crate::embedded::FILES;

/// One markdown file with its front matter split off.
#[derive(Debug, Clone)]
pub struct Doc {
    pub path: String,
    pub meta: toml::Table,
    pub body: String,
}

/// Split `+++`-delimited TOML front matter from a markdown body.
pub fn split_front_matter(text: &str) -> Result<(toml::Table, String), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let normalized = text.replace("\r\n", "\n");
    let Some(rest) = normalized.strip_prefix("+++\n") else {
        return Ok((toml::Table::new(), normalized));
    };
    let Some(end) = rest.find("\n+++") else {
        return Err("front matter opened with +++ but never closed".into());
    };
    let meta_src = &rest[..end];
    let after = &rest[end + 4..];
    let body = after.strip_prefix('\n').unwrap_or(after).to_string();
    let meta: toml::Table = meta_src
        .parse()
        .map_err(|e| format!("front matter is not valid TOML: {e}"))?;
    Ok((meta, body))
}

/// The embedded files as owned pairs (what every `*_in` function takes).
pub fn embedded() -> Vec<(String, String)> {
    FILES
        .iter()
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect()
}

/// Every embedded file whose path starts with `prefix`, sorted by path.
pub fn files_under(prefix: &str) -> Vec<(&'static str, &'static str)> {
    let mut v: Vec<_> = FILES
        .iter()
        .filter(|(p, _)| p.starts_with(prefix))
        .copied()
        .collect();
    v.sort_by(|a, b| a.0.cmp(b.0));
    v
}

/// Every markdown file under `prefix` in `files`, parsed. Panics on malformed
/// front matter: the drift tests make that impossible in a released binary.
pub fn docs_under_in(files: &[(String, String)], prefix: &str) -> Vec<Doc> {
    let mut v: Vec<Doc> = files
        .iter()
        .filter(|(p, _)| p.starts_with(prefix) && p.ends_with(".md") && !p.ends_with("README.md"))
        .map(|(path, text)| {
            let (meta, body) = split_front_matter(text)
                .unwrap_or_else(|e| panic!("{path}: {e} (run `cargo test` to see which file)"));
            Doc {
                path: path.clone(),
                meta,
                body,
            }
        })
        .collect();
    v.sort_by(|a, b| a.path.cmp(&b.path));
    v
}

fn typed<T: for<'de> Deserialize<'de>>(doc: &Doc) -> T {
    doc.meta
        .clone()
        .try_into()
        .unwrap_or_else(|e| panic!("{}: front matter does not match its schema: {e}", doc.path))
}

// ---------------------------------------------------------------------------
// Gates
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum GateKind {
    /// Runs on every `newinternet check`.
    Mechanical,
    /// Runs only when asked for (slow), e.g. `--wasm`.
    Optional,
    /// Cannot be decided by a machine; listed for a person to tick.
    Manual,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GateMeta {
    pub id: String,
    pub code: String,
    pub title: String,
    pub severity: Severity,
    pub kind: GateKind,
    #[serde(default)]
    pub playbook: Vec<String>,
    pub fix: String,
    /// Command a person runs for a manual gate.
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub data: toml::Table,
}

#[derive(Debug, Clone)]
pub struct Gate {
    pub meta: GateMeta,
    pub body: String,
    pub path: String,
}

impl Gate {
    /// First paragraph of the body: the plain-language "why".
    pub fn why(&self) -> String {
        first_paragraph(&self.body)
    }

    pub fn data_strings(&self, key: &str) -> Vec<String> {
        self.meta
            .data
            .get(key)
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn data_table(&self, key: &str) -> toml::Table {
        self.meta
            .data
            .get(key)
            .and_then(|v| v.as_table())
            .cloned()
            .unwrap_or_default()
    }
}

pub fn first_paragraph(body: &str) -> String {
    body.trim()
        .split("\n\n")
        .find(|p| !p.trim_start().starts_with('#'))
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn gates() -> Vec<Gate> {
    gates_in(&embedded())
}

pub fn gates_in(files: &[(String, String)]) -> Vec<Gate> {
    let mut v: Vec<Gate> = docs_under_in(files, "content/gates/")
        .into_iter()
        .map(|d| Gate {
            meta: typed(&d),
            body: d.body,
            path: d.path,
        })
        .collect();
    v.sort_by(|a, b| a.meta.code.cmp(&b.meta.code));
    v
}

// ---------------------------------------------------------------------------
// Crate catalogue
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fit {
    /// Does the job of what it replaces for most users today.
    Good,
    /// Covers the common case; check the rest against the crate's README.
    Partial,
    /// Not a replacement yet; listed so nobody assumes it is.
    NotYet,
}

impl Fit {
    pub fn label(self) -> &'static str {
        match self {
            Fit::Good => "good",
            Fit::Partial => "partial",
            Fit::NotYet => "not-yet",
        }
    }
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Measure {
    pub claim: String,
    pub method: String,
    pub source: String,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct CrateEntry {
    /// What you type after `cargo add`.
    pub name: String,
    pub title: String,
    pub category: String,
    /// crates.io crates this can stand in for; `newinternet swap` matches on these.
    #[serde(default)]
    pub replaces: Vec<String>,
    pub fit: Fit,
    /// `published` (on crates.io), `git` (public repo, use by tag), `coming-soon`.
    pub status: String,
    pub repository: String,
    /// The version crates.io served when this entry was last checked.
    #[serde(default)]
    pub version_checked: Option<String>,
    pub checked: String,
    #[serde(default)]
    pub measured: Vec<Measure>,
    /// The established alternative, said fairly.
    #[serde(default)]
    pub alternative: Option<String>,
    /// Things to know before relying on it.
    #[serde(default)]
    pub caveat: Option<String>,
}

impl CrateEntry {
    pub fn link(&self) -> String {
        if self.status == "published" {
            format!("https://crates.io/crates/{}", self.name)
        } else {
            self.repository.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub struct CatalogueItem {
    pub entry: CrateEntry,
    pub body: String,
    pub path: String,
}

pub fn catalogue() -> Vec<CatalogueItem> {
    catalogue_in(&embedded())
}

pub fn catalogue_in(files: &[(String, String)]) -> Vec<CatalogueItem> {
    let mut v: Vec<CatalogueItem> = docs_under_in(files, "content/crates/")
        .into_iter()
        .map(|d| CatalogueItem {
            entry: typed(&d),
            body: d.body,
            path: d.path,
        })
        .collect();
    v.sort_by(|a, b| {
        (a.entry.category.as_str(), a.entry.name.as_str())
            .cmp(&(b.entry.category.as_str(), b.entry.name.as_str()))
    });
    v
}

// ---------------------------------------------------------------------------
// Lessons
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Contains {
    pub pattern: String,
    pub why: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LessonCheck {
    /// Gate ids to run; empty means every mechanical gate.
    #[serde(default)]
    pub gates: Vec<String>,
    /// Crates that must be direct dependencies.
    #[serde(default)]
    pub deps: Vec<String>,
    /// Text that must appear somewhere in the project's Rust sources.
    #[serde(default)]
    pub contains: Vec<Contains>,
    /// Run `cargo test` as part of the check.
    #[serde(default)]
    pub run_tests: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LessonMeta {
    pub id: String,
    pub track: String,
    pub track_title: String,
    pub order: u32,
    pub title: String,
    pub minutes: u32,
    /// `ready` or `coming-soon`.
    pub status: String,
    #[serde(default)]
    pub check: LessonCheck,
}

#[derive(Debug, Clone)]
pub struct Lesson {
    pub meta: LessonMeta,
    pub body: String,
    pub path: String,
}

pub fn lessons() -> Vec<Lesson> {
    lessons_in(&embedded())
}

pub fn lessons_in(files: &[(String, String)]) -> Vec<Lesson> {
    let mut v: Vec<Lesson> = docs_under_in(files, "content/learn/")
        .into_iter()
        .map(|d| Lesson {
            meta: typed(&d),
            body: d.body,
            path: d.path,
        })
        .collect();
    v.sort_by(|a, b| {
        (a.meta.track.as_str(), a.meta.order).cmp(&(b.meta.track.as_str(), b.meta.order))
    });
    v
}

// ---------------------------------------------------------------------------
// Playbook pages and the skill front page
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct PageMeta {
    pub title: String,
    pub order: u32,
    /// One line an agent reads to decide whether to open the page.
    pub summary: String,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub meta: PageMeta,
    pub body: String,
    /// File stem, e.g. `stack`.
    pub slug: String,
    pub path: String,
}

pub fn playbook() -> Vec<Page> {
    playbook_in(&embedded())
}

pub fn playbook_in(files: &[(String, String)]) -> Vec<Page> {
    let mut v: Vec<Page> = docs_under_in(files, "content/playbook/")
        .into_iter()
        .map(|d| {
            let slug = d
                .path
                .rsplit('/')
                .next()
                .unwrap_or(&d.path)
                .trim_end_matches(".md")
                .to_string();
            Page {
                meta: typed(&d),
                body: d.body,
                slug,
                path: d.path,
            }
        })
        .collect();
    v.sort_by_key(|p| p.meta.order);
    v
}

#[derive(Debug, Clone, Deserialize)]
pub struct SkillMeta {
    pub name: String,
    pub description: String,
}

pub fn skill_front() -> (SkillMeta, String) {
    skill_front_in(&embedded())
}

pub fn skill_front_in(files: &[(String, String)]) -> (SkillMeta, String) {
    let (_, text) = files
        .iter()
        .find(|(p, _)| p == "content/skill.md")
        .expect("content/skill.md exists");
    let (meta, body) = split_front_matter(text).expect("content/skill.md front matter");
    let meta: SkillMeta = meta.try_into().expect("content/skill.md schema");
    (meta, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_round_trip() {
        let (m, b) = split_front_matter("+++\nid = \"x\"\n+++\n\nbody\n").unwrap();
        assert_eq!(m["id"].as_str(), Some("x"));
        assert_eq!(b, "\nbody\n");
        let (m, b) = split_front_matter("no front matter").unwrap();
        assert!(m.is_empty());
        assert_eq!(b, "no front matter");
        assert!(split_front_matter("+++\nid = 1\n").is_err());
    }

    #[test]
    fn crlf_front_matter_parses() {
        let (m, _) = split_front_matter("+++\r\nid = \"y\"\r\n+++\r\nbody").unwrap();
        assert_eq!(m["id"].as_str(), Some("y"));
    }
}
