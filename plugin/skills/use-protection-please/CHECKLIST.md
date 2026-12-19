# Gate registry — 41 hardening gates + 14 compliance gates

The canonical list: **41 H-gates** across 12 phases (17 v1.0.0-blocking), plus **14 C-gates** in Phase 12 for compliance frameworks (SOC 2, PCI DSS, GDPR/PII, HIPAA, EU CRA, NIST SSDF) — see [COMPLIANCE.md](COMPLIANCE.md). IDs are
permanent join keys: **append only, never renumber, never reword an existing gate.**
Every plan file carries all 41 rows in this order.

**Columns**

- **Tier** — `all` (every unit), `crit` (critical-path only), `bin` (units producing a
  shipped binary). A gate outside the unit's tier is `N/A` with the tier as its reason.
- **★** — maps to a v1.0.0 hard criterion (STANDARD.md §14). A unit with any `★` row not
  `Completed` **cannot** ship 1.0.0 without a written, time-bounded waiver.
- **Probe** — what to run or read. `[static]` probes are valid at `survey` depth;
  `[tool]` probes require `deep` depth and an actual execution.
- **Pass** — the criterion for `Completed`. Anything short of it is `Incomplete`.

Non-Rust units: keep the ID and the intent, substitute the ecosystem's equivalent tool
(e.g. H-08 → `npm audit` / `pip-audit` / `govulncheck`; H-14 → the linter's strictest
policy). Record the substitution in the Evidence cell.

---

## Phase 0 — Threat modeling

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-01 | ★ | all | Threat model documented and linked from README | `[static]` `docs/threat-model.md` or `SECURITY.md` threat section; grep README for the link | File exists, names assets + adversaries + a STRIDE pass, and README links it |
| H-02 | | crit | Threat model revisited after the last major feature or dependency change | `[static]` compare the model's date against `git log -1 --format=%cd` for the manifest and `src/` | Model dated at or after the last major change; stale >12 months fails |

## Phase 1 — Toolchain

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-03 | | all | Toolchain pinned (`rust-toolchain.toml`: channel, components, profile) | `[static]` read `rust-toolchain.toml` | Explicit channel (stable `1.x.y` or dated nightly) + required components; no reliance on the developer default |
| H-04 | | all | Committed `.cargo/config.toml` with hardening defaults | `[static]` read `.cargo/config.toml` | Frame pointers, linker hardening args for the shipped targets, committed to VCS |
| H-05 | ★ | all | Release profile hardened (`overflow-checks`, `lto`, `codegen-units=1`, `panic` policy for bins) | `[static]` read `[profile.release]` | `overflow-checks = true` present; LTO and codegen-units set deliberately; binaries choose a panic strategy explicitly |
| H-06 | | all | Security toolchain available to CI and developers | `[static]` CI workflow installs the tool set; `[tool]` `cargo deny --version` etc. | The tools the other gates call are installed in the CI image, pinned by version |

## Phase 2 — Supply chain

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-07 | ★ | all | `Cargo.lock` committed | `[static]` `git ls-files Cargo.lock` | Tracked in VCS (libraries too, or a documented reason not to); it is the reproducibility record — manifest requirements are floors/caret ranges, no `=` pins or upper bounds |
| H-08 | ★ | all | `deny.toml` policy present and enforced | `[static]` read `deny.toml`; `[tool]` `cargo deny check` | Policy covers advisories + licenses + bans (`wildcards = "deny"`) + sources (`allow-git` lists each git source explicitly); `cargo deny check` exits 0 or every finding has a written justification |
| H-09 | ★ | all | Vulnerability scan clean | `[tool]` `cargo audit --deny warnings` | Exit 0, or each ignored advisory carries a dated justification |
| H-10 | ★ | crit | `cargo vet` coverage complete | `[static]` `supply-chain/` exists; `[tool]` `cargo vet` | Every dependency covered by an imported or local audit certification |
| H-11 | | crit | Unsafe inventory measured and trending down | `[tool]` `cargo geiger --all-features` | Report archived with the audit; unsafe count non-increasing since the last pass |
| H-12 | ★ | all | SBOM generated and published with releases | `[tool]` `cargo cyclonedx` / `cargo auditable build` | SBOM attached to the latest release artifact |
| H-13 | | all | Git dependencies pinned; no unknown registries or sources | `[static]` grep manifests for `git =`, `path =`, alternate registries | Every git dep points at a release tag (`tag = "vX.Y.Z"` + `version`), never a branch or bare rev; `[sources]` in `deny.toml` denies unknown registry/git |
| H-14 | | all | Dependency freshness reviewed with human-in-the-loop updates | `[tool]` `cargo outdated`; `[static]` Renovate/Dependabot config | Update bot configured with review required; outdated report triaged this quarter |

