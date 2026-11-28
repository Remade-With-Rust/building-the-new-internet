//! `newinternet swap`: read a project's dependencies and suggest house crates
//! from the catalogue, with the fit rating, the measured number and a link.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::content::{CatalogueItem, catalogue};
use crate::project::{DepKind, DepSource, Project};

#[derive(Debug, Clone, Serialize)]
pub struct Suggestion {
    /// The dependency you have.
    pub have: String,
    /// `direct` (in your Cargo.toml) or `transitive` (pulled in by something else).
    pub how: String,
    /// The house crate to consider.
    pub suggest: String,
    pub fit: String,
    pub title: String,
    pub link: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternative: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caveat: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Trap {
    pub have: String,
    pub ours: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SwapReport {
    pub schema: &'static str,
    pub suggestions: Vec<Suggestion>,
    /// crates.io names that belong to someone else.
    pub traps: Vec<Trap>,
}

pub fn suggest(project: &Project, include_transitive: bool) -> SwapReport {
    let cat = catalogue();
    let mut direct: BTreeSet<String> = BTreeSet::new();
    for (_, d) in project.deps() {
        if d.kind != DepKind::Dev && d.source == DepSource::Registry {
            direct.insert(d.package.clone());
        }
    }
    let mut transitive: BTreeSet<String> = BTreeSet::new();
    if include_transitive && let Some(g) = &project.graph {
        for id in g.reachable(&BTreeSet::new()) {
            let name = g.name(&id);
            if !direct.contains(&name) {
                transitive.insert(name);
            }
        }
    }
    let mut suggestions = Vec::new();
    for (have, how) in direct
        .iter()
        .map(|n| (n, "direct"))
        .chain(transitive.iter().map(|n| (n, "transitive")))
    {
        for item in cat
            .iter()
            .filter(|c| c.entry.replaces.iter().any(|r| r == have))
        {
            if direct.contains(&item.entry.name) {
                continue; // already using it
            }
            suggestions.push(to_suggestion(have, how, item));
        }
    }
    let traps_table = crate::content::gates()
        .into_iter()
        .find(|g| g.meta.id == "name-traps")
        .map(|g| g.data_table("traps"))
        .unwrap_or_default();
    let traps = direct
        .iter()
        .filter_map(|n| {
            traps_table
                .get(n)
                .and_then(|v| v.as_str())
                .map(|ours| Trap {
                    have: n.clone(),
                    ours: ours.to_string(),
                })
        })
        .collect();
    SwapReport {
        schema: "newinternet/swap@1",
        suggestions,
        traps,
    }
}

fn to_suggestion(have: &str, how: &str, item: &CatalogueItem) -> Suggestion {
    let e = &item.entry;
    Suggestion {
        have: have.to_string(),
        how: how.to_string(),
        suggest: e.name.clone(),
        fit: e.fit.label().to_string(),
        title: e.title.clone(),
        link: e.link(),
        measured: e
            .measured
            .first()
            .map(|m| format!("{} ({}; {})", m.claim, m.method, m.source)),
        alternative: e.alternative.clone(),
        caveat: e.caveat.clone(),
    }
}

pub fn human(r: &SwapReport) -> String {
    let mut out = String::new();
    if r.suggestions.is_empty() && r.traps.is_empty() {
        out.push_str(
            "Nothing to swap: no dependency here has a house replacement in the catalogue.\n",
        );
        out.push_str("Browse the whole catalogue with `newinternet crates`.\n");
        return out;
    }
    for t in &r.traps {
        out.push_str(&format!(
            "  TRAP  `{}` on crates.io is somebody else's crate. Ours is {}.\n",
            t.have, t.ours
        ));
    }
    if !r.traps.is_empty() {
        out.push('\n');
    }
    for s in &r.suggestions {
        out.push_str(&format!(
            "  {} ({}) -> {}   fit: {}\n      {}\n",
            s.have, s.how, s.suggest, s.fit, s.title
        ));
        if let Some(m) = &s.measured {
            out.push_str(&format!("      measured: {m}\n"));
        }
        if let Some(a) = &s.alternative {
            out.push_str(&format!("      fair to say: {a}\n"));
        }
        if let Some(c) = &s.caveat {
            out.push_str(&format!("      before you switch: {c}\n"));
        }
        out.push_str(&format!("      {}\n\n", s.link));
    }
    out.push_str("fit: good = does the job for most users today; partial = the common case, check the README; not-yet = do not switch yet.\n");
    out
}

/// `newinternet crates`: the whole catalogue as a table.
pub fn catalogue_table() -> String {
    let mut out = String::new();
    let mut last = String::new();
    for item in catalogue() {
        let e = &item.entry;
        if e.category != last {
            out.push_str(&format!("\n{}\n", e.category));
            last = e.category.clone();
        }
        out.push_str(&format!(
            "  {:<22} {:<8} {:<12} {}\n",
            e.name,
            e.fit.label(),
            e.status,
            e.title
        ));
    }
    out.push_str("\nDetails, numbers and methods: content/crates/<name>.md, or `newinternet crates <name>`.\n");
    out
}
