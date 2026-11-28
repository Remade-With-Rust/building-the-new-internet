+++
name = "rusty_raster"
title = "A 2D rasteriser with a tiny-skia-shaped API: anti-aliased fill and stroke, dashes, gradients, patterns, masks, blend modes."
category = "Images, documents and graphics"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.7"
checked = "2026-11-28"
replaces = ["tiny-skia", "raqote"]
alternative = "`tiny-skia` is faster today and widely used."

[[measured]]
claim = "tiny-skia takes a median 0.582x this crate's time over a 645-scene corpus (tiny-skia is faster; it uses SSE2 intrinsics)."
method = "Both in one process, pinned, ABBA rounds, 20 rounds x 6 repetitions, null arm 1.014."
source = "README of rusty_raster 0.1.7 on crates.io, read 2026-11-28"
+++
