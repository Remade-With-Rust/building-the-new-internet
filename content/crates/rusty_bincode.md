+++
name = "rusty_bincode"
title = "Compact binary encoding in bincode's format, for data between your own programs: derive macros or serde, no_std."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_bincode"
version_checked = "0.3.0"
checked = "2027-01-01"
replaces = ["bincode", "oxicode"]
alternative = "`postcard` is the usual choice on small chips and has a written format specification. For anything a browser or a third party reads, use JSON."
caveat = "A fork of oxicode, not a rewrite, and new: 0.3.0 is its first release. The format has no field names and no version, so changing a type breaks older readers. Through serde, a field left out by `skip_serializing_if` is an error, and `tag`, `untagged` and `flatten` cannot work. A few standard library types differ from bincode 2; its README lists them."

[[measured]]
claim = "Against bincode 1.3.3 through serde: 1.70x fewer instructions to encode and 1.78x fewer to decode. bincode 1.3.3 is ahead on decoding small float structs (by 17%) and one small message (by 10%)."
method = "Geometric mean over seven workloads, instructions of one call under callgrind, x86-64 Linux, default release profile, every program proven to read and write the same bytes. Lists of numbers and bytes lift the mean; ordinary structs gain less. Instructions, not time."
source = "README of rusty_bincode 0.3.0, read 2027-01-01"

[[measured]]
claim = "Against bincode 2.0.1 with derive macros: 2.19x fewer instructions to encode and 1.79x fewer to decode; bincode is 1% ahead on encoding one block of bytes."
method = "Same run, in the variable-width format that is bincode 2's default."
source = "README of rusty_bincode 0.3.0, read 2027-01-01"
+++

bincode is no longer developed; this crate keeps its format alive. `config::standard()` writes what bincode 2 writes by default, `config::legacy()` what bincode 1 writes, so data you already stored stays readable. `MIGRATION.md` in its repository has the steps from bincode 1, bincode 2 and oxicode.

Use it for frames between your own programs, caches and stored records, never for a public API. Put a version or tag byte in front of anything you store, and decode what somebody else wrote with a limit: `config::standard().with_limit::<N>()`. `encode_into_vec` writes behind what a buffer already holds, which saves a copy when you put a tag or a length in front.

Features: `serde`, `checksum` (CRC-32), `compression-lz4` and `compression-zstd`, `async-tokio`. Rust 1.81 or later, 1.85 for compression and tokio. Apache-2.0.
