+++
name = "rusty_image"
title = "The small formats: BMP (including clipboard DIBs), TGA, Radiance HDR, ICO/CUR, PNM/PAM and QOI, decode and encode."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.3"
checked = "2026-11-28"
replaces = ["bmp", "qoi", "ico"]
alternative = "The `image` crate covers these formats in one dependency."

[[measured]]
claim = "Pixel-exact against the `image` crate; faster than every C engine it was measured against at BMP decode, RLE32 TGA decode, 16-bit PNM decode, and BMP, TGA and PPM encode."
method = "The README's per-format speed tables."
source = "README of rusty_image 0.1.3 on crates.io, read 2026-11-28"
+++
