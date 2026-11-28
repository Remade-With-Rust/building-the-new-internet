+++
id = "publishes"
code = "NI104"
title = "A library packages cleanly"
severity = "error"
kind = "manual"
playbook = ["G9"]
fix = "Run `cargo publish --dry-run` (and `cargo package` without --allow-dirty) and fix what it reports."
command = "cargo publish --dry-run"
+++

A library that cannot be packaged cannot be used by anyone else. Packaging without `--allow-dirty` also catches source files that exist on your machine but were never committed.
