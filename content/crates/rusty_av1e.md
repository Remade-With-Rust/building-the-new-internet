+++
name = "rusty_av1e"
title = "AV1 encode: a performance fork of rav1e with a no-assembly build path; default output byte-identical to stock rav1e."
category = "Media: audio and video"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty-av1-toolkit"
version_checked = "0.8.2"
checked = "2026-11-28"
replaces = ["rav1e"]
alternative = "`rav1e` upstream is the established Rust AV1 encoder; SVT-AV1 (C) is much faster at its speed presets."

[[measured]]
claim = "Default encode byte-identical to stock rav1e and 1.08-1.18x faster than rav1e 0.8.0 single-threaded (paired medians 1.12-1.16x)."
method = "Paired single-thread runs after an instruction-count campaign (status 2026-11-09, 0.8.1)."
source = "README of rusty_av1e 0.8.2 on crates.io, read 2026-11-28"
+++
