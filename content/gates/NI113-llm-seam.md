+++
id = "llm-seam"
code = "NI113"
title = "Language models sit behind one seam"
severity = "error"
kind = "manual"
playbook = ["stack"]
fix = "Route every model call through one trait in one crate; use mistral.rs for LLM serving and candle for other models; no ONNX Runtime, torch or llama.cpp."
+++

When every feature calls the model through one interface, swapping or upgrading the engine is one file. Local inference is the default; sending a user's data to a remote model is the user's explicit choice.
