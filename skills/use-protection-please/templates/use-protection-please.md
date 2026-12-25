# {{UNIT}} — hardening audit

**Standard**: {{PORTFOLIO}} recursive hardening process — see the skill's `STANDARD.md`
**Registry**: 41 H-gates / phases 0–11 + 14 C-gates / phase 12 (`use-protection-please` v1)
**Unit**: `{{UNIT_PATH}}` — {{UNIT_KIND}}
**Tier**: {{TIER}} — {{TIER_REASON}}
**Mirrors**: {{MIRRORS}} — every one of these carries the generated block and **must be
re-rendered in the same pass as this file**; a stale mirror reports a posture the unit no
longer has (SKILL.md §3.1)
**Compliance**: {{COMPLIANCE}} — in-scope framework ids, or `none` with the reason
(scope triage: the skill's `COMPLIANCE.md` §1)
**Architect**: {{ARCHITECT}} — accountable for this unit's security design; rendered
at the foot of the block in every README and mirror
**Audit depth**: {{DEPTH}}
**Audited**: {{DATE}} by {{AUDITOR}} · **Next review**: {{NEXT_REVIEW}}

> Source of truth for this unit's hardening status. The README's status table is
> **generated from this file** — edit here, then run:
> `python <skills>/use-protection-please/scripts/render_readme_table.py --plan docs/plans/use-protection-please.md --readme README.md`

**Status tokens**: `Completed` (evidenced pass) · `Scheduled` (owner + date in Target) ·
`Incomplete` (not done, or not evidenced) · `N/A` (out of tier — reason required in
Evidence; excluded from the totals).

---

## Threat sketch

*Assets* — {{ASSETS}}
*Adversaries* — {{ADVERSARIES}}
*Highest-value attack path* — {{ATTACK_PATH}}
*Full model* — {{THREAT_MODEL_LINK}}

---

## Checklist

`★` = v1.0.0-blocking. Full probe and pass criteria per gate: the skill's `CHECKLIST.md`.

### Phase 0 — Threat modeling

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-01 | ★ Threat model documented and linked from README | Incomplete | | |
| H-02 | Threat model revisited after last major change | Incomplete | | |

### Phase 1 — Toolchain

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-03 | Toolchain pinned (`rust-toolchain.toml`) | Incomplete | | |
| H-04 | Committed `.cargo/config.toml` hardening defaults | Incomplete | | |
| H-05 | ★ Release profile hardened (overflow-checks, LTO, panic policy) | Incomplete | | |
| H-06 | Security toolchain available to CI and developers | Incomplete | | |

### Phase 2 — Supply chain

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-07 | ★ `Cargo.lock` committed | Incomplete | | |
| H-08 | ★ `deny.toml` policy present and enforced | Incomplete | | |
| H-09 | ★ Vulnerability scan clean (`cargo audit`) | Incomplete | | |
| H-10 | ★ `cargo vet` coverage complete | Incomplete | | |
| H-11 | Unsafe inventory measured and trending down (geiger) | Incomplete | | |
| H-12 | ★ SBOM generated and published with releases | Incomplete | | |
| H-13 | Git deps pinned; no unknown registries or sources | Incomplete | | |
| H-14 | Dependency freshness reviewed, human-in-the-loop updates | Incomplete | | |

### Phase 3 — Code level

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-15 | ★ Workspace lint policy set and clean | Incomplete | | |
| H-16 | ★ `unsafe` isolated, SAFETY-commented, inventoried | Incomplete | | |
| H-17 | Arithmetic safety explicit | Incomplete | | |
| H-18 | ★ No `unwrap`/`expect`/panic on untrusted paths; typed errors | Incomplete | | |
| H-19 | Input validation — external bytes treated as hostile | Incomplete | | |
| H-20 | ★ Secrets zeroized; never logged | Incomplete | | |
| H-21 | Concurrency discipline | Incomplete | | |

### Phase 4 — Static analysis

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-22 | Static analysis beyond the default linter runs on every PR | Incomplete | | |

### Phase 5 — Dynamic analysis

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-23 | ★ Tests pass under Miri | Incomplete | | |
| H-24 | Critical paths pass the sanitizers (ASan/MSan/TSan) | Incomplete | | |
| H-25 | `cargo careful test` green | Incomplete | | |

### Phase 6 — Fuzzing and properties

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-26 | ★ Fuzz target per public parser, decoder, or message handler | Incomplete | | |
| H-27 | ★ Continuous fuzzing with no open crashes | Incomplete | | |
| H-28 | Property tests cover the documented invariants | Incomplete | | |
| H-29 | Mutation and/or differential testing on critical modules | Incomplete | | |

### Phase 7 — Formal verification

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-30 | Proof of panic-freedom / UB-freedom per `unsafe` module | Incomplete | | |

### Phase 8 — Build and binary

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-31 | ★ Binary hardening applied and verified | Incomplete | | |
| H-32 | Build is reproducible or fully auditable | Incomplete | | |

### Phase 9 — Runtime privilege

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-33 | Least privilege documented and tested | Incomplete | | |

### Phase 10 — Cryptography

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-34 | Vetted crypto only; no bespoke primitives | Incomplete | | |
| H-35 | Side-channel discipline (constant-time, no secret branches) | Incomplete | | |
| H-36 | Post-quantum migration plan for long-lived keys | Incomplete | | |

### Phase 11 — CI/CD, release, and operations

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| H-37 | CI runs the hardening gate on every PR | Incomplete | | |
| H-38 | Releases signed, attested, and changelogged for security | Incomplete | | |
| H-39 | ★ `SECURITY.md` with a coordinated disclosure process | Incomplete | | |
| H-40 | Advisory monitoring and scheduled re-audit | Incomplete | | |
| H-41 | ★ Residual risks listed and accepted; waivers time-bounded | Incomplete | | |

### Phase 12 — Compliance controls

Only in play when a framework is declared in scope above. With none in scope, every row is
`N/A` — reason: "no compliance framework in scope". Mapping: the skill's `COMPLIANCE.md`.

| ID | Gate | Status | Evidence | Target |
|---|---|---|---|---|
| C-01 | Data inventory — personal/health/card data touched | Incomplete | | |
| C-02 | Data-flow map including third-party egress | Incomplete | | |
| C-03 | Encryption in transit for all egress | Incomplete | | |
| C-04 | Encryption at rest for stored sensitive data | Incomplete | | |
| C-05 | Key management — generation, storage, rotation, destruction | Incomplete | | |
| C-06 | Retention limits and honoured deletion | Incomplete | | |
| C-07 | Audit logging of security-relevant events | Incomplete | | |
| C-08 | Log hygiene — no PII, secrets, or card data in logs | Incomplete | | |
| C-09 | Least-privilege access to sensitive data | Incomplete | | |
| C-10 | Subprocessor and third-party inventory | Incomplete | | |
| C-11 | Incident response and breach notification path | Incomplete | | |
| C-12 | Change management — reviewed, approved, traceable | Incomplete | | |
| C-13 | Availability commitments and their evidence | Incomplete | | |
| C-14 | Machine-readable SBOM + provenance for regulators | Incomplete | | |

---

## Scheduled work

In execution order. Cheapest-first is usually correct: configuration gates clear in
minutes and unblock the outcome gates behind them.

| # | Gates | Work | Owner | Target | Notes |
|---|---|---|---|---|---|
| 1 | | | | | |

---

## Residual risk register

Every open risk carries an owner, an acceptance, and a review date (H-41).

| ID | Risk | Likelihood | Impact | Mitigation status | Accepted by | Review date |
|---|---|---|---|---|---|---|
| R-001 | | | | | | |

---

## Waivers

Time-bounded only. An expired waiver is an `Incomplete` gate, not a `Completed` one.

| Gate | Reason | Granted by | Expires |
|---|---|---|---|
| | | | |

---

## Audit log

Append one line per pass; never rewrite history. The trend is the point.

| Date | Depth | Auditor | Completed / Scheduled / Incomplete | ★ met | Note |
|---|---|---|---|---|---|
| {{DATE}} | {{DEPTH}} | {{AUDITOR}} | | | first pass |
