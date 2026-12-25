+++
name = "remade-ffmpeg"
title = "Decode, encode, transcode, mux and probe audio and video in Rust, with no FFmpeg C libraries (the library is named `rff` in code)."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.9.15"
checked = "2026-12-24"
replaces = ["ffmpeg-next", "ffmpeg-sys-next", "ffmpeg-the-third", "rsmpeg", "gstreamer"]
alternative = "`ffmpeg-next` binds the real FFmpeg C libraries and covers far more codecs and filters. remade-ffmpeg covers a subset, written in Rust; check its codec table before you switch."
caveat = "Add it with `cargo add remade-ffmpeg`, never `cargo add rff` (a stranger's crate). The AV1/AVIF paths enable hand-written assembly by default (feature `av1-asm`), which needs `nasm` to build; turn that feature off for a build with no non-Rust toolchain (slower AV1, same output). `h264-asm`, also on by default, turns on rusty_h264's assembly. Pre-1.0 and not yet independently audited: APIs and codec coverage still move."
+++

Code says `use rff::...`. The facade re-exports the core, codec and format crates and builds a wired `Engine`; the whole `rff-codec-*` / `rff-format-*` family is published, mostly released as one set (a few codec crates, such as `rff-codec-h264`, carry their own version numbers). Take a single codec crate when you only need one format.

The support crates released with the set: `rff-core` (frames, packets, formats, errors), `rff-io` (files, HTTP(S), UDP and RTP input; the `https` feature), `rff-filter` (scale, crop), `rff-resample` (sample-rate conversion), `rff-subtitle` (text-subtitle cue timing) and `rff-auth` (authentication with an mID verifier). Two more carry their own version numbers: `rff-targets` (what a file can be converted into) and `rff-server` (an HTTP API over the engine). The same repository publishes `rusty_exr`, `rusty_nvenc` and `rusty_nvpower` under their own names.
