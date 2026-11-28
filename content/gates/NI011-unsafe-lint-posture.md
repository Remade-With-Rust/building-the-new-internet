+++
id = "unsafe-lint-posture"
code = "NI011"
title = "Packages deny unsafe code by default"
severity = "warning"
kind = "mechanical"
playbook = ["unsafe"]
fix = "Add `[lints.rust] unsafe_code = \"forbid\"` to the package (or `\"deny\"` at the workspace, lifted per crate on purpose)."
+++

Most code never needs `unsafe`. Denying it by default means it can only appear where someone turned it back on deliberately, which keeps it in a few reviewed places.
