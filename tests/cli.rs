//! `newinternet` against fixture projects: one that passes, and one per
//! failing gate. Fixtures are written into a temporary folder by the tests,
//! with local stub crates standing in for registry crates, so the dependency
//! graph resolves offline.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn tmp() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

fn slash(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

/// Stub crates, shared by every fixture, outside any fixture's folder so they
/// are path dependencies rather than workspace members.
fn vendor() -> PathBuf {
    static ONCE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ONCE.get_or_init(write_vendor).clone()
}

fn write_vendor() -> PathBuf {
    let v = tmp().join("vendor");
    let stub = |name: &str, version: &str, extra: &str| {
        let dir = v.join(name);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\n\n[workspace]\n{extra}"),
        )
        .unwrap();
        std::fs::write(dir.join("src/lib.rs"), "").unwrap();
    };
    stub("rusty_alloc-api", "2.0.0", "");
    stub("foo-sys", "0.1.0", "");
    stub("cc", "1.0.0", "");
    stub("serde_json", "1.0.200", "");
    stub(
        "spacedb-sdk",
        "0.7.0",
        "\n[features]\ndefault = [\"rusty-alloc\"]\nrusty-alloc = []\n",
    );
    let cc = slash(&v.join("cc"));
    stub(
        "blake3",
        "1.8.0",
        &format!("\n[features]\npure = []\n\n[build-dependencies]\ncc = {{ path = \"{cc}\" }}\n"),
    );
    v
}

fn dep(name: &str) -> String {
    format!("{{ path = \"{}\" }}", slash(&vendor().join(name)))
}

const MAIN_OK: &str = "#[global_allocator]\nstatic GLOBAL_ALLOC: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;\n\nfn main() {}\n";

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    /// A project that passes every gate; tests then break one thing.
    fn passing(name: &str) -> Fixture {
        let dir = tmp().join("fixtures").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let f = Fixture { dir };
        f.manifest("");
        f.write("src/main.rs", MAIN_OK);
        f.write("LICENSE-MIT", "MIT\n");
        f.write("LICENSE-APACHE", "Apache-2.0\n");
        f.lock();
        f
    }

    fn manifest(&self, deps: &str) {
        self.write(
            "Cargo.toml",
            &format!(
                "[workspace]\n\n[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"MIT OR Apache-2.0\"\n\n[dependencies]\nrusty_alloc-api = {}\n{deps}\n[lints.rust]\nunsafe_code = \"forbid\"\n",
                dep("rusty_alloc-api")
            ),
        );
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn lock(&self) {
        let ok = Command::new(env!("CARGO"))
            .current_dir(&self.dir)
            .args(["generate-lockfile", "--offline", "--quiet"])
            .status()
            .unwrap()
            .success();
        assert!(ok, "generate-lockfile failed in {}", self.dir.display());
    }

    fn run(&self, args: &[&str]) -> (i32, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_newinternet"))
            .args(args)
            .arg(&self.dir)
            .output()
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned()
                + &String::from_utf8_lossy(&out.stderr),
        )
    }

    fn json(&self, extra: &[&str]) -> (i32, Value) {
        let mut args = vec!["check", "--json"];
        args.extend_from_slice(extra);
        let (code, text) = self.run(&args);
        let v: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
        (code, v)
    }
}

