+++
name = "rusty_csv"
title = "CSV reader with borrowed fields and limits for untrusted files, plus encoding detection, delimiter sniffing and quoting."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_csv"
version_checked = "0.1.0"
checked = "2026-12-24"
replaces = ["csv"]
alternative = "`csv` is the established reader, with serde support and header handling that rusty_csv leaves to you."
caveat = "No headers, no type inference and no serde. It keeps an unterminated quote, or an escape as the last byte, as data where pandas raises an error. Pass your own `Limits` for anything a user uploads. gzip and Zstandard input are optional features."

[[measured]]
claim = "1.33-2.05x faster than the csv crate on borrowed fields and 1.08-1.46x on owned records, faster in 10 of 10 rounds on every file; one allocation per owned record (up to 16 fields) against csv's three."
method = "Five generated files of 134-268 MB read by both, against csv 1.4.0, one process per run pinned to one core, ABBA across 10 paired rounds, work counts checked equal; a run of rusty_csv against itself stayed between 0.99x and 1.02x."
source = "README of rusty_csv 0.1.0 on crates.io, read 2026-12-24"

[[measured]]
claim = "Record splitting identical to Python's `csv` module and to pandas `read_csv` on 20,310 generated awkward inputs, apart from five listed, intentional differences."
method = "Differential comparison of the split fields (never typing) against each reference."
source = "README of rusty_csv 0.1.0 on crates.io, read 2026-12-24"
+++

`Reader` reads `&[u8]` and `StrReader` reads `&str`; `read_owned` gives a record you can keep. `decode_text` handles a BOM, UTF-16 and a Windows-1252/1256 fallback, and `sniff_delimiter` picks comma, semicolon or tab.

To reproduce pandas' splitting, set `Dialect`'s `delimiter`, `quote`, `doublequote` and `escape` to what you pass pandas, and `blank_lines: BlankLines::SkipWhitespace` for its default `skip_blank_lines=True`. pandas pads ragged rows to the widest row; rusty_csv does not.

The `gzip` (rusty_zlib) and `zstd` (rusty_zstd) features read compressed input, off by default. `decompress_auto` detects the format by magic bytes or extension and stops a decompression bomb at the byte limit. The default build has no dependencies and no `unsafe`, and every feature set builds for wasm32.
