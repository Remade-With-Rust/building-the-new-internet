+++
id = "unsafe-miri"
code = "NI112"
title = "New unsafe code passes Miri"
severity = "error"
kind = "manual"
playbook = ["unsafe"]
fix = "Run `cargo +nightly miri test` over the paths that use unsafe, and keep a safe version of each kernel as the reference it is tested against."
command = "cargo +nightly miri test"
+++

Miri runs your tests in an interpreter that catches undefined behaviour the compiler cannot see.
