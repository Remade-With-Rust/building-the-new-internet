+++
name = "rusty_webp"
title = "WebP decode and encode, a performance and feature fork of image-webp."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.2.3"
checked = "2026-11-28"
replaces = ["image-webp", "webp", "libwebp-sys"]
alternative = "`image-webp` is the established pure-Rust crate this forks; libwebp is the reference and makes smaller lossless files."

[[measured]]
claim = "Lossy decode 1.24-1.29x and lossless decode about 2.15x faster than FFmpeg at 8K, bit-exact; lossless encode 1.6-2.8x faster than libwebp's default effort (m4), with files 4-13% larger on photos."
method = "Pinned single core, child CPU time, ABBA pairs N=21-31, null-arm floor 5% or less (measured on 0.1)."
source = "README of rusty_webp 0.2.3 on crates.io, read 2026-11-28"
+++
