+++
id = "current-versions"
code = "NI102"
title = "House crates are current"
severity = "error"
kind = "manual"
playbook = ["G7"]
fix = "Run `cargo update` and re-test; take a new major with `cargo add <crate>`."
command = "cargo update --dry-run"
+++

No house crate a major version (or a 0.x minor) behind its latest release. This needs the network and your judgement about breaking changes, so a person runs it.
