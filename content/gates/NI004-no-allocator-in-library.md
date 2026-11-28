+++
id = "no-allocator-in-library"
code = "NI004"
title = "No library declares the allocator"
severity = "error"
kind = "mechanical"
playbook = ["G4"]
fix = "Move `#[global_allocator]` out of the library and into the binary that uses it (src/main.rs)."
+++

A library that picks the allocator forces that choice on every program that uses it, and two such libraries can never be linked into one program. The check looks for `#[global_allocator]` in library source files (everything under the library's `src/` except binaries).
