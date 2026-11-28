+++
id = "supply-chain"
code = "NI101"
title = "Dependencies are vaulted and scanned"
severity = "error"
kind = "manual"
playbook = ["G6"]
fix = "Run `deputy gate .` and `cargo deny check`; fix what they report."
command = "deputy gate . && cargo deny check"
+++

Every dependency is code you run. Deputy downloads the whole dependency tree into a vault you own, verifies hashes and flags a re-published version with different bytes; `cargo deny` applies licence and source policy.
