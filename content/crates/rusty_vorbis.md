+++
name = "rusty_vorbis"
title = "Vorbis encode (psychoacoustic floor fit, coupling, rate-distortion residue VQ) and a fast decoder."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.5"
checked = "2026-11-28"
replaces = ["vorbis", "vorbis-sys", "vorbis_rs", "lewton"]
alternative = "`lewton` is the established pure-Rust Vorbis decoder (this crate's encoder was built against it). libvorbis remains the reference encoder."
caveat = "Young (0.1). Packets decode in ffmpeg and lewton."

[[measured]]
claim = "About 5.3x faster than libvorbis wall-clock on stereo music, from frame-parallel encode on 24 cores; single-threaded it is about 1.4x behind libvorbis."
method = "Wall clock on stereo music; libvorbis is single-threaded per stream."
source = "README of rusty_vorbis 0.1.5 on crates.io, read 2026-11-28"
+++
