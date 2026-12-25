//! The playbook's gates as machine checks. Each gate's words (title, fix, why)
//! and its data (crate lists, URL schemes) live in `content/gates/*.md`; this
//! file holds only the logic, keyed by the gate's `id`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use semver::{Op, Version, VersionReq};

use crate::content::{Gate, GateKind, Severity};
use crate::project::{DepKind, DepSource, Member, Project, display, line_of_key};
use crate::rustscan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Issue {
    pub level: Level,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pass,
    Warn,
    Fail,
    Skip,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Warn => "WARN",
            Status::Fail => "FAIL",
            Status::Skip => "SKIP",
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct GateResult {
    pub id: String,
    pub code: String,
    pub title: String,
    pub status: Status,
    /// One line: what was found.
    pub message: String,
    /// One line: what to do about it (empty when it passed).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fix: String,
    pub playbook: Vec<String>,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Clone, Default)]
pub struct CheckOptions {
    /// Also run the slow wasm32 build gate.
    pub wasm: bool,
    /// Run only these gate ids (empty: all).
    pub only: Vec<String>,
}

/// What a gate implementation returns.
pub enum Outcome {
    /// Issues found (possibly none) and the message to show when there are none.
    Checked { issues: Vec<Issue>, ok: String },
    /// The gate does not apply or could not run, with the reason.
    Skipped(String),
}

fn ok(msg: impl Into<String>) -> Outcome {
    Outcome::Checked {
        issues: vec![],
        ok: msg.into(),
    }
}

struct Ctx<'a> {
    p: &'a Project,
    g: &'a Gate,
    opts: &'a CheckOptions,
}

impl Ctx<'_> {
    fn rel(&self, path: &Path) -> String {
        let s = path
            .strip_prefix(&self.p.root)
            .map(|r| r.display().to_string())
            .unwrap_or_else(|_| display(path));
        s.replace('\\', "/")
    }
    fn issue(
        &self,
        level: Level,
        message: impl Into<String>,
        file: Option<&Path>,
        line: Option<usize>,
    ) -> Issue {
        Issue {
            level,
            message: message.into(),
            file: file.map(|f| self.rel(f)),
            line,
        }
    }
    /// A reason the project gave for an exception: `[*.metadata.newinternet] <key> = { name = "reason" }`.
    fn allowed(&self, key: &str, name: &str) -> Option<String> {
        let mut tables = vec![self.p.workspace_ni_metadata()];
        tables.extend(self.p.members.iter().map(Member::ni_metadata));
        tables.iter().find_map(|t| {
            t.get(key)
                .and_then(|v| v.get(name))
                .and_then(|r| r.as_str())
                .filter(|r| !r.trim().is_empty())
                .map(str::to_string)
        })
    }
}

/// Every mechanical (and, when asked, optional) gate, in code order.
pub fn run_all(project: &Project, opts: &CheckOptions) -> Vec<GateResult> {
    crate::content::gates()
        .iter()
        .filter(|g| g.meta.kind != GateKind::Manual)
        .filter(|g| opts.only.is_empty() || opts.only.contains(&g.meta.id))
        .map(|g| run_one(project, g, opts))
        .collect()
}

pub fn run_one(project: &Project, gate: &Gate, opts: &CheckOptions) -> GateResult {
    let ctx = Ctx {
        p: project,
        g: gate,
        opts,
    };
    let base = |status, message: String, fix: String, issues| GateResult {
        id: gate.meta.id.clone(),
        code: gate.meta.code.clone(),
        title: gate.meta.title.clone(),
        status,
        message,
        fix,
        playbook: gate.meta.playbook.clone(),
        issues,
    };

    if let Some(reason) = ctx.allowed("allow", &gate.meta.id) {
        return base(
            Status::Pass,
            format!("allowed by the project: {reason}"),
            String::new(),
            vec![],
        );
    }

    let outcome = implementation(&gate.meta.id)
        .map(|f| f(&ctx))
        .unwrap_or_else(|| Outcome::Skipped("no implementation for this gate yet".into()));

    match outcome {
        Outcome::Skipped(why) => base(Status::Skip, why, String::new(), vec![]),
        Outcome::Checked { mut issues, ok } => {
            if gate.meta.severity == Severity::Warning {
                for i in &mut issues {
                    if i.level == Level::Error {
                        i.level = Level::Warning;
                    }
                }
            }
            let worst = issues.iter().map(|i| i.level).max().unwrap_or(Level::Info);
            let status = match worst {
                Level::Error => Status::Fail,
                Level::Warning => Status::Warn,
                Level::Info => Status::Pass,
            };
            let message = if status == Status::Pass {
                if issues.is_empty() {
                    ok
                } else {
                    issues
                        .iter()
                        .map(|i| i.message.clone())
                        .collect::<Vec<_>>()
                        .join("; ")
                }
            } else {
                let n = issues.iter().filter(|i| i.level == worst).count();
                let first = issues
                    .iter()
                    .find(|i| i.level == worst)
                    .map(|i| i.message.clone())
                    .unwrap_or_default();
                if n > 1 {
                    format!("{first} (and {} more)", n - 1)
                } else {
                    first
                }
            };
            let fix = if status == Status::Pass {
                String::new()
            } else {
                gate.meta.fix.clone()
            };
            base(status, message, fix, issues)
        }
    }
}

type GateFn = fn(&Ctx) -> Outcome;

