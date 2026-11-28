+++
id = "house-zlib"
code = "NI008"
title = "Deflate goes through the house zlib fork"
severity = "warning"
kind = "mechanical"
playbook = ["stack"]
fix = "Use flate2 with `default-features = false, features = [\"zlib-rs\"]` and add `[patch.crates-io] zlib-rs = { git = \"https://github.com/Remade-With-Rust/rusty_zlib\", tag = \"<newest tag>\" }` to the workspace root."

[data]
fork = "github.com/remade-with-rust/rusty_zlib"
+++

Anything that inflates or deflates (PNG, PDF, zip, gzip) should use rusty_zlib, the house fork of zlib-rs. Under flate2 that is one `[patch]` line on the `zlib-rs` package. A patch to the name `rusty_zlib` is silently ignored, which is why the check reads the resolved graph.
