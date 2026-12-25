+++
id = "house-json"
code = "NI007"
title = "JSON goes through the house serde_json fork, across the whole build"
severity = "warning"
kind = "mechanical"
playbook = ["G5"]
fix = "Add `[patch.crates-io] serde_json = { git = \"https://github.com/Remade-With-Rust/rusty_json_turbo\", tag = \"rusty_json_turbo-v<newest>\" }` to the workspace root (never a `v1.0.x` tag: those hold upstream serde_json), run `cargo update -p serde_json`, and confirm that `cargo tree -i serde_json` names that tag and `Cargo.lock` has a `rusty_json_turbo` package."

[data]
fork = "github.com/remade-with-rust/rusty_json_turbo"
# the fork's own release tags (the ones with the serde_json shim) start with this
release_tag_prefix = "rusty_json_turbo-v"
# the package a release tag's shim brings into the lockfile
package = "rusty_json_turbo"
+++

rusty_json_turbo is serde_json with the same API and the same output bytes, gated against upstream on every commit, and faster. It must reach every crate in the build, not only your own calls, so it is installed as one `[patch]` table in the workspace root.

Four traps the check catches. Renaming the dependency (`serde_json = { package = "rusty_json_turbo" }`) converts only your calls and leaves every other crate on upstream as a different type. A stale lockfile makes Cargo ignore the patch with only a warning. A patch that points at a local folder leaves serde_json off the fork in every other checkout. And the fork's repository also carries `v1.0.<n>` tags, which mirror upstream serde_json and hold no shim: a patch at one of them installs upstream from git while the source still names the fork, so the check warns when the patch's tag is not a `rusty_json_turbo-v<x.y.z>` tag, or when serde_json comes from the fork's git source and the build has no `rusty_json_turbo` package. The check reads the resolved graph (or `Cargo.lock` when the graph is unavailable), so it reports what the build really uses. It is a warning so it never blocks a first project; `newinternet check --strict` (and the CI action's strict mode) treats it as a failure, which is what a shipping app should aim for.
