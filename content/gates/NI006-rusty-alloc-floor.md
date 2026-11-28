+++
id = "rusty-alloc-floor"
code = "NI006"
title = "rusty_alloc is at or above its safety floor"
severity = "error"
kind = "mechanical"
playbook = ["G7"]
fix = "Run `cargo add rusty_alloc-api` to take the current release (and `cargo update`)."

[data]
floor = "0.4.0"
crates = ["rusty_alloc", "rusty_alloc-api"]
+++

rusty_alloc 0.3.2 and earlier are unsound on every target; 0.4.0 fixed three use-after-free bugs. This is the one place the playbook states a version, and it states it as a floor: requirements must not admit anything older.
