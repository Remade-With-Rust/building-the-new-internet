//! Reading a Rust project: its manifests (parsed directly, so most gates work
//! with no network), and, when cargo can resolve it, the full dependency graph
//! from `cargo metadata`.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepKind {
    Normal,
    Dev,
    Build,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepSource {
    Registry,
    Git {
        url: String,
        tag: Option<String>,
        branch: Option<String>,
        rev: Option<String>,
    },
    Path(String),
}

/// One dependency as written in a manifest (after `workspace = true` is resolved).
#[derive(Debug, Clone)]
pub struct DepDecl {
    /// The key in the manifest (what code calls it).
    pub key: String,
    /// The package actually depended on (`package = "..."` or the key).
    pub package: String,
    pub req: Option<String>,
    pub kind: DepKind,
    pub source: DepSource,
    pub default_features: bool,
    pub features: Vec<String>,
    /// Which manifest this came from, and the line of its key (best effort).
    pub manifest: PathBuf,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Target {
    pub name: String,
    pub kinds: Vec<String>,
    pub src_path: PathBuf,
}

impl Target {
    pub fn is_bin(&self) -> bool {
        self.kinds.iter().any(|k| k == "bin")
    }
    pub fn is_lib(&self) -> bool {
        self.kinds.iter().any(|k| {
            matches!(
                k.as_str(),
                "lib" | "rlib" | "cdylib" | "staticlib" | "dylib"
            )
        })
    }
}

#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub dir: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: toml::Table,
    pub manifest_text: String,
    pub targets: Vec<Target>,
    pub deps: Vec<DepDecl>,
}

impl Member {
    pub fn bins(&self) -> impl Iterator<Item = &Target> {
        self.targets.iter().filter(|t| t.is_bin())
    }
    pub fn lib(&self) -> Option<&Target> {
        self.targets.iter().find(|t| t.is_lib())
    }
    pub fn has_bin(&self) -> bool {
        self.bins().next().is_some()
    }
    /// `[package.metadata.newinternet]`, or an empty table.
    pub fn ni_metadata(&self) -> toml::Table {
        self.manifest
            .get("package")
            .and_then(|p| p.get("metadata"))
            .and_then(|m| m.get("newinternet"))
            .and_then(|n| n.as_table())
            .cloned()
            .unwrap_or_default()
    }
}

/// A package in the resolved graph.
#[derive(Debug, Clone)]
pub struct Pkg {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub features: Vec<String>,
}

/// The resolved dependency graph, normal and build edges only (dev edges of
/// workspace members are dropped: what runs on a node is what matters).
#[derive(Debug, Clone, Default)]
pub struct Graph {
    pub pkgs: HashMap<String, Pkg>,
    /// id -> [(dep id, is_build_edge)]
    pub edges: HashMap<String, Vec<(String, bool)>>,
    pub members: Vec<String>,
}

