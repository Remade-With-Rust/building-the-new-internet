+++
name = "rusty_av2d"
title = "AV2 decode, byte-identical to the AVM reference decoder across a 69-clip conformance corpus."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_av2d"
version_checked = "0.3.1"
checked = "2026-11-28"
replaces = []
caveat = "AV2 is still being standardised; the reference is AOM's research decoder (AVM), so streams may change."

[[measured]]
claim = "Byte-identical to the AVM reference decoder across a 69-clip corpus."
method = "Decoded-output comparison per clip."
source = "README of rusty_av2d 0.3.1 on crates.io, read 2026-11-28"
+++
