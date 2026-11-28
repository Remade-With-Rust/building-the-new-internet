# Security

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private vulnerability reporting on this
repository (Security, then "Report a vulnerability"). You will get a reply within a week.

## What counts

- `newinternet check` reporting PASS for a project that breaks the gate it checked (a false
  pass), especially for `no-c-toolchain`, `house-json`, `unsafe-has-safety-comment` and
  `mid-verify-hygiene`.
- Anything in the playbook or a lesson that would lead someone to write insecure code.
- The CLI doing something to a project other than reading it. (`newinternet new` writes a new
  folder; `newinternet check` runs `cargo metadata`, and with `--wasm` `cargo check`, and removes
  a lockfile that `cargo metadata` created only if none existed before.)

Vulnerabilities in a house crate belong in that crate's repository.
