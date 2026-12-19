+++
name = "mylodon"
title = "Mylodon: a GGUF model server for NVIDIA cards with an OpenAI-compatible API. No C toolchain, Python or CUDA toolkit to build it."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "git"
repository = "https://github.com/Remade-With-Rust/mylodon"
checked = "2026-12-19"
replaces = []
alternative = "llama.cpp is the established server. It runs on far more hardware, uses less card memory and starts long prompts sooner."
caveat = "Not on crates.io. Install from the newest release tag: `cargo install --git https://github.com/Remade-With-Rust/mylodon --tag vX.Y.Z --locked mylodon-serve`. It needs an NVIDIA RTX 30 or 40 class card."

[[measured]]
claim = "Qwen3-4B Q4_K_M against llama.cpp: 0.96x its speed for one chat, 0.98x at 4 chats and level at 16. A 512-token prompt's first token takes 1.57x as long."
method = "One laptop with an RTX 4060 (8 GB), same model file, prompts and limits, medians of 5 to 15 runs. Measured on v0.1.0; about half the tests were disturbed, mostly by heat, on both sides."
source = "README of mylodon, read 2026-12-19"

[[measured]]
claim = "Answers level with llama.cpp on GSM8K (170 of 200 each on Qwen3-4B), and 300 of 300 JSON-schema replies valid on every model."
method = "Same run as above."
source = "README of mylodon, read 2026-12-19"
+++