## Phase 3 — Code level

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-15 | ★ | all | Workspace lint policy set and clean | `[static]` read `[lints.rust]` / `[lints.clippy]`; `[tool]` `cargo clippy --all-targets --all-features -- -D warnings` | Pedantic/nursery configured at the workspace level and the build is clean under it |
| H-16 | ★ | all | `unsafe` isolated, SAFETY-commented, and inventoried | `[static]` grep `unsafe ` and `// SAFETY:`; read `UNSAFE.md` | Every `unsafe` block has a SAFETY comment; all listed in `UNSAFE.md` with purpose + last audit date; or the crate is `forbid(unsafe_code)` |
| H-17 | | all | Arithmetic safety explicit | `[static]` grep for `checked_`/`saturating_`/`wrapping_`, `NonZero`, and raw `as` casts on sizes | Overflow-capable paths use an explicit discipline; no silent narrowing `as` on untrusted lengths |
| H-18 | ★ | all | No `unwrap`/`expect`/`panic` on paths reachable from untrusted input; typed errors | `[static]` grep `unwrap()`/`expect(` in `src/` excluding tests | Untrusted paths return `Result` with a typed error; remaining `unwrap`s are provably unreachable and commented |
| H-19 | | crit | Input validation — external bytes treated as hostile | `[static]` read the parse/deserialize entry points | Bounds checked before indexing; `#[serde(deny_unknown_fields)]` where applicable; no untrusted deserialization into executable/unbounded forms |
| H-20 | ★ | crit | Secrets zeroized; never logged | `[static]` grep for `zeroize`/`secrecy`; grep log macros for secret-bearing identifiers | Key material wrapped in a zeroizing type; no secret reaches any log level |
| H-21 | | crit | Concurrency discipline | `[static]` grep `static mut`, `Sync`/`Send` impls, lock usage; `[tool]` TSan | Shared mutable state is owned or message-passed; every manual `Send`/`Sync` impl justified |

## Phase 4 — Static analysis

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-22 | | crit | Static analysis beyond the default linter runs on every PR | `[static]` read CI workflows | At least one of Semgrep / MIRAI / Rudra-style pattern rules / module-graph review wired into CI |

## Phase 5 — Dynamic analysis

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-23 | ★ | all | Tests pass under Miri | `[tool]` `cargo +nightly miri test` | All unit + integration tests that Miri can execute pass, with strict provenance where feasible. **A run reporting 0 tests passes vacuously and is `Incomplete`, not `Completed`** — record the test count in Evidence |
| H-24 | | crit | Critical paths pass the sanitizers | `[tool]` `-Zsanitizer=address` / `memory` / `thread` runs | No findings on the critical-path test suite, or each finding triaged as a false positive in writing |
| H-25 | | crit | `cargo careful test` green | `[tool]` `cargo careful test` | Exit 0 |

## Phase 6 — Fuzzing and properties

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-26 | ★ | crit | A fuzz target per public parser, decoder, or message handler | `[static]` list `fuzz/fuzz_targets/` against the public entry points | Every untrusted-input entry point has a target with a seeded corpus |
| H-27 | ★ | crit | Continuous fuzzing with no open crashes | `[tool]` fuzz run logs / OSS-Fuzz dashboard | ≥30 days of coverage-guided fuzzing (or equivalent), zero open crashers, every past crasher a regression test |
| H-28 | | all | Property tests cover the documented invariants | `[static]` grep `proptest!`/`quickcheck` and compare against documented invariants | Each documented invariant has a property; round-trips and "never panics on any byte slice" included where they apply |
| H-29 | | crit | Mutation and/or differential testing on critical modules | `[tool]` `cargo mutants`; differential harness vs the reference implementation | Mutation score recorded for the critical modules, or a differential harness runs in CI for re-implementations |

