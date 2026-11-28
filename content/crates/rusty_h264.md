+++
name = "rusty_h264"
title = "H.264 encode and decode (x264 remade), aimed at embedded use: the decoder is bit-exact against Cisco openh264."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_h264"
version_checked = "0.17.4"
checked = "2026-11-28"
replaces = ["openh264", "openh264-sys2", "x264", "x264-sys"]
alternative = "The `openh264` crate binds Cisco's library and covers Constrained Baseline well."
caveat = "High profile is partly covered (CAVLC); check the README's feature list against your streams."

[[measured]]
claim = "Decoder bit-exact against Cisco's h264dec over openh264's conformance corpus (Baseline, B-slices, most of High profile with CAVLC); encoder output decodes bit-exact in FFmpeg."
method = "Conformance corpus comparison."
source = "README of rusty_h264 0.17.4 on crates.io, read 2026-11-28"
+++