/// The id -> logic table. A test asserts every mechanical/optional gate in
/// `content/gates/` has an entry here, and every entry has a content file.
fn implementation(id: &str) -> Option<GateFn> {
    Some(match id {
        "no-c-toolchain" => no_c_toolchain,
        "name-traps" => name_traps,
        "allocator-in-binary" => allocator_in_binary,
        "no-allocator-in-library" => no_allocator_in_library,
        "library-installs-allocator" => library_installs_allocator,
        "rusty-alloc-floor" => rusty_alloc_floor,
        "house-json" => house_json,
        "house-zlib" => house_zlib,
        "no-database-client" => no_database_client,
        "unsafe-has-safety-comment" => unsafe_has_safety_comment,
        "unsafe-lint-posture" => unsafe_lint_posture,
        "version-policy" => version_policy,
        "git-deps-at-tag" => git_deps_at_tag,
        "lockfile-committed" => lockfile_committed,
        "candle-lockstep" => candle_lockstep,
        "mid-verify-hygiene" => mid_verify_hygiene,
        "license" => license,
        "wasm32-builds" => wasm32_builds,
        _ => return None,
    })
}

pub fn implemented_ids() -> Vec<&'static str> {
    [
        "no-c-toolchain",
        "name-traps",
        "allocator-in-binary",
        "no-allocator-in-library",
        "library-installs-allocator",
        "rusty-alloc-floor",
        "house-json",
        "house-zlib",
        "no-database-client",
        "unsafe-has-safety-comment",
        "unsafe-lint-posture",
        "version-policy",
        "git-deps-at-tag",
        "lockfile-committed",
        "candle-lockstep",
        "mid-verify-hygiene",
        "license",
        "wasm32-builds",
    ]
    .into_iter()
    .filter(|id| implementation(id).is_some())
    .collect()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn graph_note(ctx: &Ctx) -> Option<Issue> {
    ctx.p.graph_error.as_ref().map(|e| {
        ctx.issue(
            Level::Info,
            format!("dependency graph unavailable ({e}); checked direct dependencies only"),
            None,
            None,
        )
    })
}

// ---------------------------------------------------------------------------
// NI001 no C toolchain
// ---------------------------------------------------------------------------

fn no_c_toolchain(ctx: &Ctx) -> Outcome {
    let g = ctx.g;
    let build_tools: BTreeSet<String> = g.data_strings("build_tools").into_iter().collect();
    let pure_sys: BTreeSet<String> = g.data_strings("pure_sys").into_iter().collect();
    let c_crates = g.data_table("c_crates");
    let conditional = g.data_table("conditional");
    let known_upstream = g.data_table("known_upstream");
    let mut issues = Vec::new();

    let hint_for = |name: &str| -> Option<String> {
        if let Some(h) = c_crates.get(name).and_then(|v| v.as_str()) {
            return Some(h.to_string());
        }
        if name.ends_with("-sys") && !pure_sys.contains(name) {
            return Some("a `-sys` crate binds a C library".into());
        }
        None
    };

    if let Some(graph) = &ctx.p.graph {
        let reach = graph.reachable(&BTreeSet::new());
        let member_ids: BTreeSet<&String> = graph.members.iter().collect();
        // (package id, why it is C, the parents that make it count)
        let mut flagged: Vec<(String, String)> = Vec::new();
        for id in &reach {
            if member_ids.contains(id) {
                continue;
            }
            let name = graph.name(id);
            if let Some(h) = hint_for(&name) {
                flagged.push((id.clone(), h));
            }
        }
        let flagged_ids: BTreeSet<String> = flagged.iter().map(|(i, _)| i.clone()).collect();
        for (tool, parents) in graph.build_edges_into(&reach) {
            let tool_name = graph.name(&tool);
            if !build_tools.contains(&tool_name) || flagged_ids.contains(&tool) {
                continue;
            }
            let mut counting = Vec::new();
            for p in &parents {
                if flagged_ids.contains(p) {
                    continue; // the -sys crate above already explains it
                }
                let pname = graph.name(p);
                if let Some(feature) = conditional.get(&pname).and_then(|v| v.as_str()) {
                    let on = graph
                        .pkgs
                        .get(p)
                        .is_some_and(|pk| pk.features.iter().any(|f| f == feature));
                    if on {
                        continue;
                    }
                    counting.push(format!(
                        "{pname} (turn on its `{feature}` feature: run `cargo add {pname} -F {feature}` in the crate that depends on it)"
                    ));
                } else {
                    counting.push(pname);
                }
            }
            if !counting.is_empty() {
                flagged.push((
                    tool.clone(),
                    format!(
                        "a build script compiles C through `{tool_name}`, used by {}",
                        counting.join(", ")
                    ),
                ));
            }
        }

        for (id, why) in flagged {
            let name = graph.name(&id);
            let chain = graph.chain_to(&id).join(" -> ");
            if let Some(reason) = ctx.allowed("allow-c", &name) {
                issues.push(ctx.issue(
                    Level::Info,
                    format!("{name}: allowed by the project ({reason})"),
                    None,
                    None,
                ));
                continue;
            }
            let upstream: BTreeSet<String> = known_upstream
                .get(&name)
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            if !upstream.is_empty() && !graph.reachable(&upstream).contains(&id) {
                issues.push(ctx.issue(
                    Level::Warning,
                    format!(
                        "{name} comes in only through a house crate ({chain}): a known upstream issue, nothing to change in your project, but building still needs a C compiler"
                    ),
                    None,
                    None,
                ));
                continue;
            }
            issues.push(ctx.issue(Level::Error, format!("{name}: {why} ({chain})"), None, None));
        }
    } else {
        issues.extend(graph_note(ctx));
        for (_, d) in ctx.p.deps() {
            if d.kind == DepKind::Dev {
                continue;
            }
            let hint = hint_for(&d.package).or_else(|| {
                (d.kind == DepKind::Build && build_tools.contains(&d.package))
                    .then(|| format!("`{}` compiles C in a build script", d.package))
            });
            if let Some(h) = hint {
                if let Some(reason) = ctx.allowed("allow-c", &d.package) {
                    issues.push(ctx.issue(
                        Level::Info,
                        format!("{}: allowed ({reason})", d.package),
                        None,
                        None,
                    ));
                } else {
                    issues.push(ctx.issue(
                        Level::Error,
                        format!("{}: {h}", d.package),
                        Some(&d.manifest),
                        Some(d.line),
                    ));
                }
            }
        }
    }

    // build scripts that call a C toolchain directly
    for m in &ctx.p.members {
        let b = m.dir.join("build.rs");
        if !b.is_file() {
            continue;
        }
        let src = read(&b);
        for (i, line) in src.lines().enumerate() {
            for needle in ["cc::Build", "cmake::", "bindgen::"] {
                if line.contains(needle) && !line.trim_start().starts_with("//") {
                    issues.push(ctx.issue(
                        Level::Error,
                        format!("build script calls `{needle}`"),
                        Some(&b),
                        Some(i + 1),
                    ));
                }
            }
        }
    }

    let n = ctx
        .p
        .graph
        .as_ref()
        .map(|g| g.reachable(&BTreeSet::new()).len());
    Outcome::Checked {
        issues,
        ok: match n {
            Some(n) => {
                format!("no C toolchain in {n} packages (normal and build edges, every target)")
            }
            None => "no C crates among the direct dependencies".into(),
        },
    }
}