impl Graph {
    /// Every package reachable from the workspace members through normal and
    /// build edges, optionally pretending the packages named in `cut` are absent.
    pub fn reachable(&self, cut: &BTreeSet<String>) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut queue: VecDeque<String> = self.members.iter().cloned().collect();
        while let Some(id) = queue.pop_front() {
            if !seen.insert(id.clone()) {
                continue;
            }
            for (dep, _) in self.edges.get(&id).into_iter().flatten() {
                let name = self.pkgs.get(dep).map(|p| p.name.as_str()).unwrap_or("");
                if !cut.contains(name) && !seen.contains(dep) {
                    queue.push_back(dep.clone());
                }
            }
        }
        seen
    }

    /// Packages reached through at least one build-dependency edge, with the
    /// package that declared that edge.
    pub fn build_edges_into(&self, reach: &BTreeSet<String>) -> BTreeMap<String, BTreeSet<String>> {
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for from in reach {
            for (to, is_build) in self.edges.get(from).into_iter().flatten() {
                if *is_build && reach.contains(to) {
                    out.entry(to.clone()).or_default().insert(from.clone());
                }
            }
        }
        out
    }

    /// Direct parents of `id` within `reach`.
    pub fn parents(&self, id: &str, reach: &BTreeSet<String>) -> BTreeSet<String> {
        reach
            .iter()
            .filter(|from| {
                self.edges
                    .get(*from)
                    .is_some_and(|ds| ds.iter().any(|(d, _)| d == id))
            })
            .cloned()
            .collect()
    }

    /// The shortest chain of package names from a workspace member to `id`.
    pub fn chain_to(&self, id: &str) -> Vec<String> {
        let mut prev: HashMap<String, String> = HashMap::new();
        let mut queue: VecDeque<String> = self.members.iter().cloned().collect();
        let mut seen: BTreeSet<String> = self.members.iter().cloned().collect();
        while let Some(cur) = queue.pop_front() {
            if cur == id {
                let mut path = vec![cur.clone()];
                let mut at = cur;
                while let Some(p) = prev.get(&at) {
                    path.push(p.clone());
                    at = p.clone();
                }
                path.reverse();
                return path.iter().map(|i| self.name(i)).collect();
            }
            for (dep, _) in self.edges.get(&cur).into_iter().flatten() {
                if seen.insert(dep.clone()) {
                    prev.insert(dep.clone(), cur.clone());
                    queue.push_back(dep.clone());
                }
            }
        }
        vec![self.name(id)]
    }

    pub fn name(&self, id: &str) -> String {
        self.pkgs
            .get(id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| id.to_string())
    }

    pub fn find(&self, reach: &BTreeSet<String>, name: &str) -> Vec<String> {
        reach
            .iter()
            .filter(|id| self.pkgs.get(*id).is_some_and(|p| p.name == name))
            .cloned()
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct Project {
    pub root: PathBuf,
    pub root_manifest: toml::Table,
    pub root_manifest_text: String,
    pub members: Vec<Member>,
    pub graph: Option<Graph>,
    /// Why the graph is missing, when it is.
    pub graph_error: Option<String>,
}

impl Project {
    pub fn has_bin(&self) -> bool {
        self.members.iter().any(Member::has_bin)
    }

    /// Every dependency declaration of every member.
    pub fn deps(&self) -> impl Iterator<Item = (&Member, &DepDecl)> {
        self.members
            .iter()
            .flat_map(|m| m.deps.iter().map(move |d| (m, d)))
    }

    /// `[workspace.metadata.newinternet]` merged over by nothing; members add their own.
    pub fn workspace_ni_metadata(&self) -> toml::Table {
        self.root_manifest
            .get("workspace")
            .and_then(|w| w.get("metadata"))
            .and_then(|m| m.get("newinternet"))
            .and_then(|n| n.as_table())
            .cloned()
            .unwrap_or_default()
    }

    /// Rust source files a gate should read: every target's source directory,
    /// plus build scripts, skipping `target/`, hidden folders and nested packages.
    pub fn rust_sources(&self) -> Vec<PathBuf> {
        self.source_files(&["rs"])
    }

    /// Files that might hold configuration (connection strings and the like).
    pub fn config_like_files(&self) -> Vec<PathBuf> {
        let mut v = self.source_files(&["rs", "toml", "env", "yaml", "yml", "json"]);
        for m in &self.members {
            for name in [".env", ".env.example", ".env.local"] {
                let p = m.dir.join(name);
                if p.is_file() && !v.contains(&p) {
                    v.push(p);
                }
            }
        }
        v
    }

    fn source_files(&self, exts: &[&str]) -> Vec<PathBuf> {
        let mut dirs: BTreeSet<PathBuf> = BTreeSet::new();
        let mut files: BTreeSet<PathBuf> = BTreeSet::new();
        for m in &self.members {
            for t in &m.targets {
                if t.kinds.iter().any(|k| k == "custom-build") {
                    files.insert(t.src_path.clone());
                } else if let Some(d) = t.src_path.parent() {
                    dirs.insert(d.to_path_buf());
                }
            }
            for extra in ["src", "tests", "examples", "benches"] {
                let d = m.dir.join(extra);
                if d.is_dir() {
                    dirs.insert(d);
                }
            }
            let b = m.dir.join("build.rs");
            if b.is_file() {
                files.insert(b);
            }
            if exts.contains(&"toml") {
                files.insert(m.manifest_path.clone());
            }
        }
        for d in dirs {
            walk(&d, exts, &mut files, true);
        }
        files.into_iter().collect()
    }
}

fn walk(dir: &Path, exts: &[&str], out: &mut BTreeSet<PathBuf>, top: bool) {
    if !top && dir.join("Cargo.toml").is_file() {
        return; // a nested package is not part of this one
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if name.starts_with('.') || name == "target" || name == "node_modules" {
                continue;
            }
            walk(&p, exts, out, false);
        } else if let Some(ext) = p.extension().and_then(|e| e.to_str())
            && exts.contains(&ext)
        {
            out.insert(p);
        }
    }
}

// ---------------------------------------------------------------------------
// Loading
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
pub struct LoadOptions {
    /// Never run `cargo metadata`; manifest-only analysis.
    pub no_graph: bool,
}

