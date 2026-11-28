+++
name = "rusty_aac"
title = "AAC decode (LC, Main, LTP, HE-AAC v1/v2, ER LD/ELD) and encode, in pure Rust."
category = "Media: audio and video"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "2.3.0"
checked = "2026-11-28"
replaces = ["fdk-aac", "fdk-aac-sys"]
alternative = "`symphonia` decodes AAC-LC in pure Rust and is widely used. For encode quality, compare with FFmpeg's encoder at your bitrate and channel layout."
caveat = "Encoder quality against FFmpeg depends on bitrate and channel layout; read the README's quality table for your case."

[[measured]]
claim = "The encoder runs 3-8x faster than FFmpeg's."
method = "Best of 5 interleaved runs, measured at 0.5.0 (later releases are faster)."
source = "README of rusty_aac 2.3.0 on crates.io, read 2026-11-28"
+++