fn status(v: &Value, id: &str) -> String {
    v["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == id)
        .map(|r| r["status"].as_str().unwrap().to_string())
        .unwrap_or_else(|| panic!("no result for {id}"))
}

fn assert_fails(f: &Fixture, id: &str, extra: &[&str]) -> Value {
    let (code, v) = f.json(extra);
    assert_eq!(status(&v, id), "fail", "{id} should fail: {v:#}");
    assert_eq!(code, 1, "a failing gate exits 1");
    v
}

#[test]
fn a_clean_project_passes_every_gate() {
    let f = Fixture::passing("clean");
    let (code, v) = f.json(&[]);
    assert_eq!(code, 0, "{v:#}");
    assert_eq!(v["schema"], "newinternet/check@1");
    assert_eq!(v["graph"], true);
    for r in v["results"].as_array().unwrap() {
        let s = r["status"].as_str().unwrap();
        assert!(
            s == "pass" || s == "skip",
            "{} was {s}: {}",
            r["id"],
            r["message"]
        );
    }
    assert!(!v["manual"].as_array().unwrap().is_empty());
    assert!(!f.dir.join("target").exists() || f.dir.join("Cargo.lock").exists());
}

#[test]
fn human_output_has_one_line_fixes() {
    let f = Fixture::passing("human");
    f.write("src/main.rs", "fn main() {}\n");
    let (code, text) = f.run(&["check"]);
    assert_eq!(code, 1);
    assert!(text.contains("FAIL  allocator-in-binary"), "{text}");
    assert!(text.contains("fix: "), "{text}");
    assert!(text.contains("Check these yourself"), "{text}");
}

#[test]
fn a_sys_crate_fails_no_c() {
    let f = Fixture::passing("no-c-sys");
    f.manifest(&format!("foo-sys = {}\n", dep("foo-sys")));
    let v = assert_fails(&f, "no-c-toolchain", &[]);
    let msg = v["results"][0]["message"].as_str().unwrap();
    assert!(
        msg.contains("foo-sys") && msg.contains("app -> foo-sys"),
        "{msg}"
    );
}

#[test]
fn a_build_dependency_on_cc_fails_no_c() {
    let f = Fixture::passing("no-c-cc");
    f.write(
        "Cargo.toml",
        &std::fs::read_to_string(f.dir.join("Cargo.toml"))
            .unwrap()
            .replace(
                "[lints.rust]",
                &format!("[build-dependencies]\ncc = {}\n\n[lints.rust]", dep("cc")),
            ),
    );
    assert_fails(&f, "no-c-toolchain", &[]);
}

#[test]
fn blake3_counts_only_without_its_pure_feature() {
    let f = Fixture::passing("blake3");
    f.manifest(&format!("blake3 = {}\n", dep("blake3")));
    let v = assert_fails(&f, "no-c-toolchain", &[]);
    assert!(v.to_string().contains("cargo add blake3 -F pure"), "{v:#}");

    let path = slash(&vendor().join("blake3"));
    f.manifest(&format!(
        "blake3 = {{ path = \"{path}\", features = [\"pure\"] }}\n"
    ));
    let (_, v) = f.json(&[]);
    assert_eq!(status(&v, "no-c-toolchain"), "pass", "{v:#}");
}

#[test]
fn a_stated_exception_is_reported_not_failed() {
    let f = Fixture::passing("allow-c");
    f.manifest(&format!(
        "foo-sys = {}\n\n[package.metadata.newinternet]\nallow-c = {{ foo-sys = \"no pure-Rust replacement yet\" }}\n",
        dep("foo-sys")
    ));
    let (_, v) = f.json(&[]);
    assert_eq!(status(&v, "no-c-toolchain"), "pass", "{v:#}");
    assert!(v.to_string().contains("no pure-Rust replacement yet"));
}

#[test]
fn a_strangers_crate_name_fails() {
    let f = Fixture::passing("trap");
    f.manifest("rff = \"0.3\"\n");
    let v = assert_fails(&f, "name-traps", &["--no-graph"]);
    assert!(v.to_string().contains("remade-ffmpeg"));
}

#[test]
fn a_binary_without_an_allocator_fails() {
    let f = Fixture::passing("no-alloc");
    f.write("src/main.rs", "fn main() {}\n");
    assert_fails(&f, "allocator-in-binary", &[]);
}

#[test]
fn a_non_house_allocator_fails() {
    let f = Fixture::passing("system-alloc");
    f.write(
        "src/main.rs",
        "#[global_allocator]\nstatic A: std::alloc::System = std::alloc::System;\nfn main() {}\n",
    );
    assert_fails(&f, "allocator-in-binary", &[]);
}

#[test]
fn a_dependency_installed_allocator_counts_and_two_allocators_fail() {
    let f = Fixture::passing("installer");
    f.manifest(&format!("spacedb-sdk = {}\n", dep("spacedb-sdk")));
    // own declaration plus spacedb-sdk's default feature: two allocators
    assert_fails(&f, "allocator-in-binary", &[]);
    // no declaration: spacedb-sdk installs it, which is fine for a binary
    f.write("src/main.rs", "fn main() {}\n");
    let (_, v) = f.json(&[]);
    assert_eq!(status(&v, "allocator-in-binary"), "pass", "{v:#}");
}

#[test]
fn an_allocator_in_a_library_fails() {
    let f = Fixture::passing("lib-alloc");
    f.write("src/lib.rs", MAIN_OK.replace("fn main() {}\n", "").as_str());
    f.write("src/main.rs", MAIN_OK);
    assert_fails(&f, "no-allocator-in-library", &[]);
}

#[test]
fn a_library_keeping_an_allocator_feature_fails() {
    let f = Fixture::passing("lib-installs");
    std::fs::remove_file(f.dir.join("src/main.rs")).unwrap();
    f.write("src/lib.rs", "pub fn op() {}\n");
    f.manifest(&format!("spacedb-sdk = {}\n", dep("spacedb-sdk")));
    let (_, v) = f.json(&[]);
    assert_eq!(status(&v, "library-installs-allocator"), "fail", "{v:#}");
    let path = slash(&vendor().join("spacedb-sdk"));
    f.manifest(&format!(
        "spacedb-sdk = {{ path = \"{path}\", default-features = false }}\n"
    ));
    let (_, v) = f.json(&[]);
    assert_eq!(status(&v, "library-installs-allocator"), "pass", "{v:#}");
}

#[test]
fn rusty_alloc_below_the_floor_fails() {
    let f = Fixture::passing("floor");
    f.write(
        "Cargo.toml",
        "[workspace]\n\n[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"MIT OR Apache-2.0\"\n\n[dependencies]\nrusty_alloc-api = \"0.3\"\n",
    );
    assert_fails(&f, "rusty-alloc-floor", &["--no-graph"]);
}

#[test]
fn upstream_serde_json_warns_and_strict_fails() {
    // A warning by default (a first lesson isn't blocked by a [patch] table);
    // `--strict` fails on any warning.
    let f = Fixture::passing("json");
    f.manifest(&format!(
        "serde_json = {}
",
        dep("serde_json")
    ));
    let (code, v) = f.json(&[]);
    assert_eq!(
        status(&v, "house-json"),
        "warn",
        "house-json should warn: {v:#}"
    );
    assert_eq!(code, 0, "a warning alone exits 0");
    let (code, v) = f.json(&["--strict"]);
    assert_eq!(status(&v, "house-json"), "warn", "{v:#}");
    assert_eq!(code, 1, "--strict fails on a warning");

    let g = Fixture::passing("json-renamed");
    g.manifest(
        "serde_json = { package = \"rusty_json_turbo\", version = \"0.3\" }
",
    );
    let (_, v) = g.json(&["--no-graph"]);
    assert_eq!(status(&v, "house-json"), "warn", "{v:#}");
    assert!(v.to_string().contains("renamed"), "{v:#}");
}

const FORK_GIT: &str = "https://github.com/Remade-With-Rust/rusty_json_turbo";

/// A fixture whose root patches serde_json to the fork with `pin` (for
/// example `tag = "v1.0.151"`), and whose hand-written lockfile resolved
/// serde_json from the fork at `lock_ref`, with or without the fork's own
/// package. Checked with `--no-graph`: a git source cannot resolve offline,
/// so the gate reads `Cargo.lock`.
fn json_patch_fixture(name: &str, pin: &str, lock_ref: &str, fork_package: bool) -> Fixture {
    let f = Fixture::passing(name);
    f.manifest("serde_json = \"1\"\n");
    let mut manifest = std::fs::read_to_string(f.dir.join("Cargo.toml")).unwrap();
    manifest.push_str("\n[patch.crates-io]\n");
    manifest.push_str(&format!("serde_json = {{ git = \"{FORK_GIT}\", {pin} }}\n"));
    f.write("Cargo.toml", &manifest);

    let source = format!("git+{FORK_GIT}?{lock_ref}#e70de917");
    let mut lock = String::from("version = 4\n");
    lock.push_str("\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\n");
    lock.push_str("dependencies = [\n \"rusty_alloc-api\",\n \"serde_json\",\n]\n");
    lock.push_str("\n[[package]]\nname = \"rusty_alloc-api\"\nversion = \"2.0.0\"\n");
    if fork_package {
        lock.push_str("\n[[package]]\nname = \"rusty_json_turbo\"\nversion = \"0.3.3\"\n");
        lock.push_str(&format!("source = \"{source}\"\n"));
    }
    lock.push_str("\n[[package]]\nname = \"serde_json\"\nversion = \"1.0.151\"\n");
    lock.push_str(&format!("source = \"{source}\"\n"));
    if fork_package {
        lock.push_str("dependencies = [\n \"rusty_json_turbo\",\n]\n");
    }
    f.write("Cargo.lock", &lock);
    f
}

#[test]
fn a_patch_at_a_mirrored_upstream_tag_warns_and_strict_fails() {
    // The fork's `v1.0.<n>` tags hold upstream serde_json: the source names
    // the fork, but no rusty_json_turbo package is built.
    let f = json_patch_fixture(
        "json-mirror-tag",
        "tag = \"v1.0.151\"",
        "tag=v1.0.151",
        false,
    );
    let (_, v) = f.json(&["--no-graph"]);
    assert_eq!(status(&v, "house-json"), "warn", "{v:#}");
    let text = v.to_string();
    assert!(
        text.contains("not one of the fork's release tags"),
        "the tag itself is reported: {v:#}"
    );
    assert!(
        text.contains("no `rusty_json_turbo` package"),
        "the lockfile without the fork's package is reported: {v:#}"
    );
    let (code, v) = f.json(&["--no-graph", "--strict"]);
    assert_eq!(status(&v, "house-json"), "warn", "{v:#}");
    assert_eq!(code, 1, "--strict fails on it");

    // A release tag whose lockfile lacks the fork's package (a stale or
    // hand-edited lock) is still caught by the lockfile half alone.
    let g = json_patch_fixture(
        "json-release-tag-no-package",
        "tag = \"rusty_json_turbo-v0.3.3\"",
        "tag=rusty_json_turbo-v0.3.3",
        false,
    );
    let (_, v) = g.json(&["--no-graph"]);
    assert_eq!(status(&v, "house-json"), "warn", "{v:#}");
    let text = v.to_string();
    assert!(text.contains("no `rusty_json_turbo` package"), "{v:#}");
    assert!(
        !text.contains("not one of the fork's release tags"),
        "{v:#}"
    );
}

#[test]
fn a_patch_at_the_forks_release_tag_passes() {
    let f = json_patch_fixture(
        "json-release-tag",
        "tag = \"rusty_json_turbo-v0.3.3\"",
        "tag=rusty_json_turbo-v0.3.3",
        true,
    );
    let (_, v) = f.json(&["--no-graph"]);
    assert_eq!(status(&v, "house-json"), "pass", "{v:#}");
    assert_eq!(status(&v, "git-deps-at-tag"), "pass", "{v:#}");
}

#[test]
fn a_patch_on_a_branch_warns_here_and_fails_git_deps_at_tag() {
    let f = json_patch_fixture("json-branch", "branch = \"master\"", "branch=master", true);
    let (_, v) = f.json(&["--no-graph"]);
    assert_eq!(status(&v, "house-json"), "warn", "{v:#}");
    assert!(v.to_string().contains("without a release tag"), "{v:#}");
    assert_eq!(status(&v, "git-deps-at-tag"), "fail", "{v:#}");
}

#[test]
fn a_database_client_or_connection_string_fails() {
    let f = Fixture::passing("db-crate");
    f.manifest("sqlx = \"0.8\"\n");
    assert_fails(&f, "no-database-client", &["--no-graph"]);

    let g = Fixture::passing("db-url");
    let url = format!("{}://{}@localhost/app", "postgres", "user");
    g.write(
        "src/main.rs",
        &format!("{MAIN_OK}\nconst DB: &str = \"{url}\";\n"),
    );
    let v = assert_fails(&g, "no-database-client", &[]);
    assert!(v.to_string().contains("src/main.rs"), "{v:#}");
}

#[test]
fn unsafe_without_a_safety_comment_fails() {
    let f = Fixture::passing("unsafe");
    let kw = "unsafe";
    f.write(
        "src/main.rs",
        &format!("{MAIN_OK}\nfn f(v: &[u8]) -> u8 {{ {kw} {{ *v.get_unchecked(0) }} }}\n"),
    );
    let v = assert_fails(&f, "unsafe-has-safety-comment", &[]);
    assert!(v.to_string().contains("src/main.rs"));

    f.write(
        "src/main.rs",
        &format!("{MAIN_OK}\nfn f(v: &[u8]) -> u8 {{\n    // SAFETY: callers pass a non-empty slice.\n    {kw} {{ *v.get_unchecked(0) }}\n}}\n"),
    );
    let (_, v) = f.json(&[]);
    assert_eq!(status(&v, "unsafe-has-safety-comment"), "pass", "{v:#}");
}

#[test]
fn exact_pins_and_upper_bounds_fail() {
    let f = Fixture::passing("pins");
    f.manifest("serde = \"=1.0.0\"\nrand = \"<0.9\"\n");
    assert_fails(&f, "version-policy", &["--no-graph"]);
}

#[test]
fn a_git_branch_dependency_fails() {
    let f = Fixture::passing("git-branch");
    f.manifest("foo = { git = \"https://example.invalid/foo\", branch = \"main\" }\n");
    assert_fails(&f, "git-deps-at-tag", &["--no-graph"]);
}

#[test]
fn a_missing_lockfile_fails_and_is_not_created() {
    let f = Fixture::passing("no-lock");
    std::fs::remove_file(f.dir.join("Cargo.lock")).unwrap();
    assert_fails(&f, "lockfile-committed", &[]);
    assert!(
        !f.dir.join("Cargo.lock").exists(),
        "the check must not leave a lockfile behind"
    );
}

#[test]
fn candle_out_of_lockstep_fails() {
    let f = Fixture::passing("candle");
    f.manifest("candle-core = \"0.9\"\ncandle-nn = \"0.10\"\n");
    assert_fails(&f, "candle-lockstep", &["--no-graph"]);
}

#[test]
fn mid_verify_without_a_rollback_check_fails() {
    let f = Fixture::passing("mid");
    f.manifest("mid-verify = \"0.2\"\n");
    let v = assert_fails(&f, "mid-verify-hygiene", &["--no-graph"]);
    assert!(v.to_string().contains("check_rollback"));
}

#[test]
fn warnings_pass_unless_strict() {
    let f = Fixture::passing("license");
    f.write(
        "Cargo.toml",
        &std::fs::read_to_string(f.dir.join("Cargo.toml"))
            .unwrap()
            .replace("license = \"MIT OR Apache-2.0\"", "license = \"MIT\""),
    );
    let (code, v) = f.json(&[]);
    assert_eq!(status(&v, "license"), "warn");
    assert_eq!(code, 0);
    let (code, _) = f.json(&["--strict"]);
    assert_eq!(code, 1);
}

#[test]
fn missing_unsafe_lints_warn() {
    let f = Fixture::passing("lints");
    f.write(
        "Cargo.toml",
        &std::fs::read_to_string(f.dir.join("Cargo.toml"))
            .unwrap()
            .replace("[lints.rust]\nunsafe_code = \"forbid\"\n", ""),
    );
    let (_, v) = f.json(&[]);
    assert_eq!(status(&v, "unsafe-lint-posture"), "warn");
}

#[test]
fn sarif_lists_failures_with_locations() {
    let f = Fixture::passing("sarif");
    f.write("src/main.rs", "fn main() {}\n");
    let (code, text) = f.run(&["check", "--sarif"]);
    assert_eq!(code, 1);
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["version"], "2.1.0");
    let results = v["runs"][0]["results"].as_array().unwrap();
    let r = results
        .iter()
        .find(|r| r["ruleId"] == "NI003")
        .expect("NI003 result");
    assert_eq!(r["level"], "error");
    assert_eq!(
        r["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        "src/main.rs"
    );
    assert!(
        v["runs"][0]["tool"]["driver"]["rules"]
            .as_array()
            .unwrap()
            .len()
            >= 18
    );
}

#[test]
fn only_runs_the_named_gates_and_rejects_unknown_ones() {
    let f = Fixture::passing("only");
    let (_, v) = f.json(&["--only", "license"]);
    assert_eq!(v["results"].as_array().unwrap().len(), 1);
    let (code, text) = f.run(&["check", "--only", "nope"]);
    assert_eq!(code, 2);
    assert!(text.contains("no gate called"));
}

#[test]
fn swap_suggests_house_crates_and_flags_traps() {
    let f = Fixture::passing("swap");
    f.manifest("zstd = \"0.13\"\nrff = \"0.3\"\n");
    let out = Command::new(env!("CARGO_BIN_EXE_newinternet"))
        .args(["swap", "--json"])
        .arg(&f.dir)
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["schema"], "newinternet/swap@1");
    let s = v["suggestions"].as_array().unwrap();
    assert!(
        s.iter()
            .any(|x| x["have"] == "zstd" && x["suggest"] == "rusty_zstd" && x["fit"] == "good"),
        "{v:#}"
    );
    assert!(
        v["traps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["have"] == "rff")
    );
}

#[test]
fn learn_lists_shows_and_refuses_coming_soon_checks() {
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_newinternet"))
            .args(args)
            .output()
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned()
                + &String::from_utf8_lossy(&out.stderr),
        )
    };
    let (code, text) = run(&["learn"]);
    assert_eq!(code, 0);
    for id in ["first-app-01", "sign-in-01", "sync-01", "sync-03"] {
        assert!(text.contains(id), "{text}");
    }
    assert!(text.contains("(coming soon)"));
    let (code, text) = run(&["learn", "show", "sync-01"]);
    assert_eq!(code, 0);
    assert!(text.contains("## Why this matters"));
    let (code, text) = run(&["learn", "check", "sync-03", "."]);
    assert_eq!(code, 2);
    assert!(text.contains("coming soon"));
}

#[test]
fn new_refuses_bad_names_and_non_empty_folders() {
    let dir = tmp().join("new-refusals");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("taken")).unwrap();
    std::fs::write(dir.join("taken/file.txt"), "x").unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_newinternet"))
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap()
    };
    assert_eq!(run(&["new", "cli", "Bad Name"]).status.code(), Some(2));
    assert_eq!(run(&["new", "cli", "taken"]).status.code(), Some(2));
    assert_eq!(run(&["new", "nope", "ok"]).status.code(), Some(2));
}
