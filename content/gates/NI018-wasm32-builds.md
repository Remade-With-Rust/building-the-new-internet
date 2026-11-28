+++
id = "wasm32-builds"
code = "NI018"
title = "Every library builds for wasm32-unknown-unknown"
severity = "error"
kind = "optional"
playbook = ["G3"]
fix = "Run `cargo check --lib --target wasm32-unknown-unknown` and fix what fails: target-gate native-only dependencies, or set `[package.metadata.newinternet] wasm = false` on a package that never runs in a browser."
+++

Browsers and edge functions run WebAssembly, and anything the UI touches must build for it. Building every library for `wasm32-unknown-unknown` also proves there is no C hiding anywhere, because that target has no C toolchain. It is slow, so it runs only with `newinternet check --wasm`.
