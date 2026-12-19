+++
name = "rusty_wires"
title = "WireGuard in pure Rust: a tunnel for Linux, and an engine you can embed, with post-quantum keys between two of its own."
category = "Systems: memory, compression, formats"
fit = "not-yet"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_wires"
version_checked = "0.2.0"
checked = "2026-12-19"
replaces = []
alternative = "The Linux kernel's WireGuard is the reviewed, established choice. `boringtun` is an established Rust implementation."
caveat = "Experimental: its own README says not to protect anything with it yet, and nobody outside has reviewed it. To embed a tunnel use `rusty_wires_engine`; the protocol alone is `rusty_wires_proto`. `wg-quick` uses the kernel's WireGuard wherever that is loaded, so check `rusty-wires status`."

[[measured]]
claim = "One TCP stream level with the kernel's WireGuard (313-328 against 317-321 Mbit/s); four streams sent 21% slower."
method = "Two dual-core Arm Cortex-A53 routers over their own 5 GHz link, four runs of 30 s each, before post-quantum keys were added."
source = "README of rusty_wires, read 2026-12-19"
+++
