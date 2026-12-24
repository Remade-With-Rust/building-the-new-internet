+++
name = "starfire-protocol"
title = "A clean-room Rust wire layer for the Sunshine/GameStream game-streaming protocol: pairing crypto, XML envelopes and video FEC, shared by client and host."
category = "Media: audio and video"
fit = "not-yet"
status = "published"
repository = "https://github.com/Remade-With-Rust/starfire"
version_checked = "0.0.3"
checked = "2026-12-24"
replaces = []
alternative = "Moonlight is the established client for this protocol (C++, GPLv3)."
caveat = "Pre-release (0.0.x) with no README on crates.io; read the Starfire repository first. `cargo add starfire` installs a stranger's CLI tool. It depends on `rcgen` (with its default features) and `x509-parser` for the pairing certificates, so it pulls `ring`, which builds C and assembly: a build with it is not C-free, so state that in the PR."
+++

The protocol crate of Starfire, a game-streaming client for Sunshine hosts on Windows and macOS (Apache-2.0). The repository's clean-room policy: the protocol is reimplemented from the GameStream protocol and live-server observation only, never from Moonlight's GPLv3 source; contributors must not read it either. Its Reed-Solomon FEC is built on `rusty_erasure` and its XML on `rusty_xml-reader`.
