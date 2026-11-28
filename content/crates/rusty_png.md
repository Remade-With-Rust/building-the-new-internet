+++
name = "rusty_png"
title = "PNG decode and encode, a performance fork of image-png."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_png"
version_checked = "0.3.2"
checked = "2026-11-28"
replaces = ["png", "lodepng", "libpng-sys"]
alternative = "`png` (image-png) is the established pure-Rust crate this forks; it is what the `image` crate uses."

[[measured]]
claim = "Against FFmpeg: decode 2.55-2.89x faster per core (median 2.60x); multi-core encode 2.11-3.06x faster and 0.1-0.2% smaller; per core at matched filter and size, encode is 0.94-1.05x (parity)."
method = "CLIC validation photos, Derf frames and real graphics; per-core and wall-clock arms reported separately."
source = "README of rusty_png 0.3.2 on crates.io, read 2026-11-28"
+++
