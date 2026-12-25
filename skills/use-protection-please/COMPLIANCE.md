# Compliance frameworks — what a code audit can and cannot say

## The honesty rule, first

**A crate is never "SOC 2 compliant".** SOC 2, PCI DSS, GDPR, HIPAA and ISO 27001 are
*organizational* regimes. The majority of their controls are policy, personnel, vendor
management, physical security, and evidence collected over an observation window by a
licensed auditor. None of that is visible from source code.

What this audit evidences is the **technical subset**: the controls that live in the code,
the build, and the release process. That is a real and useful contribution — it is usually
the part engineering owns and the part that fails an audit — but it is a *component of* a
compliance programme, not the programme.

The rendered block therefore says **"technical controls"** and carries the disclaimer. Never
edit it into a certification claim. A README that says "SOC 2 ✅" when no auditor has ever
looked is a false statement to customers, and in a regulated sale it is worse than useless.

| We can say | We must never say |
|---|---|
| "8 of 12 SOC 2-mapped technical controls met" | "SOC 2 compliant" / "SOC 2 certified" |
| "GDPR Art 32 technical measures: 4 of 9 evidenced" | "GDPR compliant" |
| "No cardholder data in scope" | "PCI DSS certified" |
| "SBOM published; CRA Art 13 technical duty met" | "CRA conformant" |

---

## 1. Scope triage — which frameworks apply to this unit

Run this before declaring anything. Most library crates are in scope for **none** of them,
and declaring a framework you have no obligation to is how a checklist becomes theatre.

| Framework | In scope when the unit… | Usually out of scope for |
|---|---|---|
| **SOC 2** (Trust Services Criteria) | is part of a service sold to businesses that will ask for a report | a pure library, until it ships inside the service |
| **PCI DSS v4.0** | stores, processes, or transmits **cardholder data** (PAN, track data, CVV) | anything that never sees a card number — say so explicitly and move on |
| **GDPR / PII** | processes **personal data** of people in the EU/UK — including names, voice, faces, location, device IDs, IP addresses | a codec operating on bytes with no identifiers attached |
| **GDPR Art 9** (special category) | processes **biometric data for identification**, health, or similar — voiceprints and face embeddings land here | ordinary audio/video processing that does not identify a person |
| **HIPAA** | touches **protected health information** in a US covered-entity context | everything else |
| **EU CRA** (Cyber Resilience Act) | ships in a product with digital elements sold in the EU — **this catches open-source components once commercialised** | purely internal tooling |
| **NIST SSDF** / **SLSA** | is sold to US federal customers, or wants supply-chain attestation | hobby projects |
| **ISO 27001** | belongs to an organization seeking certification | individual crates, though Annex A controls map the same way |

Declare the outcome in the plan file header:

```
**Compliance**: gdpr-pii, soc2          # in-scope framework ids, comma separated
**Compliance**: none — no personal data, no card data, library only
```

Framework ids the renderer understands: `soc2`, `pci-dss`, `gdpr-pii`, `hipaa`, `eu-cra`,
`nist-ssdf`. Anything else is ignored with a warning.

---

## 2. The C-gates — technical controls the H-gates do not cover

The 41 H-gates are about *building safe software*. Compliance additionally asks *what data
you hold, who can reach it, and can you prove what happened*. Those are the C-gates,
appended in Phase 12. Full definitions in [CHECKLIST.md](CHECKLIST.md).

**When no framework is in scope, every C-gate is `N/A`** with that as the reason. They do
not drag a crate's score down for obligations it does not have.

---

## 3. Mapping — which gates satisfy which criteria

One control usually serves several frameworks; this is why the mapping is worth keeping
rather than re-deriving per audit.

### SOC 2 (Security TSC, and Availability where noted)

| Criterion | Gates |
|---|---|
| CC3.2 risk identification | H-01, H-02, C-01, C-02 |
| CC6.1 logical access | C-09 |
| CC6.6 boundary protection | H-19, H-33, C-03 |
| CC6.7 data in transit | C-03 |
| CC6.8 malicious software / integrity | H-07, H-08, H-09, H-10, H-12 |
| CC7.1 vulnerability detection | H-09, H-11, H-22, H-37 |
| CC7.2 monitoring + audit logs | C-07 |
| CC7.4 incident response | H-39, C-11 |
| CC8.1 change management | H-37, H-38, C-12 |
| CC9.2 vendor / subprocessor | H-10, H-13, C-10 |
| A1.2 availability commitments | H-18, H-26, H-27, C-13 |

### PCI DSS v4.0

| Requirement | Gates |
|---|---|
| 3.3 mask/never store sensitive auth data | C-08 |
| 3.5 stored account data unreadable | C-04 |
| 3.6 / 3.7 key management | C-05, H-34 |
| 4.2 strong crypto in transit | C-03, H-34, H-35 |
| 6.2 secure development | H-15, H-16, H-18, H-19 |
| 6.3.2 third-party component inventory | H-07, H-08, H-09, H-12 |
| 7 need-to-know access | C-09 |
| 10.2 audit trails | C-07 |
| 11.3 vulnerability scanning | H-09, H-26, H-27 |
| 12.5.1 asset/data inventory | C-01 |

### GDPR / PII

| Article | Gates |
|---|---|
| Art 5 data minimisation, integrity | C-01, C-06, C-08 |
| Art 6 / 9 lawful basis, special category | C-01 (documents what is processed) |
| Art 17 erasure | C-06 |
| Art 25 data protection by design | H-01, C-02, C-09 |
| Art 28 processors / subprocessors | C-10 |
| Art 30 records of processing | C-01, C-02 |
| Art 32 security of processing | H-20, H-34, H-35, C-03, C-04, C-05, C-07, C-09 |
| Art 33 breach notification (72h) | C-11, H-39 |

### HIPAA (Security Rule technical safeguards)

| Safeguard | Gates |
|---|---|
| §164.312(a) access control | C-09 |
| §164.312(b) audit controls | C-07 |
| §164.312(c) integrity | H-07, H-12, C-04 |
| §164.312(e) transmission security | C-03 |

### EU CRA (Cyber Resilience Act)

| Duty | Gates |
|---|---|
| Annex I secure-by-default | H-04, H-05, H-15, H-33 |
| Annex I vulnerability handling | H-09, H-39, C-11 |
| Art 13 SBOM + documentation | H-12, C-14 |
| Art 14 exploited-vulnerability reporting | C-11, H-40 |

### NIST SSDF (SP 800-218)

| Practice | Gates |
|---|---|
| PO.5 secure build environment | H-03, H-04, H-06 |
| PS.1 protect code integrity | H-38, C-12 |
| PS.3 provenance / archive | H-12, H-32, C-14 |
| PW.4 reuse well-secured components | H-08, H-09, H-10, H-13 |
| PW.7 / PW.8 review + test | H-15, H-22, H-23, H-26, H-28 |
| RV.1 vulnerability identification | H-09, H-27, H-40 |

---

## 4. Reading the rendered row

```
| SOC 2 | in scope | 8 / 14 | 🗓 |
```

- **Denominator** = mapped gates that are in tier and not `N/A` for this unit.
- **Numerator** = those with status `Completed`.
- **✅** all met · **🗓** some `Scheduled` · **⬜** work outstanding · **·** out of scope.
- ✅ means *every technical control this audit maps to that framework is evidenced*. It
  does not mean audited, certified, or attested. The block says so on its own line.
