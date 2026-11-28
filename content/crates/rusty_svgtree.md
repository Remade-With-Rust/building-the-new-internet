+++
name = "rusty_svgtree"
title = "SVG parse and render: a usvg-style render tree with CSS, gradients, masks, filters and text through a font provider."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.2.1"
checked = "2026-11-28"
replaces = ["usvg", "resvg"]
alternative = "`resvg`/`usvg` are the established, very complete SVG renderer this mirrors."

[[measured]]
claim = "Output byte-identical to its 0.1.0 on 1,255 real SVGs and all 1,695 files of the resvg v0.45.1 test suite; speed against resvg 0.48.1 is reported per workload (about parity on UI icons)."
method = "Instruction-count pass, then timing against resvg per workload."
source = "README of rusty_svgtree 0.2.1 on crates.io, read 2026-11-28"
+++
