+++
name = "rff-cli"
title = "`ffmpeg` and `ffprobe` command-line tools built on remade-ffmpeg (install with `cargo install rff-cli`)."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.4.26"
checked = "2026-11-28"
replaces = []
caveat = "The default build uses nasm for the AV1 assembly; `cargo install rff-cli --no-default-features` needs only Rust, and its AV1/AVIF encode is then about 3x slower and decode 1.5-3x slower, with byte-identical output (from its README)."
+++
