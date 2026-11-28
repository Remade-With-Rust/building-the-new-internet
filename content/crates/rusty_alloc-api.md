+++
name = "rusty_alloc-api"
title = "rusty_alloc as your program's allocator: a pure-Rust remake of mimalloc v2.4.5; a double free aborts instead of corrupting memory."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_alloc"
version_checked = "2.6.0"
checked = "2026-11-28"
replaces = ["mimalloc", "libmimalloc-sys", "tikv-jemallocator", "jemallocator", "jemalloc-sys", "snmalloc-rs", "dlmalloc"]
alternative = "mimalloc and jemalloc (C) are the established fast allocators; the published evidence here is parity, not a speed win."
caveat = "Declare it once, in the binary, never in a library. Releases below 0.4.0 are unsound; `newinternet check` enforces the floor."

[[measured]]
claim = "Total instructions retired on real programs at parity with mimalloc (lua 0.96x, perl 0.99x, sqlite 0.995x) and below jemalloc (lua 0.83x, perl 0.89x, sqlite 0.98x)."
method = "Instruction counts on real programs."
source = "README of rusty_alloc-api 2.6.0 on crates.io, read 2026-11-28"
+++

`rusty_alloc` is the core; `rusty_alloc-api` is the safe surface you add. `rusty_alloc_default` is a ready-made seam crate that installs it for you. The `secure` feature adds guard pages and encrypted free lists (about 4-7% more instructions, per the project).