pub fn load(path: &Path, opts: LoadOptions) -> Result<Project, String> {
    let start = if path.is_file() {
        path.parent().unwrap_or(Path::new(".")).to_path_buf()
    } else {
        path.to_path_buf()
    };
    let start = std::fs::canonicalize(&start)
        .map_err(|e| format!("cannot open {}: {e}", start.display()))?;
    if !start.join("Cargo.toml").is_file() {
        return Err(format!(
            "no Cargo.toml in {}. Run this inside a Rust project, or create one with `newinternet new cli my-app`.",
            display(&start)
        ));
    }

    let (graph, graph_error, meta) = if opts.no_graph {
        (
            None,
            Some("skipped (--no-graph)".to_string()),
            None::<Metadata>,
        )
    } else {
        match cargo_metadata(&start) {
            Ok(m) => (Some(build_graph(&m)), None, Some(m)),
            Err(e) => (None, Some(e), None),
        }
    };

    let root = match &meta {
        Some(m) => PathBuf::from(&m.workspace_root),
        None => find_workspace_root(&start),
    };
    let root = std::fs::canonicalize(&root).unwrap_or(root);
    let root_manifest_text = std::fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|e| format!("cannot read {}: {e}", root.join("Cargo.toml").display()))?;
    let root_manifest: toml::Table = root_manifest_text.parse().map_err(|e| {
        format!(
            "{} is not valid TOML: {e}",
            root.join("Cargo.toml").display()
        )
    })?;

    let mut members = Vec::new();
    match &meta {
        Some(m) => {
            for id in &m.workspace_members {
                let Some(p) = m.packages.iter().find(|p| &p.id == id) else {
                    continue;
                };
                let manifest_path = PathBuf::from(&p.manifest_path);
                let targets = p
                    .targets
                    .iter()
                    .map(|t| Target {
                        name: t.name.clone(),
                        kinds: t.kind.clone(),
                        src_path: PathBuf::from(&t.src_path),
                    })
                    .collect();
                members.push(read_member(&manifest_path, Some(targets), &root_manifest)?);
            }
        }
        None => {
            for manifest_path in discover_members(&root, &root_manifest) {
                members.push(read_member(&manifest_path, None, &root_manifest)?);
            }
        }
    }
    members.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(Project {
        root,
        root_manifest,
        root_manifest_text,
        members,
        graph,
        graph_error,
    })
}

