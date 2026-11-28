+++
name = "rusty-opus"
title = "Opus encode and decode (RFC 6716): SILK, CELT and hybrid, SIMD-accelerated, no dependencies."
category = "Media: audio and video"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty-opus"
version_checked = "1.2.1"
checked = "2026-11-28"
replaces = ["opus", "audiopus", "audiopus_sys", "magnum-opus"]
alternative = "The `opus` crate binds libopus, the reference implementation."

[[measured]]
claim = "Bit-exact on all 12 official RFC 6716 / RFC 8251 decoder test vectors; libopus quality at up to 1.6x its single-thread encode speed."
method = "Official conformance vectors; single-thread encode timing per the README."
source = "README of rusty-opus 1.2.1 on crates.io, read 2026-11-28"
+++
