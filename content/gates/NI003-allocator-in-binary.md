+++
id = "allocator-in-binary"
code = "NI003"
title = "Every binary runs on rusty_alloc, declared once"
severity = "error"
kind = "mechanical"
playbook = ["G4"]
fix = "In each binary's main.rs add `#[global_allocator] static GLOBAL_ALLOC: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;` after `cargo add rusty_alloc-api`; if a dependency already installs one, keep only one."

[data]
markers = ["rusty_alloc", "RustyAlloc"]


[[data.installers]]
crate = "spacedb-sdk"
feature = "rusty-alloc"

[[data.installers]]
crate = "rusty_symbols"
feature = "rusty-alloc"

[[data.installers]]
crate = "rusty_tokens"
feature = "rusty-alloc"

[[data.installers]]
crate = "rusty_a11y"
feature = "rusty-alloc"
+++

The allocator hands out memory to your whole program. rusty_alloc is pure Rust, and a double free makes it stop the program instead of quietly handing the same memory to two owners: on a machine you do not own, a visible crash is the safe failure.

A program may have exactly one global allocator, and it belongs in the binary, the thing you run. The check reads each binary's entry file. It passes when the binary declares rusty_alloc (directly or through a seam crate in your workspace), or when a dependency installs it through a default feature (for example `spacedb-sdk`). It fails when there is none, when it is a different allocator, or when there are two.
