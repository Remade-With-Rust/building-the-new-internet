+++
name = "rusty_flac"
title = "FLAC encode and decode, lossless both ways, in pure Rust."
category = "Media: audio and video"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_flac"
version_checked = "0.5.2"
checked = "2026-11-28"
replaces = ["libflac-sys", "flac-bound", "claxon"]
alternative = "`claxon` is an established pure-Rust FLAC decoder; `symphonia` also decodes FLAC."

[[measured]]
claim = "Encodes 17% and decodes 23% faster than FFmpeg, with smaller files on every benchmarked content class; FFmpeg decodes its output bit-exact and it decodes FFmpeg's bit-exact."
method = "The README's benchmark across content classes."
source = "README of rusty_flac 0.5.2 on crates.io, read 2026-11-28"
+++
