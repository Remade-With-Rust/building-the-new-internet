+++
name = "rusty_zstd"
title = "Zstandard compression (RFC 8878), levels -7 to 22, dictionaries, seekable frames, multi-threading, with no dependencies."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_zstd"
version_checked = "0.5.1"
checked = "2026-11-28"
replaces = ["zstd", "zstd-sys", "zstd-safe", "ruzstd", "lz4-sys"]
alternative = "The `zstd` crate binds facebook's C library and is faster, especially at decode. `ruzstd` is an established pure-Rust decoder."
caveat = "Compress before you encrypt, and keep attacker-influenced data in a different frame from secrets."

[[measured]]
claim = "Codec-only encode at 0.89-1.30x C zstd's speed at level 1 and 0.75-0.94x at level 3; decode at 0.42-0.86x of C's on large inputs (slower); output 1.76% larger than C at level 3 on the full corpus."
method = "In-process, no checksum or I/O, against `zstd -b -T1` on six silesia files; sizes over the full 355 MB corpus (measured for 0.4.0)."
source = "README of rusty_zstd 0.5.1 on crates.io, read 2026-11-28"
+++
