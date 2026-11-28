+++
name = "rusty_erasure"
title = "Reed-Solomon erasure coding (Intel ISA-L remade): encode, update and recover shards, plus RAID-6 P+Q; SIMD up to GFNI, wasm-ready."
category = "Storage"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_erasure"
version_checked = "0.4.4"
checked = "2026-11-28"
replaces = ["reed-solomon-erasure", "reed-solomon-simd"]
alternative = "`reed-solomon-simd` is an established pure-Rust Reed-Solomon crate with a different API."
caveat = "If you are storing data, use SpaceDB's durability layer, which already places and repairs shards on top of this."

[[measured]]
claim = "Byte-identical to ISA-L; encode 1.09-1.64x and recovery 1.22-1.26x the speed of ISA-L's hand-written AVX2-GFNI assembly."
method = "Pinned, interleaved runs on the same machine, per corpus cell."
source = "README of rusty_erasure 0.4.4 on crates.io, read 2026-11-28"
+++