// ---------------------------------------------------------------------------
// NI002 crates.io names that belong to strangers
// ---------------------------------------------------------------------------

fn name_traps(ctx: &Ctx) -> Outcome {
    let traps = ctx.g.data_table("traps");
    let mut issues = Vec::new();
    for (_, d) in ctx.p.deps() {
        if d.source != DepSource::Registry {
            continue;
        }
        if let Some(ours) = traps.get(&d.package).and_then(|v| v.as_str()) {
            issues.push(ctx.issue(
                Level::Error,
                format!(
                    "`{}` on crates.io is somebody else's crate; ours is {ours}",
                    d.package
                ),
                Some(&d.manifest),
                Some(d.line),
            ));
        }
    }
    Outcome::Checked {
        issues,
        ok: "no dependency uses a crates.io name that belongs to someone else".into(),
    }
}

// ---------------------------------------------------------------------------
// Allocator gates
// ---------------------------------------------------------------------------

/// (crate, feature) pairs whose crate installs rusty_alloc as the global allocator.
fn installers(g: &Gate) -> Vec<(String, Option<String>)> {
    g.meta
        .data
        .get("installers")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let c = t.get("crate")?.as_str()?.to_string();
            let f = t
                .get("feature")
                .and_then(|f| f.as_str())
                .map(str::to_string);
            Some((c, f))
        })
        .collect()
}

/// Which installer crates (if any) put rusty_alloc in this build through a feature.
fn installed_by_dependency(ctx: &Ctx, member: &Member) -> Vec<String> {
    let mut out = Vec::new();
    let inst = installers(ctx.g);
    if let Some(graph) = &ctx.p.graph {
        let reach = graph.reachable(&BTreeSet::new());
        for (c, f) in &inst {
            for id in graph.find(&reach, c) {
                let on = match f {
                    Some(f) => graph.pkgs.get(&id).is_some_and(|p| p.features.contains(f)),
                    None => true,
                };
                if on && !out.contains(c) {
                    out.push(c.clone());
                }
            }
        }
    } else {
        for d in member.deps.iter().filter(|d| d.kind == DepKind::Normal) {
            for (c, f) in &inst {
                if &d.package == c {
                    let on = match f {
                        Some(f) => d.default_features || d.features.contains(f),
                        None => true,
                    };
                    if on && !out.contains(c) {
                        out.push(c.clone());
                    }
                }
            }
        }
    }
    out
}

fn allocator_in_binary(ctx: &Ctx) -> Outcome {
    let markers = ctx.g.data_strings("markers");
    let seam_members: BTreeSet<String> = ctx
        .p
        .members
        .iter()
        .filter(|m| {
            m.deps
                .iter()
                .any(|d| d.package == "rusty_alloc-api" || d.package == "rusty_alloc")
        })
        .map(|m| m.name.replace('-', "_"))
        .collect();
    let mut issues = Vec::new();
    let mut bins = 0;
    for m in &ctx.p.members {
        let from_dep = installed_by_dependency(ctx, m);
        for bin in m.bins() {
            bins += 1;
            let src = read(&bin.src_path);
            let lines = rustscan::global_allocator_lines(&src);
            let file = Some(bin.src_path.as_path());
            match lines.as_slice() {
                [] => {
                    if from_dep.is_empty() {
                        issues.push(ctx.issue(
                            Level::Error,
                            format!("binary `{}` runs on the system allocator", bin.name),
                            file,
                            Some(1),
                        ));
                    } else {
                        issues.push(ctx.issue(
                            Level::Info,
                            format!(
                                "binary `{}` gets rusty_alloc from {}'s default feature",
                                bin.name,
                                from_dep.join(", ")
                            ),
                            file,
                            None,
                        ));
                    }
                }
                [line] => {
                    let window: String = src
                        .lines()
                        .skip(line - 1)
                        .take(4)
                        .collect::<Vec<_>>()
                        .join(" ");
                    let ty = window
                        .split_once(':')
                        .map(|(_, r)| r.split('=').next().unwrap_or("").trim().to_string())
                        .unwrap_or_default();
                    let first_seg = ty.split("::").next().unwrap_or("").trim().to_string();
                    let house = markers.iter().any(|mk| window.contains(mk.as_str()))
                        || seam_members.contains(&first_seg);
                    if !house {
                        issues.push(ctx.issue(
                            Level::Error,
                            format!("binary `{}` sets a non-house allocator (`{ty}`)", bin.name),
                            file,
                            Some(*line),
                        ));
                    } else if !from_dep.is_empty() {
                        issues.push(ctx.issue(
                            Level::Error,
                            format!(
                                "binary `{}` declares an allocator and {} installs another: the build will fail to link. Set `default-features = false` on {}",
                                bin.name,
                                from_dep.join(", "),
                                from_dep.join(", ")
                            ),
                            file,
                            Some(*line),
                        ));
                    }
                }
                _ => issues.push(ctx.issue(
                    Level::Error,
                    format!(
                        "binary `{}` declares #[global_allocator] {} times",
                        bin.name,
                        lines.len()
                    ),
                    file,
                    Some(lines[1]),
                )),
            }
        }
    }
    if bins == 0 {
        return Outcome::Skipped(
            "no binary targets: a library must not choose the allocator".into(),
        );
    }
    Outcome::Checked {
        issues,
        ok: format!("{bins} binary target(s) run on rusty_alloc"),
    }
}

