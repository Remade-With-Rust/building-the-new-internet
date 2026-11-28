+++
name = "rusty_icc"
title = "ICC colour management: v2/v4 profiles, matrix-shaper and LUT transforms, four intents, black-point compensation, soft-proofing."
category = "Images, documents and graphics"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.7"
checked = "2026-11-28"
replaces = ["lcms2", "lcms2-sys", "qcms"]
alternative = "lcms2 (C) is the reference and is faster for 8-bit matrix-shaper work; `qcms` is Firefox's smaller Rust CMS."

[[measured]]
claim = "1.15x faster than lcms2 on 16-bit matrix-shaper transforms; lcms2 is faster in four cases, including 8-bit matrix-shaper by 2.6x."
method = "Paired runs (20/21) against lcms2 at matched flags."
source = "README of rusty_icc 0.1.7 on crates.io, read 2026-11-28"
+++