## Phase 7 — Formal verification

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-30 | | crit | Proof of panic-freedom / UB-freedom per `unsafe` module | `[static]` grep `#[kani::proof]`; `[tool]` `cargo kani` | Every `unsafe` module has at least one Kani (or Creusot/Verus/Prusti) harness proving its safe abstraction holds; proofs run in CI |

## Phase 8 — Build and binary

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-31 | ★ | bin | Binary hardening applied and verified | `[tool]` `checksec` / `hardening-check` / `readelf`; Windows: mitigation policy check | Full RELRO, NX, PIE, no executable stack (Linux); documented process mitigations (Windows/macOS) |
| H-32 | | bin | Build is reproducible or fully auditable | `[tool]` `cargo auditable build --release`; record toolchain + flags + `SOURCE_DATE_EPOCH` | Release artifacts embed their dependency list, or a documented reproducible-build procedure exists |

## Phase 9 — Runtime privilege

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-33 | | bin | Least privilege documented and tested | `[static]` read deployment config; grep `landlock`/`seccomp` | Sandbox or privilege drop applied after startup; container runs non-root, read-only rootfs, resource limits; documented and preferably tested |

## Phase 10 — Cryptography

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-34 | | crit | Vetted crypto only; no bespoke primitives | `[static]` grep crypto dependencies | Primitives come from RustCrypto (pure Rust) — `aws-lc-rs`/`ring` only with a stated reason; any custom primitive has a formal-verification + audit plan |
| H-35 | | crit | Side-channel discipline | `[static]` grep `subtle`/`ct_eq`; review secret-dependent branches | Constant-time comparison for every secret equality; no secret-dependent branch or memory access in crypto paths |
| H-36 | | crit | Post-quantum migration plan for long-lived keys | `[static]` read the threat model's key-lifetime section | Hybrid KEM path documented, or an explicit statement that no key outlives the PQ horizon |

## Phase 11 — CI/CD, release, and operations

| ID | ★ | Tier | Gate | Probe | Pass |
|---|---|---|---|---|---|
| H-37 | | all | CI runs the hardening gate on every PR | `[static]` read the workflow | fmt + clippy + test + deny + audit are per-PR; vet/Miri/fuzz-regression per-PR or on a documented schedule; actions pinned, tokens least-privilege |
| H-38 | | all | Releases signed, attested, and changelogged for security | `[static]` `git tag -v`; read the release process and CHANGELOG | Signed tags/commits, provenance or auditable binaries attached, security-relevant changes called out |
| H-39 | ★ | all | `SECURITY.md` with a coordinated disclosure process | `[static]` read `SECURITY.md` | Present at the repo root with a contact, a response window, and a disclosure policy |
| H-40 | | all | Advisory monitoring and scheduled re-audit | `[static]` read the monitoring/schedule notes | Subscribed to the ecosystem advisory feed; the full suite re-runs at least quarterly |
| H-41 | ★ | all | Residual risks listed and accepted; waivers time-bounded | `[static]` read the plan file's risk register | Every open risk has an owner, an acceptance, and a review date; every waiver has an expiry |

## Phase 12 — Compliance controls (C-gates)

Only in play when a framework is declared in scope (plan header `**Compliance**:`). With
no framework in scope, **every C-gate is `N/A`** with that as the reason — a crate is not
penalised for obligations it does not have. Framework mapping: [COMPLIANCE.md](COMPLIANCE.md).

`★` is not used here: compliance is not a v1.0.0 gate. It is a *sales and legal* gate,
and it binds at a different moment.

