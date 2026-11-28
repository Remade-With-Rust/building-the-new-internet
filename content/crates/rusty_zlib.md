+++
name = "rusty_zlib"
title = "Deflate, zlib and gzip: the house fork of zlib-rs, output byte-identical to zlib-ng; flate2 users switch with one [patch] line."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_zlib"
version_checked = "0.1.3"
checked = "2026-11-28"
replaces = ["libz-sys", "libz-ng-sys", "miniz_oxide", "zlib-rs"]
alternative = "`zlib-rs` upstream and `miniz_oxide` (flate2's default) are the established pure-Rust choices."
caveat = "Under flate2, patch the `zlib-rs` package to the fork's git tag in your workspace root; a patch to the package name `rusty_zlib` is silently ignored. Verify with `cargo tree -i zlib-rs`."
+++
