+++
name = "rusty_h265"
title = "HEVC / H.265 decode, written from the ITU-T specification, no C or FFI."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_h265"
version_checked = "0.7.4"
checked = "2026-11-28"
replaces = ["libde265-sys"]
alternative = "FFmpeg's HEVC decoder is faster on most content today, and the README says so."
caveat = "Decode only."

[[measured]]
claim = "On its benchmark clips it runs at 0.82-0.86x FFmpeg's speed overall; weighted-prediction streams run 1.37x faster than FFmpeg, and deblocking-heavy and 10-bit content is at parity."
method = "Paired runs (15-21 pairs) with an FFmpeg-against-itself null arm of 0.95x."
source = "README of rusty_h265 0.7.4 on crates.io, read 2026-11-28"
+++