fn no_allocator_in_library(ctx: &Ctx) -> Outcome {
    let mut issues = Vec::new();
    let mut libs = 0;
    for m in &ctx.p.members {
        let Some(lib) = m.lib() else { continue };
        libs += 1;
        let Some(src_dir) = lib.src_path.parent() else {
            continue;
        };
        let bin_paths: BTreeSet<PathBuf> = m.bins().map(|b| b.src_path.clone()).collect();
        let bin_dir = src_dir.join("bin");
        let mut files = BTreeSet::new();
        collect_rs(src_dir, &mut files);
        for f in files {
            if bin_paths.contains(&f) || f.starts_with(&bin_dir) {
                continue;
            }
            for line in rustscan::global_allocator_lines(&read(&f)) {
                issues.push(ctx.issue(
                    Level::Error,
                    format!("library `{}` declares #[global_allocator]", m.name),
                    Some(&f),
                    Some(line),
                ));
            }
        }
    }
    if libs == 0 {
        return Outcome::Skipped("no library targets".into());
    }
    Outcome::Checked {
        issues,
        ok: format!("no allocator declared in {libs} library target(s)"),
    }
}

fn collect_rs(dir: &Path, out: &mut BTreeSet<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if !p.join("Cargo.toml").is_file() {
                collect_rs(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.insert(p);
        }
    }
}

fn library_installs_allocator(ctx: &Ctx) -> Outcome {
    let inst = installers(ctx.g);
    let mut issues = Vec::new();
    let mut libs = 0;
    for m in ctx
        .p
        .members
        .iter()
        .filter(|m| !m.has_bin() && m.lib().is_some())
    {
        libs += 1;
        for d in m.deps.iter().filter(|d| d.kind == DepKind::Normal) {
            for (c, f) in &inst {
                if &d.package != c {
                    continue;
                }
                let on = match f {
                    Some(f) => d.default_features || d.features.contains(f),
                    None => true,
                };
                if on {
                    issues.push(ctx.issue(
                        Level::Error,
                        format!(
                            "library `{}` takes {c} with its allocator on; every app that uses it inherits that choice",
                            m.name
                        ),
                        Some(&d.manifest),
                        Some(d.line),
                    ));
                }
            }
        }
    }
    if libs == 0 {
        return Outcome::Skipped("no library-only packages".into());
    }
    Outcome::Checked {
        issues,
        ok: format!("{libs} library package(s) leave the allocator to the app"),
    }
}

fn rusty_alloc_floor(ctx: &Ctx) -> Outcome {
    let floor = ctx
        .g
        .meta
        .data
        .get("floor")
        .and_then(|v| v.as_str())
        .and_then(|s| Version::parse(s).ok())
        .unwrap_or_else(|| Version::new(0, 4, 0));
    let names = ctx.g.data_strings("crates");
    let mut issues = Vec::new();
    let mut seen = 0;
    for (_, d) in ctx.p.deps() {
        if !names.contains(&d.package) {
            continue;
        }
        seen += 1;
        if let Some(req) = d.req.as_deref().and_then(|r| VersionReq::parse(r).ok()) {
            for c in &req.comparators {
                let v = Version::new(c.major, c.minor.unwrap_or(0), c.patch.unwrap_or(0));
                let admits_low = matches!(
                    c.op,
                    Op::Exact | Op::Caret | Op::Tilde | Op::Wildcard | Op::GreaterEq | Op::Greater
                ) && v < floor;
                if admits_low {
                    issues.push(ctx.issue(
                        Level::Error,
                        format!(
                            "{} = \"{}\" allows releases below {floor}",
                            d.package,
                            d.req.as_deref().unwrap_or("")
                        ),
                        Some(&d.manifest),
                        Some(d.line),
                    ));
                }
            }
        }
    }
    if let Some(graph) = &ctx.p.graph {
        let reach = graph.reachable(&BTreeSet::new());
        for n in &names {
            for id in graph.find(&reach, n) {
                if let Some(p) = graph.pkgs.get(&id)
                    && Version::parse(&p.version).is_ok_and(|v| v < floor)
                {
                    seen += 1;
                    issues.push(ctx.issue(
                        Level::Error,
                        format!("the build resolves {n} {} (below {floor})", p.version),
                        None,
                        None,
                    ));
                }
            }
        }
    }
    if seen == 0 && issues.is_empty() {
        return Outcome::Skipped("rusty_alloc is not a direct dependency".into());
    }
    Outcome::Checked {
        issues,
        ok: format!("rusty_alloc requirements are at or above {floor}"),
    }
}

