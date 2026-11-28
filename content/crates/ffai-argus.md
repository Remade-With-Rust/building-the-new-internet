+++
name = "ffai-argus"
title = "Vision-language captioning and video understanding (SmolVLM on candle) (Argus)."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/FFAI"
version_checked = "0.10.2"
checked = "2026-11-28"
replaces = []
alternative = "PyTorch with Hugging Face transformers is the reference and is faster."
caveat = "These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-argus-wasm` runs it in a browser."

[[measured]]
claim = "Captions byte-identical to the reference implementation; end to end it runs 1.20x slower than PyTorch."
method = "Stage-by-stage timing against the PyTorch reference."
source = "README of ffai-argus 0.10.2 on crates.io, read 2026-11-28"
+++
