+++
name = "rusty_jpx"
title = "JPEG 2000 decode: J2K codestreams and JP2/JPX files, including the PDF JPXDecode filter."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.1"
checked = "2026-11-28"
replaces = ["openjpeg-sys", "jpeg2k"]
alternative = "OpenJPEG (C) is the reference implementation."
caveat = "Decode only. Refuses HTJ2K and Part 2 extensions with an error."

[[measured]]
claim = "Reversible 5/3 output exact against OpenJPEG; one thread at 0.61-0.84 of OpenJPEG 2.5.4's decode time (faster)."
method = "In-process decode, one thread each, ratio of minima, 12 pairs per image."
source = "README of rusty_jpx 0.1.1 on crates.io, read 2026-11-28"
+++