// ---------------------------------------------------------------------------
// House forks installed by [patch]
// ---------------------------------------------------------------------------

fn root_patch(p: &Project, name: &str) -> Option<toml::Table> {
    p.root_manifest
        .get("patch")
        .and_then(|t| t.get("crates-io"))
        .and_then(|t| t.get(name))
        .and_then(|t| t.as_table())
        .cloned()
}

/// `(name, source)` of every package in the workspace's `Cargo.lock`, or
/// `None` when there is no readable lockfile.
fn lock_packages(root: &Path) -> Option<Vec<(String, String)>> {
    let lock: toml::Table = std::fs::read_to_string(root.join("Cargo.lock"))
        .ok()?
        .parse()
        .ok()?;
    Some(
        lock.get("package")?
            .as_array()?
            .iter()
            .filter_map(|p| {
                let name = p.get("name")?.as_str()?.to_string();
                let source = p
                    .get("source")
                    .and_then(|s| s.as_str())
                    .unwrap_or_default()
                    .to_string();
                Some((name, source))
            })
            .collect(),
    )
}

fn house_json(ctx: &Ctx) -> Outcome {
    let fork = ctx
        .g
        .meta
        .data
        .get("fork")
        .and_then(|v| v.as_str())
        .unwrap_or("github.com/remade-with-rust/rusty_json_turbo")
        .to_lowercase();
    // The fork's own release tags carry the `serde_json` shim. Its repository
    // also mirrors upstream's `v1.0.<n>` tags, which hold upstream serde_json:
    // a patch at one of those resolves from the fork's URL and installs
    // upstream, so the URL alone proves nothing.
    let tag_prefix = ctx
        .g
        .meta
        .data
        .get("release_tag_prefix")
        .and_then(|v| v.as_str())
        .unwrap_or("rusty_json_turbo-v");
    let fork_package = ctx
        .g
        .meta
        .data
        .get("package")
        .and_then(|v| v.as_str())
        .unwrap_or("rusty_json_turbo");
    let mut issues = Vec::new();
    let root_manifest = ctx.p.root.join("Cargo.toml");
    let root_line = |k: &str| Some(line_of_key(&ctx.p.root_manifest_text, k));
    // A warning by default so a first lesson isn't blocked by a [patch]
    // table; `--strict` (which fails on any warning) makes it binding.
    let level = Level::Warning;

    for (_, d) in ctx.p.deps() {
        if d.package == "rusty_json_turbo" && d.key == "serde_json" {
            issues.push(ctx.issue(
                level,
                "serde_json is renamed to rusty_json_turbo: that converts only your own calls and leaves every other crate on upstream, as a different type",
                Some(&d.manifest),
                Some(d.line),
            ));
        }
    }

    let patch = root_patch(ctx.p, "serde_json");
    let patched = patch.as_ref().is_some_and(|t| {
        t.get("git")
            .and_then(|g| g.as_str())
            .is_some_and(|g| g.to_lowercase().contains(&fork))
    });
    if let Some(t) = &patch
        && patched
        && t.get("tag").is_none()
    {
        issues.push(ctx.issue(
            level,
            "the serde_json patch points at the fork without a release tag",
            Some(&root_manifest),
            root_line("serde_json"),
        ));
    }
    if let Some(tag) = patch
        .as_ref()
        .filter(|_| patched)
        .and_then(|t| t.get("tag"))
        .and_then(|v| v.as_str())
        && !tag.starts_with(tag_prefix)
    {
        issues.push(ctx.issue(
            level,
            format!(
                "the serde_json patch is at tag `{tag}`, not one of the fork's release tags (`{tag_prefix}<x.y.z>`): the fork's `v1.0.<n>` tags mirror upstream serde_json and hold no shim, so this installs upstream from git"
            ),
            Some(&root_manifest),
            root_line("serde_json"),
        ));
    }
    // serde_json from the fork's git source with no fork package beside it is
    // upstream serde_json fetched from the fork's repository.
    let no_fork_package = || {
        format!(
            "serde_json resolves from the fork's git source, but the build has no `{fork_package}` package: the patch's tag holds upstream serde_json; patch at a `{tag_prefix}<x.y.z>` tag and run `cargo update -p serde_json`"
        )
    };

    let uses_json = match &ctx.p.graph {
        Some(graph) => {
            let reach = graph.reachable(&BTreeSet::new());
            let ids = graph.find(&reach, "serde_json");
            let mut from_fork = false;
            for id in &ids {
                let src = graph
                    .pkgs
                    .get(id)
                    .and_then(|p| p.source.clone())
                    .unwrap_or_default()
                    .to_lowercase();
                if src.contains(&fork) {
                    from_fork = true;
                    continue;
                }
                if patched {
                    issues.push(ctx.issue(
                        level,
                        "the serde_json patch is in the manifest but not in effect: either a `serde_json = \"1.0.x\"` requirement asks for a newer release than the fork's tag (write `serde_json = \"1\"`), or the lockfile is stale (run `cargo update -p serde_json`)",
                        Some(&root_manifest),
                        root_line("serde_json"),
                    ));
                } else {
                    issues.push(ctx.issue(
                        level,
                        format!(
                            "serde_json resolves to upstream crates.io ({})",
                            graph.chain_to(id).join(" -> ")
                        ),
                        Some(&root_manifest),
                        None,
                    ));
                }
            }
            if from_fork && graph.find(&reach, fork_package).is_empty() {
                issues.push(ctx.issue(
                    level,
                    no_fork_package(),
                    Some(&root_manifest),
                    root_line("serde_json"),
                ));
            }
            !ids.is_empty()
        }
        None => {
            issues.extend(graph_note(ctx));
            // Without the graph, the lockfile still says what was resolved.
            if let Some(lock) = lock_packages(&ctx.p.root) {
                let from_fork = lock
                    .iter()
                    .any(|(name, src)| name == "serde_json" && src.to_lowercase().contains(&fork));
                if from_fork && !lock.iter().any(|(name, _)| name == fork_package) {
                    issues.push(ctx.issue(
                        level,
                        no_fork_package(),
                        Some(&ctx.p.root.join("Cargo.lock")),
                        None,
                    ));
                }
            }
            let direct = ctx.p.deps().any(|(_, d)| d.package == "serde_json");
            if direct && !patched {
                issues.push(ctx.issue(
                    level,
                    "serde_json is a dependency and the workspace has no [patch.crates-io] serde_json table",
                    Some(&root_manifest),
                    None,
                ));
            }
            direct
        }
    };
    if !uses_json && issues.is_empty() {
        return Outcome::Skipped("serde_json is not in the build".into());
    }
    Outcome::Checked {
        issues,
        ok: "serde_json resolves to the house fork across the whole graph".into(),
    }
}

