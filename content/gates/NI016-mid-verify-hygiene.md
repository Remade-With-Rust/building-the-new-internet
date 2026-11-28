+++
id = "mid-verify-hygiene"
code = "NI016"
title = "Sign-in verification checks rollback and pins the audience"
severity = "error"
kind = "mechanical"
playbook = ["deploy"]
fix = "Call `verified.check_rollback(last_seen_version)` after every `verify_mid_response`, and set `expected_audience` to your exact origin, never `*` or empty."
+++

`verify_mid_response` checks a token; two things stay your job. `check_rollback` stops a stolen device from replaying an old list of devices that still includes it. `expected_audience` must be your real origin, or a token issued to another site would sign someone in to yours. The check runs when `mid-verify` is a dependency.
