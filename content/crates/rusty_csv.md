+++
name = "rusty_csv"
title = "CSV reader with borrowed fields and limits for untrusted files, plus encoding detection, delimiter sniffing and quoting."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_csv"
version_checked = "0.1.0"
checked = "2026-12-19"
replaces = ["csv"]
alternative = "`csv` is the established reader, with serde support and header handling that rusty_csv leaves to you."
caveat = "No headers and no type inference. It keeps an unterminated quote as data where pandas raises an error. Pass your own `Limits` for anything a user uploads. gzip and Zstandard input are optional features."

[[measured]]
claim = "1.33-2.05x faster than the csv crate on borrowed fields and 1.08-1.46x on owned records."
method = "Five files read by both, against csv 1.4.0, with a run of each crate against itself between 0.99x and 1.02x."
source = "README of rusty_csv 0.1.0, read 2026-12-19"
+++