fn house_zlib(ctx: &Ctx) -> Outcome {
    let fork = ctx
        .g
        .meta
        .data
        .get("fork")
        .and_then(|v| v.as_str())
        .unwrap_or("github.com/remade-with-rust/rusty_zlib")
        .to_lowercase();
    let Some(graph) = &ctx.p.graph else {
        return Outcome::Skipped("needs the dependency graph".into());
    };
    let reach = graph.reachable(&BTreeSet::new());
    let flate = graph.find(&reach, "flate2");
    let zlibrs = graph.find(&reach, "zlib-rs");
    if flate.is_empty() && zlibrs.is_empty() {
        return Outcome::Skipped("no deflate crate in the build".into());
    }
    let mut issues = Vec::new();
    let forked = zlibrs.iter().all(|id| {
        graph
            .pkgs
            .get(id)
            .and_then(|p| p.source.clone())
            .is_some_and(|s| s.to_lowercase().contains(&fork))
    });
    if zlibrs.is_empty() {
        issues.push(ctx.issue(
            Level::Warning,
            format!(
                "flate2 is in the build on its default backend ({})",
                graph.chain_to(&flate[0]).join(" -> ")
            ),
            None,
            None,
        ));
    } else if !forked {
        issues.push(ctx.issue(
            Level::Warning,
            "zlib-rs resolves to upstream, not the house fork",
            None,
            None,
        ));
    }
    Outcome::Checked {
        issues,
        ok: "deflate goes through the house zlib fork".into(),
    }
}

// ---------------------------------------------------------------------------
// NI009 storage: no database client, no connection strings
// ---------------------------------------------------------------------------

fn no_database_client(ctx: &Ctx) -> Outcome {
    let crates = ctx.g.data_table("crates");
    let schemes = ctx.g.data_strings("schemes");
    let env_keys = ctx.g.data_strings("env_keys");
    let mut issues = Vec::new();
    for (_, d) in ctx.p.deps() {
        if d.kind == DepKind::Dev {
            continue;
        }
        if let Some(h) = crates.get(&d.package).and_then(|v| v.as_str()) {
            issues.push(ctx.issue(
                Level::Error,
                format!("`{}` is a database client: {h}", d.package),
                Some(&d.manifest),
                Some(d.line),
            ));
        }
    }
    for f in ctx.p.config_like_files() {
        let text = read(&f);
        for (i, line) in text.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("//") || t.starts_with('#') {
                continue;
            }
            let lower = line.to_lowercase();
            for s in &schemes {
                let needle = format!("{s}://");
                if let Some(pos) = lower.find(&needle) {
                    let before = lower[..pos].chars().last();
                    if before.is_none_or(|c| !c.is_ascii_alphanumeric() && c != '+') {
                        issues.push(ctx.issue(
                            Level::Error,
                            format!("a `{s}://` connection string"),
                            Some(&f),
                            Some(i + 1),
                        ));
                    }
                }
            }
            for k in &env_keys {
                if line.contains(k.as_str()) {
                    issues.push(ctx.issue(
                        Level::Error,
                        format!("reads `{k}`, a database connection setting"),
                        Some(&f),
                        Some(i + 1),
                    ));
                }
            }
        }
    }
    Outcome::Checked {
        issues,
        ok: "no database client and no connection string".into(),
    }
}

// ---------------------------------------------------------------------------
// unsafe
// ---------------------------------------------------------------------------

fn unsafe_has_safety_comment(ctx: &Ctx) -> Outcome {
    let mut issues = Vec::new();
    let mut total = 0;
    for f in ctx.p.rust_sources() {
        let src = read(&f);
        for hit in rustscan::unsafe_sites(&src) {
            total += 1;
            if !rustscan::has_safety_comment(&src, hit.line) {
                issues.push(ctx.issue(
                    Level::Error,
                    format!("{} without a `// SAFETY:` comment", hit.what),
                    Some(&f),
                    Some(hit.line),
                ));
            }
        }
    }
    Outcome::Checked {
        issues,
        ok: if total == 0 {
            "no unsafe code".into()
        } else {
            format!("all {total} unsafe sites carry a SAFETY comment")
        },
    }
}

fn lint_level(t: Option<&toml::Value>) -> Option<String> {
    let v = t?.get("rust")?.get("unsafe_code")?;
    v.as_str()
        .map(str::to_string)
        .or_else(|| v.get("level").and_then(|l| l.as_str()).map(str::to_string))
}