pub fn display(p: &Path) -> String {
    let s = p.display().to_string();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

fn find_workspace_root(start: &Path) -> PathBuf {
    let mut best = start.to_path_buf();
    let mut cur = start.parent();
    while let Some(dir) = cur {
        let m = dir.join("Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(&m)
            && let Ok(t) = text.parse::<toml::Table>()
            && t.contains_key("workspace")
        {
            best = dir.to_path_buf();
            break;
        }
        cur = dir.parent();
    }
    best
}

fn discover_members(root: &Path, root_manifest: &toml::Table) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if root_manifest.contains_key("package") {
        out.push(root.join("Cargo.toml"));
    }
    let members = root_manifest
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
        .cloned()
        .unwrap_or_default();
    for m in members.iter().filter_map(|v| v.as_str()) {
        if let Some(prefix) = m.strip_suffix("/*") {
            if let Ok(rd) = std::fs::read_dir(root.join(prefix)) {
                let mut found: Vec<PathBuf> = rd
                    .flatten()
                    .map(|e| e.path().join("Cargo.toml"))
                    .filter(|p| p.is_file())
                    .collect();
                found.sort();
                out.extend(found);
            }
        } else {
            let p = root.join(m).join("Cargo.toml");
            if p.is_file() {
                out.push(p);
            }
        }
    }
    out.dedup();
    out
}

fn infer_targets(dir: &Path, name: &str, manifest: &toml::Table) -> Vec<Target> {
    let mut v = Vec::new();
    let lib = dir.join("src/lib.rs");
    if lib.is_file() {
        v.push(Target {
            name: name.replace('-', "_"),
            kinds: vec!["lib".into()],
            src_path: lib,
        });
    }
    let main = dir.join("src/main.rs");
    if main.is_file() {
        v.push(Target {
            name: name.into(),
            kinds: vec!["bin".into()],
            src_path: main,
        });
    }
    if let Ok(rd) = std::fs::read_dir(dir.join("src/bin")) {
        for e in rd.flatten() {
            let p = e.path();
            let src = if p.is_dir() {
                p.join("main.rs")
            } else {
                p.clone()
            };
            if src.extension().is_some_and(|x| x == "rs") && src.is_file() {
                let stem = if p.is_dir() {
                    e.file_name().to_string_lossy().into_owned()
                } else {
                    p.file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default()
                };
                v.push(Target {
                    name: stem,
                    kinds: vec!["bin".into()],
                    src_path: src,
                });
            }
        }
    }
    for b in manifest
        .get("bin")
        .and_then(|b| b.as_array())
        .into_iter()
        .flatten()
    {
        if let Some(path) = b.get("path").and_then(|p| p.as_str()) {
            let src = dir.join(path);
            if !v.iter().any(|t| t.src_path == src) {
                v.push(Target {
                    name: b
                        .get("name")
                        .and_then(|n| n.as_str())
                        .unwrap_or(name)
                        .into(),
                    kinds: vec!["bin".into()],
                    src_path: src,
                });
            }
        }
    }
    if dir.join("build.rs").is_file() {
        v.push(Target {
            name: "build-script-build".into(),
            kinds: vec!["custom-build".into()],
            src_path: dir.join("build.rs"),
        });
    }
    v
}

fn read_member(
    manifest_path: &Path,
    targets: Option<Vec<Target>>,
    root_manifest: &toml::Table,
) -> Result<Member, String> {
    let manifest_path = std::fs::canonicalize(manifest_path).unwrap_or(manifest_path.to_path_buf());
    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("cannot read {}: {e}", manifest_path.display()))?;
    let manifest: toml::Table = text
        .parse()
        .map_err(|e| format!("{} is not valid TOML: {e}", manifest_path.display()))?;
    let dir = manifest_path
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let name = manifest
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("(unnamed)")
        .to_string();
    let targets = targets.unwrap_or_else(|| infer_targets(&dir, &name, &manifest));
    let ws_deps = root_manifest
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(|d| d.as_table())
        .cloned()
        .unwrap_or_default();

    let mut deps = Vec::new();
    let mut collect = |table: Option<&toml::Value>, kind: DepKind| {
        let Some(t) = table.and_then(|t| t.as_table()) else {
            return;
        };
        for (key, val) in t {
            deps.push(dep_decl(key, val, kind, &ws_deps, &manifest_path, &text));
        }
    };
    collect(manifest.get("dependencies"), DepKind::Normal);
    collect(manifest.get("dev-dependencies"), DepKind::Dev);
    collect(manifest.get("build-dependencies"), DepKind::Build);
    if let Some(targets_tbl) = manifest.get("target").and_then(|t| t.as_table()) {
        for (_, tv) in targets_tbl {
            collect(tv.get("dependencies"), DepKind::Normal);
            collect(tv.get("dev-dependencies"), DepKind::Dev);
            collect(tv.get("build-dependencies"), DepKind::Build);
        }
    }

    Ok(Member {
        name,
        dir,
        manifest_path,
        manifest,
        manifest_text: text,
        targets,
        deps,
    })
}

/// Best-effort line number of a dependency key in a manifest.
pub fn line_of_key(text: &str, key: &str) -> usize {
    for (i, line) in text.lines().enumerate() {
        let l = line.trim_start();
        if let Some(rest) = l.strip_prefix(key) {
            let rest = rest.trim_start();
            if rest.starts_with('=') || rest.starts_with('.') {
                return i + 1;
            }
        }
        if l.starts_with('[') && l.contains(&format!("dependencies.{key}]")) {
            return i + 1;
        }
    }
    1
}

