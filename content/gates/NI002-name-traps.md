+++
id = "name-traps"
code = "NI002"
title = "No crate whose crates.io name belongs to someone else"
severity = "error"
kind = "mechanical"
playbook = ["G1"]
fix = "Replace the dependency with the crate named above; `cargo add <the obvious name>` installs a stranger's crate."

[data]

[data.traps]
rff = "`remade-ffmpeg` (its library is still named `rff`); the CLIs are `rff-cli`"
mid = "`mid-verify` (and `mid-issuer` for the wallet side)"
spacedb = "`spacedb-sdk`"
deputy = "`deputy-cli`"
thoth = "thoth by git at a release tag (github.com/Remade-With-Rust/thoth)"
rusty_time = "`rusty_time-api`"
rusty_pdf = "`rusty_pdf_core`"
+++

Seven obvious names on crates.io belong to unrelated authors. `cargo add rff` gives you a fuzzy text selector, not the media toolkit, and the build succeeds, so nothing warns you. The check compares every registry dependency against that list.
