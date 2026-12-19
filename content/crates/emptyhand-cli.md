+++
name = "emptyhand-cli"
title = "Emptyhand: an AI agent harness in one binary. One bash tool, a short prompt, and the model manages its own context."
category = "AI: speech, vision, OCR"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/emptyhand"
version_checked = "0.5.1"
checked = "2026-12-19"
replaces = []
alternative = "Claude Code, Codex and Cursor are established agents with plan modes and approval prompts, which Emptyhand leaves out on purpose."
caveat = "It has no approval prompt: the model runs shell commands as you, so give it a folder or container you can afford to lose. Its success rate with frontier models has not been measured yet."

[[measured]]
claim = "6.84x faster wall time than the reference Python harness, about 6 ms to start, and 20.7 MB peak memory against 33.8 MB."
method = "62 scripted sessions, 620 paired runs. This is the harness alone; on long tasks the model's own time dominates."
source = "README of emptyhand, read 2026-12-19"
+++
