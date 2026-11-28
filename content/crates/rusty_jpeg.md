+++
name = "rusty_jpeg"
title = "JPEG/MJPEG decode and encode: baseline and progressive, AVX2/NEON kernels, no_std + alloc for ESP32-class chips."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_jpeg"
version_checked = "0.5.0"
checked = "2026-11-28"
replaces = ["jpeg-decoder", "zune-jpeg", "mozjpeg", "mozjpeg-sys", "turbojpeg"]
alternative = "`zune-jpeg` is the established fast pure-Rust decoder (used by `image`); libjpeg-turbo (C) is the usual reference."

[[measured]]
claim = "Decode 1.17-1.42x faster than zune-jpeg 0.5.15 at 3840x2400 (1.41-1.42x on progressive)."
method = "Minimum ms per decode, measured independently by a downstream team."
source = "README of rusty_jpeg 0.5.0 on crates.io, read 2026-11-28"
+++
