+++
id = "house-json"
code = "NI007"
title = "JSON goes through the house serde_json fork, across the whole build"
severity = "warning"
kind = "mechanical"
playbook = ["G5"]
fix = "Add `[patch.crates-io] serde_json = { git = \"https://github.com/Remade-With-Rust/rusty_json_turbo\", tag = \"<newest v1.0.x tag>\" }` to the workspace root, run `cargo update -p serde_json`, and confirm with `cargo tree -i serde_json`."

[data]
fork = "github.com/remade-with-rust/rusty_json_turbo"
+++

rusty_json_turbo is serde_json with the same API and the same output bytes, gated against upstream on every commit, and faster. It must reach every crate in the build, not only your own calls, so it is installed as one `[patch]` table in the workspace root.

Two traps the check catches: renaming the dependency (`serde_json = { package = "rusty_json_turbo" }`) converts only your calls and leaves every other crate on upstream as a different type; and a stale lockfile makes Cargo ignore the patch with only a warning. The check reads the resolved graph, so it reports what the build really uses. It is a warning so it never blocks a first project; `newinternet check --strict` (and the CI action's strict mode) treats it as a failure, which is what a shipping app should aim for.
