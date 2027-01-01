+++
name = "ffai-minerva"
title = "Minerva: runs ternary (BitNet b1.58) language models on an ordinary CPU, a phone or in a browser tab. Pure Rust, no GPU."
category = "AI: speech, vision, OCR"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/FFAI"
version_checked = "0.2.0"
checked = "2027-01-01"
replaces = []
alternative = "Microsoft's bitnet.cpp is the reference for these models, and llama.cpp runs far more kinds of model."
caveat = "Ternary models in the I2_S GGUF format only. For other models use the language-model seam of playbook stack section 4."

[[measured]]
claim = "Fed through bitnet.cpp's own server, 189 of 192 of its tokens agree; the other three are near-ties, with a probability gap of 0.011 at most."
method = "Comparison with the reference implementation, as its README describes."
source = "README of ffai-minerva 0.2.0 on crates.io, read 2027-01-01"
+++

`cargo install ffai-minerva` gives `minerva` (chat, generate) and `minerva-server`, which takes llama-server's flags and answers its `/completion` API, streaming included. `cargo add ffai-minerva` gives the library. It samples with a seed (temperature, top-k, top-p, min-p), takes LoRA adapters in llama.cpp's GGUF format, reports log probabilities, and gives the same tokens for the same file on every device.

The weight format underneath is its own crate, `rusty_ternary`.
