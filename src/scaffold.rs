//! `newinternet new <template> <name>`: write a starter app from `templates/`.
//! Files ending in `.tmpl` lose the suffix; `{{name}}` becomes the package
//! name and `{{crate}}` its Rust identifier.

use std::path::{Path, PathBuf};

use crate::content::files_under;

pub fn templates() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (path, text) in files_under("templates/") {
        let mut parts = path.split('/');
        parts.next();
        let Some(name) = parts.next() else { continue };
        if path.ends_with("/TEMPLATE.md") {
            let summary = crate::content::split_front_matter(text)
                .ok()
                .and_then(|(m, _)| {
                    m.get("summary")
                        .and_then(|s| s.as_str())
                        .map(str::to_string)
                })
                .unwrap_or_default();
            out.push((name.to_string(), summary));
        }
    }
    out.sort();
    out
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Write the template into `dest` (which must be empty or absent). Returns
/// the files written, relative to `dest`.
pub fn create(template: &str, name: &str, dest: &Path) -> Result<Vec<PathBuf>, String> {
    if !valid_name(name) {
        return Err(format!(
            "`{name}` is not a good package name: use lowercase letters, digits and dashes, starting with a letter (for example `my-app`)"
        ));
    }
    let prefix = format!("templates/{template}/");
    let files: Vec<_> = files_under(&prefix)
        .into_iter()
        .filter(|(p, _)| !p.ends_with("/TEMPLATE.md"))
        .collect();
    if files.is_empty() {
        let names: Vec<String> = templates().into_iter().map(|(n, _)| n).collect();
        return Err(format!(
            "no template called `{template}`. Available: {}",
            names.join(", ")
        ));
    }
    if dest.exists() {
        let empty = std::fs::read_dir(dest)
            .map(|mut d| d.next().is_none())
            .unwrap_or(false);
        if !empty {
            return Err(format!(
                "{} already exists and is not empty; pick another name or folder",
                dest.display()
            ));
        }
    }
    let crate_ident = name.replace('-', "_");
    let mut written = Vec::new();
    for (path, text) in files {
        let rel = path[prefix.len()..].trim_end_matches(".tmpl").to_string();
        let target = dest.join(&rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        let body = text
            .replace("{{name}}", name)
            .replace("{{crate}}", &crate_ident);
        std::fs::write(&target, body)
            .map_err(|e| format!("cannot write {}: {e}", target.display()))?;
        written.push(PathBuf::from(rel));
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(valid_name("my-app"));
        assert!(valid_name("notes2"));
        assert!(!valid_name("My App"));
        assert!(!valid_name("1app"));
        assert!(!valid_name(""));
    }
}
