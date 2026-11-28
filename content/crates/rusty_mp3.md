+++
name = "rusty_mp3"
title = "MP3 decode (bit-exact against FFmpeg; MP1/MP2 too) and encode, in pure Rust. 1.x after a hardening audit."
category = "Media: audio and video"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "1.2.2"
checked = "2026-11-28"
replaces = ["minimp3", "mp3lame-sys", "lame"]
alternative = "`symphonia` is the established pure-Rust decoder if you only need to read MP3. LAME is the reference encoder; compare encoder output on your material."

[[measured]]
claim = "On one x86-64 core, decode runs at about 800x real time and encode at about 120x; the decoder is 1.24x faster than FFmpeg's."
method = "One core; see the README's method section."
source = "README of rusty_mp3 1.2.2 on crates.io, read 2026-11-28"
+++
