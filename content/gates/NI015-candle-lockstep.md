+++
id = "candle-lockstep"
code = "NI015"
title = "candle crates move in lockstep"
severity = "error"
kind = "mechanical"
playbook = ["stack"]
fix = "Give candle-core, candle-nn and candle-transformers the same requirement in one place (the workspace's [workspace.dependencies])."

[data]
crates = ["candle-core", "candle-nn", "candle-transformers"]
+++

candle-core, candle-nn and candle-transformers share one `Tensor` type. Mixing minor versions gives two different `Tensor` types, which is a type error, not a warning.