| ID | Frameworks | Gate | Probe | Pass |
|---|---|---|---|---|
| C-01 | GDPR 30, PCI 12.5.1, SOC2 CC3.2 | Data inventory — what personal/health/card data does this unit touch? | `[static]` read the entry points; classify every field that leaves the process | A written inventory naming each data class, its sensitivity, and whether it is special-category (biometric, health) |
| C-02 | GDPR 30, SOC2 CC3.2 | Data-flow map including third-party egress | `[static]` trace every network call, file write, and log sink | A diagram or table: what data goes where, to whom, under what basis |
| C-03 | PCI 4.2, GDPR 32, SOC2 CC6.7, HIPAA 312(e) | Encryption in transit for all egress | `[static]` grep for `http://`, plaintext sockets, TLS config | Every outbound channel is TLS 1.2+ with certificate verification ON |
| C-04 | PCI 3.5, GDPR 32, HIPAA 312(c) | Encryption at rest for stored sensitive data | `[static]` locate every persisted file/DB and its protection | Sensitive data at rest is encrypted, or the unit demonstrably persists none |
| C-05 | PCI 3.6/3.7, GDPR 32 | Key management — generation, storage, rotation, destruction | `[static]` trace key lifecycle | Keys come from a KMS or OS keystore; rotation and destruction are defined; no key in source or config |
| C-06 | GDPR 5/17, PCI 3.2 | Retention limits and honoured deletion | `[static]` find caches, temp files, logs holding personal data | A retention period exists per data class, and erasure actually removes it — including caches and backups |
| C-07 | SOC2 CC7.2, PCI 10.2, HIPAA 312(b) | Audit logging of security-relevant events | `[static]` review what is logged on auth, access, config change, failure | Security events are logged with actor, action, timestamp; logs are tamper-evident and retained |
| C-08 | PCI 3.3, GDPR 5 | Log hygiene — no PII, secrets, or card data in logs | `[static]` grep log macros for sensitive identifiers | No personal data, key material, or PAN reaches any log level, including debug |
| C-09 | PCI 7, GDPR 25/32, SOC2 CC6.1, HIPAA 312(a) | Least-privilege access to sensitive data | `[static]` review who/what can read the data at rest and in memory | Access is need-to-know and enforced, not merely documented |
| C-10 | GDPR 28, SOC2 CC9.2 | Subprocessor and third-party inventory | `[static]` list every dependency or service that receives data | Each is inventoried with its role; a DPA exists where personal data flows |
| C-11 | GDPR 33, SOC2 CC7.4, CRA 14 | Incident response and breach notification path | `[static]` read `SECURITY.md` and the IR runbook | A named path, an owner, and the 72-hour GDPR clock explicitly accounted for |
| C-12 | SOC2 CC8.1, PCI 6.5, SSDF PS.1 | Change management — reviewed, approved, traceable | `[static]` branch protection, review requirement, signed commits | Changes are reviewed and traceable to an approver; enforced by the forge, not by convention |
| C-13 | SOC2 A1.2 | Availability commitments and their evidence | `[static]` read the SLA/SLO and the resource limits | Stated availability commitments exist with measurement behind them |
| C-14 | CRA 13, SSDF PS.3 | Machine-readable SBOM + provenance for regulators | `[tool]` SBOM artifact and its attestation | SBOM published per release in a standard format, with provenance |

---

## v1.0.0 mapping

STANDARD.md §14's thirteen criteria, expanded across the ★ gates:

| §14 criterion | Gates |
|---|---|
| 1 Threat model | H-01 |
| 2 deny + audit clean | H-08, H-09 |
| 3 vet coverage | H-10 |
| 4 Clippy policy clean | H-15 |
| 5 Unsafe documented + isolated | H-16 |
| 6 Miri green | H-23 |
| 7 Fuzz targets + no open crashes | H-26, H-27 |
| 8 Overflow checks in release | H-05 |
| 9 Binary hardening verified | H-31 |
| 10 Secrets zeroized, never logged | H-20 |
| 11 SBOM published | H-12 |
| 12 `SECURITY.md` present | H-39 |
| 13 Residual risks accepted | H-41 |
| (lockfile — precondition for 2 and 3) | H-07 |
| (no unwrap on untrusted paths — precondition for DoS resistance) | H-18 |
