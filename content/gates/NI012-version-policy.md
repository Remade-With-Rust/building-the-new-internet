+++
id = "version-policy"
code = "NI012"
title = "Requirements are floors or caret ranges"
severity = "error"
kind = "mechanical"
playbook = ["G7"]
fix = "Replace the requirement with the plain version `cargo add <crate>` writes (a caret range); `Cargo.lock` is what pins the build."
+++

An exact pin (`=1.2.3`) or an upper bound (`<2`) freezes a dependency while fixes, including security fixes, ship without you. The lockfile already records exactly what you built; the requirement in Cargo.toml should only say "this version or a compatible newer one".
