+++
name = "ffai-carmenta"
title = "OCR for documents, screens and live frames (Carmenta)."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/FFAI"
version_checked = "0.14.1"
checked = "2026-11-28"
replaces = ["tesseract", "leptess", "ocrs"]
alternative = "Tesseract (C++) is the established open OCR engine; `ocrs` is a pure-Rust OCR crate."
caveat = "These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-carmenta-wasm` runs it in a browser."

[[measured]]
claim = "On real-photo crops, 1.5% character error rate where PaddleOCR's own recognizer reads 3.0%, and 2.6x faster (the craft-parseq engine)."
method = "The README's per-engine table."
source = "README of ffai-carmenta 0.14.1 on crates.io, read 2026-11-28"
+++
