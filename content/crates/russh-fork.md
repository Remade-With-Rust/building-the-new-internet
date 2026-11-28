+++
name = "russh (fork)"
title = "The russh SSH client and server with a pure-Rust RustCrypto backend: no ring, no aws-lc, no C."
category = "Forks used by [patch]"
fit = "not-yet"
status = "git"
repository = "https://github.com/Remade-With-Rust/russh"
checked = "2026-11-28"
replaces = ["ssh2", "libssh2-sys"]
alternative = "Upstream `russh` is the established pure-Rust SSH library (its default crypto backends use C-built crates)."
caveat = "The work is on branch `rustcrypto-backend` and has no release tag; the playbook's git-at-a-tag rule cannot be met yet."
+++
