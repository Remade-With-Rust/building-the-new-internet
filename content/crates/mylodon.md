+++
name = "mylodon"
title = "Mylodon: a GGUF model server for NVIDIA cards with an OpenAI-compatible API. No C toolchain, Python or CUDA toolkit to build it."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "git"
repository = "https://github.com/Remade-With-Rust/mylodon"
checked = "2026-12-24"
replaces = []
alternative = "llama.cpp is the established server. It runs on far more hardware, uses less card memory and starts long prompts sooner."
caveat = "Not on crates.io. Install from the newest release tag (v0.2.0 on 2026-12-24): `cargo install --git https://github.com/Remade-With-Rust/mylodon --tag vX.Y.Z --locked mylodon-serve`. It needs an NVIDIA RTX 30 or 40 class card through the CUDA driver; the Vulkan build (`--features vulkan`) is experimental, tested on one NVIDIA card, untried on AMD and refuses Intel cards. The comparison with llama.cpp below is still v0.1.0's."

[[measured]]
claim = "Qwen3-4B Q4_K_M against llama.cpp: 0.96x its speed for one chat, 0.98x at 4 chats and level at 16. A 512-token prompt's first token takes 1.57x as long."
method = "One laptop with an RTX 4060 (8 GB), same model file, prompts and limits, medians of 5 to 15 runs. Measured on v0.1.0; about half the tests were disturbed, mostly by heat, on both sides."
source = "README of mylodon v0.2.0, read 2026-12-24"

[[measured]]
claim = "Answers level with llama.cpp on GSM8K (170 of 200 each on Qwen3-4B), and 300 of 300 JSON-schema replies valid on every model."
method = "Same run as above."
source = "README of mylodon v0.2.0, read 2026-12-24"

[[measured]]
claim = "With `--sessions 1`, a request that offers tools or asks for JSON keeps the conversation the card already holds: on Qwen3-4B at about 5,000 tokens the wait before an answer went from 2.1 s to 0.3-0.5 s, with the same replies."
method = "v0.2.0 against the release before it, as its release notes state; the machine is not named there."
source = "Release notes of mylodon v0.2.0, read 2026-12-24"
+++

Run it as its own process, `mylodon serve model.gguf --port 8080`, and talk to it over its OpenAI chat-completions API: streaming, tool calls held to the tool's schema by its grammar, JSON-schema output, several chats at once, and every batched reply the same bits as that reply generated alone. The first start after installing takes a minute or more while the NVIDIA driver compiles the kernels for the card. Emptyhand runs on it as its local model server. MIT OR Apache-2.0.

v0.2.0 also reads the input word table of models with separate input and output tables on the card as the file holds it (Qwen3-8B Q4_K_M: about 1.2 GB less host memory, 350 MB more card memory), and keeps it in host memory where the card has no room.
