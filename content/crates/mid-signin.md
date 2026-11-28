+++
name = "mid-signin"
title = "A drop-in website sign-in kit around mid-verify: single-use nonces, first-sight anchoring, rollback detection, and ready-made axum routes."
category = "Identity and sign-in"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/mid"
version_checked = "0.2.1"
checked = "2026-11-28"
replaces = []
caveat = "Young (0.2). Pulls axum and the mid-verify dependency tree, including the C-built ring noted on mid-verify."
+++

Use it when your server is axum and you want the stateful parts of sign-in done for you. If you want to own those parts, use `mid-verify` directly; the lesson does that, so you can see each step.
