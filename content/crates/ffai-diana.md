+++
name = "ffai-diana"
title = "Object detection (YOLO26 on candle) with ByteTrack tracking (Diana)."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/FFAI"
version_checked = "0.11.2"
checked = "2026-11-28"
replaces = ["ort", "onnxruntime"]
alternative = "Ultralytics on PyTorch, or ONNX Runtime through the `ort` crate, are the established ways to run YOLO."
caveat = "These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-wasm` runs it in a browser."

[[measured]]
claim = "1.069x the wall-clock speed of Ultralytics at 1080p (Diana ahead in 25 of 32 paired runs), using 0.4x Ultralytics' memory and 0.75x ONNX Runtime's."
method = "Solo ABBA passes, median of 60 frames per pass, z = +3.18."
source = "README of ffai-diana 0.11.2 on crates.io, read 2026-11-28"
+++
