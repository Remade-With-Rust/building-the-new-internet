+++
id = "license"
code = "NI017"
title = "Licensed MIT OR Apache-2.0 with both files"
severity = "warning"
kind = "mechanical"
playbook = ["G10"]
fix = "Set `license = \"MIT OR Apache-2.0\"` in Cargo.toml and add LICENSE-MIT and LICENSE-APACHE at the root (copy them from this repository)."

[data]
expression = "MIT OR Apache-2.0"
+++

The house licence lets anyone use, change and ship the code, under either licence they prefer. It is a warning, not a failure: your app may have a reason to differ.
