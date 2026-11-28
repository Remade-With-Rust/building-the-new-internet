+++
name = "rusty_vp9"
title = "VP9 decode (bit-exact on all 315 libvpx conformance vectors) and encode."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.3.0"
checked = "2026-11-28"
replaces = ["vpx", "vpx-sys", "env-libvpx-sys"]
alternative = "libvpx (through `vpx-sys` bindings) is faster today; the README says this crate is currently slower than libvpx single-thread."
caveat = "Slower than libvpx single-threaded."

[[measured]]
claim = "Decoder bit-exact against all 315 official libvpx conformance vectors."
method = "Official conformance vectors."
source = "README of rusty_vp9 0.3.0 on crates.io, read 2026-11-28"
+++
