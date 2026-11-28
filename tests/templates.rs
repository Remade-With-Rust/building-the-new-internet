//! Every template passes `newinternet check` the moment it is created.
//!
//! `newinternet new` runs `cargo generate-lockfile`, which needs the crates.io
//! index for rusty_alloc-api. Offline, the lockfile gate is the one allowed
//! failure. `cargo test` inside each template is `#[ignore]`d because it builds
//! a project from scratch; run it with `cargo test -- --ignored`.

use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

fn make(template: &str, name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("templates");
    std::fs::create_dir_all(&base).unwrap();
    let dest = base.join(name);
    let _ = std::fs::remove_dir_all(&dest);
    let out = Command::new(env!("CARGO_BIN_EXE_newinternet"))
        .current_dir(&base)
        .args(["new", template, name])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    dest
}

fn check(dir: &PathBuf) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_newinternet"))
        .args(["check", "--json"])
        .arg(dir)
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).unwrap()
}

fn assert_clean(dir: &PathBuf) {
    let locked = dir.join("Cargo.lock").is_file();
    let v = check(dir);
    for r in v["results"].as_array().unwrap() {
        let s = r["status"].as_str().unwrap();
        if !locked && r["id"] == "lockfile-committed" {
            continue;
        }
        assert!(
            s == "pass" || s == "skip",
            "{}: {} was {s}: {}",
            dir.display(),
            r["id"],
            r["message"]
        );
    }
}

#[test]
fn the_cli_template_passes_every_gate() {
    let dir = make("cli", "tpl-cli");
    for f in [
        "Cargo.toml",
        "crates/core/src/lib.rs",
        "crates/cli/src/main.rs",
        "README.md",
        ".gitignore",
        "LICENSE-MIT",
        "LICENSE-APACHE",
    ] {
        assert!(dir.join(f).is_file(), "{f} missing");
    }
    let main = std::fs::read_to_string(dir.join("crates/cli/src/main.rs")).unwrap();
    assert!(
        main.contains("tpl_cli_core::summarize"),
        "placeholders were filled in"
    );
    assert!(!main.contains("{{"), "no placeholder left");
    assert_clean(&dir);
}

#[test]
fn the_service_template_passes_every_gate() {
    let dir = make("service", "tpl-service");
    assert!(dir.join("crates/server/tests/http.rs").is_file());
    assert_clean(&dir);
}

#[test]
fn the_first_lesson_checks_a_fresh_cli_app() {
    let dir = make("cli", "tpl-lesson");
    if !dir.join("Cargo.lock").is_file() {
        return; // offline: covered by the gate test above
    }
    let out = Command::new(env!("CARGO_BIN_EXE_newinternet"))
        .args(["learn", "check", "first-app-01"])
        .arg(&dir)
        .arg("--no-tests")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
#[ignore = "builds each template from scratch"]
fn the_templates_build_and_their_tests_pass() {
    for (t, n) in [("cli", "tpl-build-cli"), ("service", "tpl-build-service")] {
        let dir = make(t, n);
        let ok = Command::new(env!("CARGO"))
            .current_dir(&dir)
            .args(["test", "--quiet"])
            .status()
            .unwrap()
            .success();
        assert!(ok, "cargo test failed in the {t} template");
    }
}
