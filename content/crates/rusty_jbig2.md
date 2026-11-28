+++
name = "rusty_jbig2"
title = "JBIG2 decode (the PDF JBIG2Decode filter): generic, refinement, text and halftone regions; arithmetic, Huffman and MMR."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.1"
checked = "2026-11-28"
replaces = ["jbig2dec"]
caveat = "Decode only; colour extensions return `Unsupported`."

[[measured]]
claim = "111/111 SerenityOS suite files, 158/158 of hayro-jbig2's valid streams, 9/9 jbig2enc pages against jbig2dec, and 2400/2400 random images from a specification-written encoder decode exactly."
method = "Reference-image comparison per suite."
source = "README of rusty_jbig2 0.1.1 on crates.io, read 2026-11-28"
+++
