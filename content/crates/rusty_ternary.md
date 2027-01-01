+++
name = "rusty_ternary"
title = "The ternary (BitNet b1.58) weight format: quantising, 2-bit packing, a strict GGUF reader and reference kernels."
category = "AI: speech, vision, OCR"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_ternary"
version_checked = "0.1.1"
checked = "2027-01-01"
replaces = []
caveat = "The format, not an engine: its kernels are scalar on purpose, as the definition faster ones are checked against. To run a model use `ffai-minerva`. Needs Rust 1.95."

[[measured]]
claim = "Unpacking and repacking Microsoft's published bitnet-b1.58-2B-4T GGUF reproduces its bytes."
method = "Round trip of the published file, as its README states."
source = "README of rusty_ternary 0.1.1 on crates.io, read 2027-01-01"
+++

Four modules: `quant` (weights to -1, 0 or +1 with one scale per tensor, and 8-bit activations), `i2s` (the 2-bit packing in bitnet.cpp's files), `gguf` (a strict reader) and `kernel` (the integer products). No dependencies and no `unsafe`. MIT OR Apache-2.0.
