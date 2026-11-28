+++
name = "rusty_alloc_default"
title = "A one-line seam that installs rusty_alloc as the global allocator; the default feature of the UI chrome crates."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_alloc_default"
version_checked = "0.1.6"
checked = "2026-11-28"
replaces = []
caveat = "Linking it installs an allocator: if your binary declares its own, turn off the `rusty-alloc` default feature of whatever pulls this in."
+++
