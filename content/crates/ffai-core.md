+++
name = "ffai-core"
title = "FFAI's shared types, engine traits and registry: the base every FFAI engine plugs into."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/FFAI"
version_checked = "0.9.2"
checked = "2026-11-28"
replaces = []
caveat = "These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none."
+++

FFAI is pure-Rust OCR, speech, detection and vision-language, with no Python runtime and no ONNX Runtime. Add `ffai-core` and only the engines you use. Also published: `ffai-media` (ingest and egress on remade-ffmpeg), `ffai-models` (weight manifests and cache, licences surfaced), `ffai-cli` (the `ffai` binary) and `ffai-bench` (compare an engine with its reference).
