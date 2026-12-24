+++
name = "rusty_wires"
title = "WireGuard in pure Rust: a tunnel for Linux, and an engine you can embed, with post-quantum keys between two of its own."
category = "Systems: memory, compression, formats"
fit = "not-yet"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_wires"
version_checked = "0.2.3"
checked = "2026-12-24"
replaces = []
alternative = "The Linux kernel's WireGuard is the reviewed, established choice, and wireguard-go is the other reference implementation. `boringtun` is an established Rust implementation."
caveat = "Experimental: its own README says not to protect anything with it yet, and nobody outside has reviewed it. The post-quantum message format may change before 1.0. To embed a tunnel use `rusty_wires_engine`; the protocol alone is `rusty_wires_proto`. `wg-quick` uses the kernel's WireGuard wherever that is loaded, so check `rusty-wires status`."

[[measured]]
claim = "Byte-exact with wireguard-go on 300 handshakes, 100 cookie exchanges and 3,000 packets, in both roles."
method = "A corpus made by unmodified wireguard-go, checked on x86-64 and on 64-bit Arm in an emulator."
source = "README of rusty_wires 0.2.3 on crates.io, read 2026-12-24"

[[measured]]
claim = "One TCP stream level with the kernel's WireGuard (313-328 against 317-321 Mbit/s); four streams received at the kernel's speed and sent 21% slower."
method = "Two dual-core Arm Cortex-A53 routers over their own 5 GHz link, four runs of 30 s each in one sitting, 17 December 2026, on the last build before post-quantum keys were added (with them, four streams ran at the same speed)."
source = "README of rusty_wires 0.2.3 on crates.io, read 2026-12-24"
+++

`cargo install rusty_wires` gives the Linux program `rusty-wires`: run `rusty-wires wg0`, then set it up with the real `wg`, or use `rusty-wires wg ...`. As a library, start at `rusty_wires_engine`: it owns no socket, interface, clock or thread; you give it packets and the time, and it says what to send.

The family, all from the same repository: `rusty_wires_proto` (messages, handshake, sessions, cookies, replay window; `no_std`, no `unsafe`), `rusty_wires_kernels` (ChaCha20-Poly1305, X25519, BLAKE2s), `rusty_wires_engine` (peers, timers, key changes, roaming), `rusty_wires_conf` (configuration files and the control protocol), `rusty_wires_tun` (the Linux interface and sockets) and `rusty_wires_pq` (the post-quantum key agreement, ML-KEM-1024 with P-384).

**Post-quantum.** Two rusty_wires agree on a second key inside the tunnel and reconnect with it as the pre-shared key. The default, `prefer`, can be forced down to an ordinary tunnel by someone who drops packets, so where you own both ends, use `require` (`--post-quantum require`, or `RUSTY_WIRES_POST_QUANTUM` for `wg-quick`). Peers are still identified by X25519: this protects traffic recorded today, not a tunnel set up after a quantum computer exists. `rusty-wires status` says which peers are protected.

**Traps.** `wg-quick` uses a userspace program only where the kernel's WireGuard module is missing; where the module is loaded, it uses that and says nothing, and nothing is post-quantum. Start `rusty-wires wg0` yourself. Never read or port the Linux kernel's WireGuard source into it: that is GPL-2.0.
