+++
id = "no-panics-on-user-paths"
code = "NI114"
title = "No unwrap on a path a user can reach"
severity = "error"
kind = "manual"
playbook = ["workflow"]
fix = "Replace `unwrap()`/`expect()` on user input, files and network data with an error the user can read."
+++

A panic on bad input is a crash a user (or an attacker) can trigger at will. Return an error that says what went wrong instead.