fn dep_decl(
    key: &str,
    val: &toml::Value,
    kind: DepKind,
    ws_deps: &toml::Table,
    manifest: &Path,
    text: &str,
) -> DepDecl {
    let mut table = match val {
        toml::Value::String(s) => {
            let mut t = toml::Table::new();
            t.insert("version".into(), toml::Value::String(s.clone()));
            t
        }
        toml::Value::Table(t) => t.clone(),
        _ => toml::Table::new(),
    };
    if table.get("workspace").and_then(|w| w.as_bool()) == Some(true) {
        let mut merged = match ws_deps.get(key) {
            Some(toml::Value::String(s)) => {
                let mut t = toml::Table::new();
                t.insert("version".into(), toml::Value::String(s.clone()));
                t
            }
            Some(toml::Value::Table(t)) => t.clone(),
            _ => toml::Table::new(),
        };
        // features are additive; optional is member-local
        if let Some(f) = table.get("features") {
            let mut all: Vec<toml::Value> = merged
                .get("features")
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();
            all.extend(f.as_array().cloned().unwrap_or_default());
            merged.insert("features".into(), toml::Value::Array(all));
        }
        table = merged;
    }
    let s = |k: &str| table.get(k).and_then(|v| v.as_str()).map(str::to_string);
    let source = if let Some(url) = s("git") {
        DepSource::Git {
            url,
            tag: s("tag"),
            branch: s("branch"),
            rev: s("rev"),
        }
    } else if let Some(p) = s("path") {
        DepSource::Path(p)
    } else {
        DepSource::Registry
    };
    DepDecl {
        key: key.to_string(),
        package: s("package").unwrap_or_else(|| key.to_string()),
        req: s("version"),
        kind,
        source,
        default_features: table
            .get("default-features")
            .or_else(|| table.get("default_features"))
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        features: table
            .get("features")
            .and_then(|f| f.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        manifest: manifest.to_path_buf(),
        line: line_of_key(text, key),
    }
}

// ---------------------------------------------------------------------------
// cargo metadata
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct Metadata {
    packages: Vec<MPackage>,
    workspace_members: Vec<String>,
    workspace_root: String,
    resolve: Option<MResolve>,
}

#[derive(Debug, Deserialize)]
struct MPackage {
    id: String,
    name: String,
    version: String,
    source: Option<String>,
    manifest_path: String,
    targets: Vec<MTarget>,
}

#[derive(Debug, Deserialize)]
struct MTarget {
    name: String,
    kind: Vec<String>,
    src_path: String,
}

#[derive(Debug, Deserialize)]
struct MResolve {
    nodes: Vec<MNode>,
}

#[derive(Debug, Deserialize)]
struct MNode {
    id: String,
    #[serde(default)]
    deps: Vec<MNodeDep>,
    #[serde(default)]
    features: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct MNodeDep {
    pkg: String,
    #[serde(default)]
    dep_kinds: Vec<MDepKind>,
}

#[derive(Debug, Deserialize)]
struct MDepKind {
    kind: Option<String>,
}

fn cargo_metadata(dir: &Path) -> Result<Metadata, String> {
    let lock = find_workspace_root(dir).join("Cargo.lock");
    let lock_existed = lock.is_file() || dir.join("Cargo.lock").is_file();
    let run = |offline: bool| -> Result<Metadata, String> {
        let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
        cmd.arg("metadata")
            .arg("--format-version")
            .arg("1")
            .arg("--manifest-path")
            .arg(dir.join("Cargo.toml"));
        if offline {
            cmd.arg("--offline");
        }
        let out = cmd
            .output()
            .map_err(|e| format!("could not run cargo: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let first = err
                .lines()
                .find(|l| l.starts_with("error"))
                .unwrap_or_else(|| err.lines().next().unwrap_or("cargo metadata failed"));
            return Err(first.trim().to_string());
        }
        serde_json::from_slice(&out.stdout).map_err(|e| format!("unreadable cargo metadata: {e}"))
    };
    let result = run(false).or_else(|first| run(true).map_err(|_| first));
    // `cargo metadata` writes a lockfile when none exists. Leave the project
    // exactly as we found it: the lockfile gate reports the missing file.
    if !lock_existed {
        for candidate in [lock, dir.join("Cargo.lock")] {
            if candidate.is_file() {
                let _ = std::fs::remove_file(candidate);
            }
        }
    }
    result
}

fn build_graph(m: &Metadata) -> Graph {
    let mut g = Graph {
        members: m.workspace_members.clone(),
        ..Graph::default()
    };
    let mut features: HashMap<&str, Vec<String>> = HashMap::new();
    if let Some(r) = &m.resolve {
        for n in &r.nodes {
            features.insert(&n.id, n.features.clone());
            let mut edges = Vec::new();
            for d in &n.deps {
                let non_dev: Vec<&MDepKind> = d
                    .dep_kinds
                    .iter()
                    .filter(|k| k.kind.as_deref() != Some("dev"))
                    .collect();
                if !d.dep_kinds.is_empty() && non_dev.is_empty() {
                    continue; // dev-only edge
                }
                let is_build = non_dev.iter().any(|k| k.kind.as_deref() == Some("build"));
                edges.push((d.pkg.clone(), is_build));
            }
            g.edges.insert(n.id.clone(), edges);
        }
    }
    for p in &m.packages {
        g.pkgs.insert(
            p.id.clone(),
            Pkg {
                name: p.name.clone(),
                version: p.version.clone(),
                source: p.source.clone(),
                features: features.get(p.id.as_str()).cloned().unwrap_or_default(),
            },
        );
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_of_key_finds_inline_and_table_forms() {
        let text = "[package]\nname = \"x\"\n\n[dependencies]\nserde = \"1\"\n\n[dependencies.rand]\nversion = \"0.9\"\n";
        assert_eq!(line_of_key(text, "serde"), 5);
        assert_eq!(line_of_key(text, "rand"), 7);
    }
}
