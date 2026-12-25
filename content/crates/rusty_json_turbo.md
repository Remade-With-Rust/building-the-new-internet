+++
name = "rusty_json_turbo"
title = "serde_json, forked and made faster: the same API, the same output bytes, the same errors, gated byte-identical against upstream on every commit."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_json_turbo"
version_checked = "0.3.3"
checked = "2026-11-28"
replaces = ["serde_json", "simd-json", "sonic-rs"]
alternative = "`serde_json` itself is the established crate; `simd-json` and `sonic-rs` are faster parsers with different APIs."
caveat = "Install it as a `[patch.crates-io]` table pointing at one of the fork's own release tags, `rusty_json_turbo-v<x.y.z>`, never as a renamed dependency and never at one of its `v1.0.<n>` tags, which mirror upstream serde_json and hold no shim; then run `cargo update -p serde_json` and check that `cargo tree -i serde_json` names that tag and `Cargo.lock` has a `rusty_json_turbo` package. `newinternet check` verifies all of this."

[[measured]]
claim = "1.21-1.23x on string-heavy stringify, 1.21x on key-heavy struct parse, 1.26x on typed streams over a reader, 1.89x on RawValue over a reader; parity to about 1.05x elsewhere."
method = "Each net of the ~19% instantiation bias of comparing two builds of the same crate."
source = "README of rusty_json_turbo 0.3.3 on crates.io, read 2026-11-28"
+++
