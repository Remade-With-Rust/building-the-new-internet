+++
name = "mid-signin"
title = "A drop-in website sign-in kit around mid-verify: single-use nonces, first-sight anchoring, rollback detection, and ready-made axum routes."
category = "Identity and sign-in"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/mid"
version_checked = "0.3.0"
checked = "2026-12-24"
replaces = []
caveat = "Young (0.3). Nothing optional is on by default: the axum routes are the `routes` feature, the redb store `redb-store`, and registry proof fetching `registry-proofs` (reqwest with no TLS feature of its own). Since 0.3.0 the mid-verify tree it pulls no longer brings ring."
+++

Use it when your server is axum and you want the stateful parts of sign-in done for you. If you want to own those parts, use `mid-verify` directly; the lesson does that, so you can see each step.
