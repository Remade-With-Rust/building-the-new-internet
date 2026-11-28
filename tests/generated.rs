//! Write once, generate the rest: every generated file must match what
//! `content/` and `templates/` produce. `UPDATE_GENERATED=1 cargo test` rewrites them.

use std::path::Path;

#[test]
fn generated_files_are_up_to_date() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let write = std::env::var_os("UPDATE_GENERATED").is_some();
    let drift = newinternet::generate::sync(root, write);
    if write {
        return;
    }
    assert!(
        drift.is_empty(),
        "generated files are out of date: {drift:?}\nrun `UPDATE_GENERATED=1 cargo test` and commit the result"
    );
}
