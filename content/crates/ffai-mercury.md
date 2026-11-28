+++
name = "ffai-mercury"
title = "Speech recognition (Whisper-class) and text-to-speech (VITS/Piper-class) (Mercury)."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/FFAI"
version_checked = "1.2.2"
checked = "2026-11-28"
replaces = ["whisper-rs", "whisper-rs-sys"]
alternative = "`whisper-rs` binds whisper.cpp (C++), the most used local Whisper runtime."
caveat = "These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-mercury-wasm` runs speech recognition in a browser."

[[measured]]
claim = "Whisper tiny.en: 6.39% WER at 19.9x real time; base 5.16% at 8.3x; small 3.05% at 4.2x (LibriSpeech test-clean)."
method = "Word error rate on test-clean with the speed it ran at."
source = "README of ffai-mercury 1.2.2 on crates.io, read 2026-11-28"
+++