fn unsafe_lint_posture(ctx: &Ctx) -> Outcome {
    let ws_level = lint_level(
        ctx.p
            .root_manifest
            .get("workspace")
            .and_then(|w| w.get("lints")),
    );
    let mut issues = Vec::new();
    for m in &ctx.p.members {
        let lints = m.manifest.get("lints");
        let inherits = lints
            .and_then(|l| l.get("workspace"))
            .and_then(|w| w.as_bool())
            == Some(true);
        let level = if inherits {
            ws_level.clone()
        } else {
            lint_level(lints)
        };
        let strict = level
            .as_deref()
            .is_some_and(|l| l == "forbid" || l == "deny");
        let attr = m.targets.iter().any(|t| {
            let s = read(&t.src_path);
            s.contains("#![forbid(unsafe_code)]") || s.contains("#![deny(unsafe_code)]")
        });
        if !strict && !attr {
            issues.push(ctx.issue(
                Level::Warning,
                format!("`{}` does not deny unsafe code by default", m.name),
                Some(&m.manifest_path),
                None,
            ));
        }
    }
    Outcome::Checked {
        issues,
        ok: "every package denies or forbids unsafe code unless it opts in".into(),
    }
}

// ---------------------------------------------------------------------------
// Version policy
// ---------------------------------------------------------------------------

fn version_policy(ctx: &Ctx) -> Outcome {
    let mut issues = Vec::new();
    for (_, d) in ctx.p.deps() {
        let Some(r) = d.req.as_deref() else { continue };
        let Ok(req) = VersionReq::parse(r) else {
            continue;
        };
        for c in &req.comparators {
            let msg = match c.op {
                Op::Exact => Some(format!("{} = \"{r}\" is an exact pin", d.package)),
                Op::Less | Op::LessEq => {
                    Some(format!("{} = \"{r}\" has an upper bound", d.package))
                }
                Op::Wildcard if c.minor.is_none() && r.trim() == "*" => Some(format!(
                    "{} = \"*\" accepts any version, including the next major",
                    d.package
                )),
                _ => None,
            };
            if let Some(m) = msg {
                issues.push(ctx.issue(Level::Error, m, Some(&d.manifest), Some(d.line)));
            }
        }
    }
    Outcome::Checked {
        issues,
        ok: "requirements are floors or caret ranges: no `=` pins, no upper bounds".into(),
    }
}

fn git_deps_at_tag(ctx: &Ctx) -> Outcome {
    let mut issues = Vec::new();
    let mut check = |name: &str, tag: bool, branch: bool, rev: bool, file: &Path, line: usize| {
        if tag {
            return;
        }
        let (level, what) = if rev {
            (Level::Warning, "a bare commit (`rev`)")
        } else if branch {
            (Level::Error, "a branch")
        } else {
            (Level::Error, "the default branch")
        };
        issues.push(ctx.issue(
            level,
            format!("git dependency `{name}` follows {what}, not a release tag"),
            Some(file),
            Some(line),
        ));
    };
    for (_, d) in ctx.p.deps() {
        if let DepSource::Git {
            tag, branch, rev, ..
        } = &d.source
        {
            check(
                &d.package,
                tag.is_some(),
                branch.is_some(),
                rev.is_some(),
                &d.manifest,
                d.line,
            );
        }
    }
    if let Some(patch) = ctx.p.root_manifest.get("patch").and_then(|p| p.as_table()) {
        for (_, reg) in patch {
            for (name, v) in reg.as_table().into_iter().flatten() {
                if v.get("git").is_some() {
                    check(
                        name,
                        v.get("tag").is_some(),
                        v.get("branch").is_some(),
                        v.get("rev").is_some(),
                        &ctx.p.root.join("Cargo.toml"),
                        line_of_key(&ctx.p.root_manifest_text, name),
                    );
                }
            }
        }
    }
    Outcome::Checked {
        issues,
        ok: "every git dependency points at a release tag".into(),
    }
}

fn lockfile_committed(ctx: &Ctx) -> Outcome {
    let level = if ctx.p.has_bin() {
        Level::Error
    } else {
        Level::Warning
    };
    let mut issues = Vec::new();
    if !ctx.p.root.join("Cargo.lock").is_file() {
        issues.push(ctx.issue(level, "no Cargo.lock at the workspace root", None, None));
    }
    let gi = ctx.p.root.join(".gitignore");
    for (i, line) in read(&gi).lines().enumerate() {
        let l = line.trim().trim_start_matches('/');
        if l == "Cargo.lock" {
            issues.push(ctx.issue(
                level,
                ".gitignore excludes Cargo.lock",
                Some(&gi),
                Some(i + 1),
            ));
        }
    }
    Outcome::Checked {
        issues,
        ok: "Cargo.lock exists and is not ignored".into(),
    }
}

