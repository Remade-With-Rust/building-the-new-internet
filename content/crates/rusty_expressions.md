+++
name = "rusty_expressions"
title = "Regular expressions with Oniguruma's syntax (look-around, backreferences, named groups) in pure Rust; no_std + alloc, wasm32."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_expressions"
version_checked = "0.2.5"
checked = "2026-11-28"
replaces = ["onig", "onig_sys", "fancy-regex", "pcre2", "pcre2-sys"]
alternative = "The `regex` crate is the established, guaranteed-linear-time engine; use it unless you need look-around or backreferences. `fancy-regex` adds those on top of `regex`."

[[measured]]
claim = "About 3x faster than libonig on search, winning 23 of 23 benchmark cases (ours/onig = 0.32 overall); compile about 2x faster."
method = "The README's benchmark against libonig."
source = "README of rusty_expressions 0.2.5 on crates.io, read 2026-11-28"
+++
