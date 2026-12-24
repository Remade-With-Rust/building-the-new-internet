+++
name = "emptyhand-cli"
title = "Emptyhand: an AI agent harness in one binary. One bash tool, a short prompt, and the model manages its own context."
category = "AI: speech, vision, OCR"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/emptyhand"
version_checked = "0.5.1"
checked = "2026-12-24"
replaces = []
alternative = "Claude Code, Codex and Cursor are established agents with plan modes and approval prompts, which Emptyhand leaves out on purpose."
caveat = "It has no approval prompt and no sandbox: the model runs shell commands as you, so give it a folder, container or virtual machine you can afford to lose, and assume content the model reads can run commands. Its success rate with frontier models has not been measured yet."

[[measured]]
claim = "6.84x faster wall time (geomean) than the reference Python harness, faster in 620 of 620 paired runs, 11.5x less CPU; a one-request session starts in about 6 ms against about 165 ms, at 20.7 MB peak memory against 33.8 MB."
method = "62 scripted sessions on whole processes, pinned cores, alternating arms and a null arm. This is the harness alone; on long tasks the model's own time dominates."
source = "README of emptyhand-cli 0.5.1 on crates.io, read 2026-12-24"
+++

`cargo install emptyhand-cli` gives the `emptyhand` binary: terminal, web, MCP, ACP, sessions, evals and trace export. `emptyhand-runtime` is the agent loop alone as a static binary for task containers, and `emptyhand-core` is the loop as a library, the place to start to embed it. The rest of the family, all from the same repository: `emptyhand-providers` (OpenAI Responses, Chat Completions and Anthropic Messages, streamed), `emptyhand-api`, `emptyhand-session`, `emptyhand-store` (sessions sealed with AES-256-GCM, entry by entry), `emptyhand-control` (session controller, MCP client, ACP server), `emptyhand-tui`, `emptyhand-server` (the local web server), `emptyhand-eval` and `emptyhand-alloc` (the rusty_alloc seam).

It talks to a model server over its API: a local one, or a hosted API under the user's own key. The user chooses the model. Sessions stay on the user's machine, with no telemetry. A local model server from the same organisation is Mylodon, which has its own page.