fn candle_lockstep(ctx: &Ctx) -> Outcome {
    let names = ctx.g.data_strings("crates");
    let mut reqs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, d) in ctx.p.deps() {
        if names.contains(&d.package) {
            reqs.entry(d.package.clone())
                .or_default()
                .insert(d.req.clone().unwrap_or_else(|| "(none)".into()));
        }
    }
    if reqs.is_empty() {
        return Outcome::Skipped("candle is not a dependency".into());
    }
    let mut issues = Vec::new();
    let all: BTreeSet<String> = reqs.values().flatten().cloned().collect();
    if all.len() > 1 {
        issues.push(ctx.issue(
            Level::Error,
            format!("candle crates use different requirements: {reqs:?}"),
            None,
            None,
        ));
    }
    if let Some(graph) = &ctx.p.graph {
        let reach = graph.reachable(&BTreeSet::new());
        let mut versions: BTreeMap<String, String> = BTreeMap::new();
        for n in &names {
            for id in graph.find(&reach, n) {
                if let Some(p) = graph.pkgs.get(&id) {
                    let mm = p.version.split('.').take(2).collect::<Vec<_>>().join(".");
                    versions.insert(n.clone(), mm);
                }
            }
        }
        let distinct: BTreeSet<&String> = versions.values().collect();
        if distinct.len() > 1 {
            issues.push(ctx.issue(
                Level::Error,
                format!("the build resolves different candle minors: {versions:?}"),
                None,
                None,
            ));
        }
    }
    Outcome::Checked {
        issues,
        ok: "candle-core, candle-nn and candle-transformers move in lockstep".into(),
    }
}

fn mid_verify_hygiene(ctx: &Ctx) -> Outcome {
    let uses = ctx
        .p
        .deps()
        .any(|(_, d)| d.package == "mid-verify" && d.kind != DepKind::Dev);
    if !uses {
        return Outcome::Skipped("mid-verify is not a dependency".into());
    }
    let mut issues = Vec::new();
    let mut rollback = false;
    for f in ctx.p.rust_sources() {
        let src = read(&f);
        let code = rustscan::strip_comments_and_strings(&src);
        if code.contains("check_rollback") {
            rollback = true;
        }
        for (i, line) in src.lines().enumerate() {
            if line.contains("expected_audience")
                && (line.contains("\"*\"") || line.contains("\"\""))
            {
                issues.push(ctx.issue(
                    Level::Error,
                    "expected_audience is a wildcard or empty: any site's token would be accepted",
                    Some(&f),
                    Some(i + 1),
                ));
            }
        }
    }
    if !rollback {
        issues.push(ctx.issue(
            Level::Error,
            "mid-verify is used but nothing calls `check_rollback`: a stolen device could replay an old roster",
            None,
            None,
        ));
    }
    Outcome::Checked {
        issues,
        ok: "sign-in verification calls check_rollback and pins the audience".into(),
    }
}

fn license(ctx: &Ctx) -> Outcome {
    let want = ctx
        .g
        .meta
        .data
        .get("expression")
        .and_then(|v| v.as_str())
        .unwrap_or("MIT OR Apache-2.0")
        .to_string();
    let ws_license = ctx
        .p
        .root_manifest
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("license"))
        .and_then(|l| l.as_str())
        .map(str::to_string);
    let mut issues = Vec::new();
    for m in &ctx.p.members {
        let lic = m.manifest.get("package").and_then(|p| p.get("license"));
        let value = match lic {
            Some(toml::Value::String(s)) => Some(s.clone()),
            Some(t) if t.get("workspace").and_then(|w| w.as_bool()) == Some(true) => {
                ws_license.clone()
            }
            _ => None,
        };
        if value.as_deref() != Some(want.as_str()) {
            issues.push(ctx.issue(
                Level::Warning,
                format!(
                    "`{}` is licensed {} rather than {want}",
                    m.name,
                    value.map(|v| format!("\"{v}\"")).unwrap_or_else(|| "(no licence field)".into())
                ),
                Some(&m.manifest_path),
                None,
            ));
        }
    }
    for f in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let exists = [f.to_string(), format!("{f}.md"), format!("{f}.txt")]
            .iter()
            .any(|c| ctx.p.root.join(c).is_file());
        if !exists {
            issues.push(ctx.issue(
                Level::Warning,
                format!("{f} is missing at the root"),
                None,
                None,
            ));
        }
    }
    Outcome::Checked {
        issues,
        ok: format!("{want}, with both licence files"),
    }
}

fn wasm32_builds(ctx: &Ctx) -> Outcome {
    if !ctx.opts.wasm {
        return Outcome::Skipped(
            "run with --wasm to build every library for wasm32-unknown-unknown (slow)".into(),
        );
    }
    let members: Vec<&Member> = ctx
        .p
        .members
        .iter()
        .filter(|m| m.lib().is_some())
        .filter(|m| m.ni_metadata().get("wasm").and_then(|w| w.as_bool()) != Some(false))
        .collect();
    if members.is_empty() {
        return Outcome::Skipped(
            "no library targets to build for wasm32 (binaries are checked on their native target)"
                .into(),
        );
    }
    let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.current_dir(&ctx.p.root).args([
        "check",
        "--lib",
        "--target",
        "wasm32-unknown-unknown",
        "--quiet",
    ]);
    for m in &members {
        cmd.arg("-p").arg(&m.name);
    }
    let out = match cmd.output() {
        Ok(o) => o,
        Err(e) => return Outcome::Skipped(format!("could not run cargo: {e}")),
    };
    if out.status.success() {
        let names: Vec<&str> = members.iter().map(|m| m.name.as_str()).collect();
        return ok(format!(
            "{} build for wasm32-unknown-unknown",
            names.join(", ")
        ));
    }
    let err = String::from_utf8_lossy(&out.stderr);
    if err.contains("target may not be installed") || err.contains("can't find crate for `core`") {
        return Outcome::Skipped(
            "the wasm32-unknown-unknown target is not installed: `rustup target add wasm32-unknown-unknown`".into(),
        );
    }
    let first = err
        .lines()
        .find(|l| l.starts_with("error"))
        .unwrap_or("cargo check failed")
        .to_string();
    Outcome::Checked {
        issues: vec![ctx.issue(
            Level::Error,
            format!("wasm32 build failed: {first}"),
            None,
            None,
        )],
        ok: String::new(),
    }
}
