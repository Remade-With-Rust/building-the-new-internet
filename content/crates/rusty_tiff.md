+++
name = "rusty_tiff"
title = "TIFF and BigTIFF decode and encode: strips, tiles, LZW/Deflate/PackBits, CCITT G3/G4, JPEG-in-TIFF, floats, multipage."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.11"
checked = "2026-11-28"
replaces = ["tiff", "libtiff-sys"]
alternative = "`tiff` (image-tiff) is the established crate and what `image` uses."
caveat = "Takes a `Limits` (memory and work bounds) for untrusted input; use it."

[[measured]]
claim = "Decoded samples byte-identical to image-tiff 0.11.3 across its test corpus, and it reads files image-tiff cannot."
method = "`cargo test -p rusty_tiff --release` against image-tiff as a dev-only oracle."
source = "README of rusty_tiff 0.1.11 on crates.io, read 2026-11-28"
+++
