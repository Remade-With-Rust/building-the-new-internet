+++
name = "remade-ffmpeg"
title = "Decode, encode, transcode, mux and probe audio and video in Rust, with no FFmpeg C libraries (the library is named `rff` in code)."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.9.7"
checked = "2026-11-28"
replaces = ["ffmpeg-next", "ffmpeg-sys-next", "ffmpeg-the-third", "rsmpeg", "gstreamer"]
alternative = "`ffmpeg-next` binds the real FFmpeg C libraries and covers far more codecs and filters. remade-ffmpeg covers a subset, written in Rust; check its codec table before you switch."
caveat = "Add it with `cargo add remade-ffmpeg`, never `cargo add rff` (a stranger's crate). The AV1/AVIF paths enable hand-written assembly by default, which needs `nasm` to build; turn that feature off for a build with no non-Rust toolchain (slower AV1, same output)."
+++

Code says `use rff::...`. The facade re-exports the core, codec and format crates and builds a wired `Engine`; the whole `rff-codec-*` / `rff-format-*` family is published and releases as one set. Take a single codec crate when you only need one format.
