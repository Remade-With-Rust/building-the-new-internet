+++
id = "lockfile-committed"
code = "NI014"
title = "Cargo.lock exists and is committed"
severity = "error"
kind = "mechanical"
playbook = ["stack"]
fix = "Run `cargo generate-lockfile`, commit Cargo.lock, and remove it from .gitignore."
+++

The lockfile is the record of exactly which version of every crate you built and tested. Without it, the same source builds differently next week. For a project with a binary it is required; for a library-only workspace it is a warning.
