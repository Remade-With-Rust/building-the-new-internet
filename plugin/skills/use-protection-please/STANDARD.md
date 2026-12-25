# The recursive hardening standard

**Status**: living document. No unit reaches `v1.0.0` until it passes every applicable
gate.
**Version**: 1.0
**Applies to**: every crate, binary, library and tool in the portfolio — codecs, media
pipelines, P2P, identity, offline inference, and the tooling around them.

> **Portfolio-neutral by construction.** Wherever this document says "the portfolio",
> substitute the org or repo group being audited. Nothing below depends on a specific
> product name; the gate IDs (`H-01` … `H-41`, defined in [CHECKLIST.md](CHECKLIST.md))
> are the stable interface.

Gate IDs appear in brackets throughout, e.g. **[H-08]**, so a finding here can be
recorded in a plan file without re-deriving the mapping.

---

## 0. Philosophy and non-negotiables

A memory-safe language eliminates entire bug classes by construction. That is the floor,
not the ceiling. Real compromise still arrives through:

- `unsafe` blocks and FFI boundaries
- logic bugs, integer overflow, and panics that become DoS
- supply-chain attacks (malicious or compromised dependencies)
- side channels (timing, cache, power)
- misconfiguration of the runtime environment
- incomplete threat models

**Core principles**

1. **Defense in depth** — every layer assumes the layer above it failed.
2. **`unsafe` is a liability** — minimize, isolate, document, prove, or remove.
3. **The supply chain is the attack surface** — every dependency is untrusted until audited.
4. **Recursive** — hardening is never finished. After each pass: re-measure, re-threat-model, deepen.
5. **`v1.0.0` is a security gate, not a feature gate.** Shipping early is a security regression.
6. **Measurable** — every technique has a concrete pass/fail criterion or a coverage metric.

The process is deliberately heavy. Apply it **proportionally**: critical-path code
(parsers, crypto, network, codecs) receives the full treatment; pure utility helpers
receive the `all`-tier subset. That is what the tier column in the registry encodes.

---

## 1. Threat modeling — mandatory first step **[H-01, H-02]**

Before hardening a single line:

**Assets** — user data (media, keys, identity material, model weights); availability (DoS
resistance for codecs, nodes, inference); integrity of outputs (correct decoding, correct
signatures); confidentiality of secrets; the portfolio's reputation.

**Adversaries** — remote network attackers (malicious packets, crafted media);
local attackers with limited privilege (side channel, process injection); supply-chain
actors (compromised authors, typosquatting, build-system attacks); insiders and
compromised developer machines; future quantum-capable adversaries for long-lived keys.

**Method** — lightweight STRIDE plus an attack tree, per unit:

| Threat | Example | Mitigation direction |
|---|---|---|
| Spoofing | Fake peer identity in a P2P mesh | Strong identity, mutual auth |
| Tampering | Maliciously crafted bitstream | Fuzzing + bounds checks |
| Repudiation | Unsigned releases | Signed commits, auditable builds |
| Information disclosure | Key leaked via panic or log | Zeroization, no secrets in logs |
| Denial of service | Resource exhaustion in a decoder | Resource limits, timeouts, bounded alloc |
| Elevation of privilege | Decoder → RCE via `unsafe` | Minimize `unsafe`, sandbox |

Document it in `docs/threat-model.md` (or a `SECURITY.md` section) and **link it from the
README**. Revisit after every major feature or dependency change.

---

## 2. Toolchain **[H-03 – H-06]**

**Pin it.** Stable, or nightly with an explicit date. `rust-toolchain.toml`, committed:

```toml
[toolchain]
channel = "1.8x.0"          # or "nightly-2026-0x-xx"
components = ["rustfmt", "clippy", "rust-src", "llvm-tools-preview"]
targets = ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"]
profile = "minimal"
```

Prefer tier-1 targets for security-critical binaries. Never rely on the developer default.

**Committed `.cargo/config.toml`** with hardening defaults:

```toml
[build]
rustflags = ["-C", "force-frame-pointers=yes", "-C", "debuginfo=1"]

[target.'cfg(all())']
rustflags = [
    "-C", "link-arg=-Wl,-z,relro,-z,now",   # full RELRO
    "-C", "link-arg=-Wl,--as-needed",
]

[profile.release]
overflow-checks = true      # keep the checks in release
lto = "thin"                # "fat" for final releases
codegen-units = 1
panic = "abort"             # binaries only; libraries stay unwind-safe
strip = "symbols"
```

**Tools**, installed once per developer and baked into the CI image:

```bash
rustup component add clippy rustfmt miri llvm-tools-preview rust-src
cargo install cargo-audit cargo-deny cargo-geiger cargo-outdated \
              cargo-vet cargo-crev cargo-auditable cargo-cyclonedx \
              cargo-fuzz honggfuzz cargo-careful cargo-semver-checks \
              cargo-bloat cargo-tree cargo-modules
```

Editors: clippy on save, `checkOnSave.command = "clippy"`, workspace lints denying
`unsafe` wherever possible.

---

## 3. Supply chain **[H-07 – H-14]**

The highest-risk surface in most projects.

**Lockfile [H-07]** — always commit `Cargo.lock`, libraries included, or document why not.
**The lockfile is the reproducibility record, not the manifest.** Manifest requirements are
floors or caret ranges — never `=` exact pins and never upper bounds, which freeze a crate
below its fixes and, under `0.x`, below every later minor. `cargo add` / `cargo update` take
the latest; the review happens on the **lockfile diff** (`cargo update` is a reviewed commit,
never a silent side effect). A floor is stated only with a reason, e.g. a release below which
the crate is unsound.

**Policy [H-08]** — `deny.toml` at the workspace root, enforced in CI with
`cargo deny check`:

```toml
[advisories]
vulnerability = "deny"
unmaintained  = "warn"
yanked        = "deny"
notice        = "warn"

[licenses]
unlicensed = "deny"
allow = ["MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause",
         "BSD-3-Clause", "ISC", "Zlib", "0BSD", "Unicode-3.0", "CC0-1.0", "MPL-2.0"]
confidence-threshold = 0.8

[bans]
multiple-versions = "warn"
wildcards = "deny"            # a git dep with no `version` counts as `*` -- give it one
allow-wildcard-paths = true   # unpublished workspace path deps
highlight = "all"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
# Every git source, listed explicitly. Each such dependency points at a RELEASE TAG:
#   foo = { git = "https://github.com/<org>/foo", tag = "vX.Y.Z", version = "X.Y.Z" }
# never `branch = ...` and never a bare `rev = ...`; Cargo.lock records the commit.
allow-git = []
```

**Scanning [H-09]** — `cargo audit --deny warnings`. Run both audit and deny; they are
complementary, not redundant.

**Audit trail [H-10]** — `cargo vet init`, import trusted audit sets (Mozilla, Google,
Bytecode Alliance), then `cargo vet`. Every new dependency is either covered by an
imported audit or receives an explicit `cargo vet certify` with criteria. `cargo-crev`
adds a peer-review web of trust for the crates that matter most.

**Unsafe inventory [H-11]** — `cargo geiger --all-features`. Track the unsafe-lines ratio
over time; any increase needs justification.

**SBOM [H-12]** — `cargo cyclonedx --format json` and/or `cargo auditable build --release`
(then `cargo audit bin target/release/<bin>`). Publish with every release.

**Other controls [H-13, H-14]** — prefer dependencies that `forbid(unsafe_code)`; avoid
crates pulling large unaudited C; `cargo tree -i <crate>` to explain why a dependency is
present; git deps point at a **release tag** (`tag = "vX.Y.Z"`, plus a `version` so the
wildcard check passes) — not a branch, which moves under you, and not a bare commit, which no
reviewer can read as a release — with the source listed in `allow-git`; `cargo vendor` for
air-gapped or high-assurance builds; `cargo outdated` reviewed on a schedule with a bot plus human approval.

---

## 4. Code level **[H-15 – H-21]**

**Lints [H-15]**, at the workspace level:

```toml
[lints.rust]
unsafe_code = "deny"        # or "warn" + a single dedicated module
missing_docs = "warn"
unused_must_use = "deny"

[lints.clippy]
all      = { level = "deny",  priority = -1 }
pedantic = { level = "warn",  priority = -1 }
nursery  = { level = "warn",  priority = -1 }
cargo    = { level = "warn",  priority = -1 }

unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
indexing_slicing = "warn"        # prefer .get()
arithmetic_side_effects = "warn"
```

**Unsafe discipline [H-16]** — when `unsafe` is unavoidable:

1. **Isolate** it in a small, documented module.
2. **`// SAFETY:`** on every block, explaining why the invariants hold.
3. **Encapsulate** — expose only safe abstractions callers cannot misuse into UB.
4. **Minimize** — exhaust the safe alternatives first.
5. **Audit** — changes need two reviewers plus a Miri and Kani pass.
6. **Track** — `UNSAFE.md` lists every block, its purpose, and its last audit date.

Never: `mem::forget` (use `ManuallyDrop` + explicit drop), `Box::leak` without extreme
justification, raw pointer arithmetic without a bounds proof, `transmute` across differing
sizes or niches.

**Arithmetic [H-17]** — `overflow-checks` on in release; explicit `checked_*` /
`saturating_*` / `wrapping_*` where overflow is expected; `NonZero*` where zero is invalid;
explicit width checks for protocol fields.

**Errors [H-18]** — no `unwrap`/`expect` on any path reachable from untrusted input; typed
errors implementing `std::error::Error`; never panic on untrusted input. `panic = "abort"`
for final binaries; libraries stay unwind-safe.

**Input [H-19]** — every external byte is hostile. Parser combinators or validated
newtypes over ad-hoc slicing. Strict conformance with graceful failure for media formats.
`#[serde(deny_unknown_fields)]`; never deserialize untrusted data through a format that
permits arbitrary construction.

**Secrets [H-20]** — `zeroize`/`zeroize_derive` on all key material; `secrecy` for
higher-level types; no secret at any log level; constant-time handling in crypto paths.

**Concurrency [H-21]** — prefer message passing and ownership transfer to shared mutable
state. `unsafe` plus threads requires a data-race proof (Miri, TSan). Watch `Mutex`
poisoning footguns.

---

## 5. Static analysis beyond the linter **[H-22]**

`cargo-modules` / `cargo-depgraph` to prune structure; rust-analyzer diagnostics treated as
first-class; MIRAI-style abstract interpretation where mature; Semgrep or custom rules for
project-specific invariants ("never call X with untrusted Y"); periodic Rudra-style pattern
sweeps for known unsafe soundness bugs. Run on every PR.

---

## 6. Dynamic analysis **[H-23 – H-25]**

**Miri [H-23]**

```bash
cargo +nightly miri test --all-features
MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-symbolic-alignment-check" cargo +nightly miri test
```

Run on every change touching `unsafe` or complex ownership. Aim for 100% of unit tests
under Miri for pure-Rust crates.

**Sanitizers [H-24]** — nightly plus `-Zbuild-std`:

```bash
RUSTFLAGS="-Zsanitizer=address" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu
RUSTFLAGS="-Zsanitizer=memory"  cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu
RUSTFLAGS="-Zsanitizer=thread"  cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu
```

Also CFI (`-Zsanitizer=cfi`), ShadowCallStack / SafeStack where supported.

**cargo-careful [H-25]** — `cargo careful test`, for the extra debug assertions and runtime
checks.

---

## 7. Fuzzing and properties **[H-26 – H-29]**

**Coverage-guided fuzzing [H-26, H-27]** — `cargo-fuzz` (libFuzzer) as primary:

```bash
cargo fuzz init
cargo +nightly fuzz run <target> -- -max_total_time=3600
```

Seed the corpus with valid and near-valid inputs. Use dictionaries for structured formats.
Run with ASan by default. Minimize and archive every crashing input. Short runs in CI plus
long campaigns on dedicated machines. `honggfuzz` as a second mutation strategy.

**Property testing [H-28]** — `proptest` for round-trips, invariants, and "never panics on
any byte slice".

**Mutation and differential [H-29]** — `cargo-mutants` measures whether the tests actually
catch faults. For re-implementations (pure-Rust vs a reference C codec), feed both the same
inputs and assert identical output or a controlled, documented difference.

---

## 8. Formal verification **[H-30]**

For the highest-value, smallest-surface modules only — parsers, crypto primitives, state
machines, allocation-free hot paths.

| Tool | Strength | Best for |
|---|---|---|
| **Kani** | Bounded model checking, largely automatic | Memory safety, overflow, panic-freedom of `unsafe` modules |
| **Creusot** | Deductive verification (Pearlite specs) | Functional correctness of pure algorithms |
| **Verus** | Specs + proof in Rust-like syntax | Systems code with complex invariants |
| **Prusti** | Separation-logic style | Ownership-heavy code |
| **Flux** | Refinement types | Numeric bounds, preconditions |

Start with Kani proofs of "no panic / no UB" on `unsafe` modules; add functional contracts
for the most critical pure functions; keep proofs in CI even if only a subset runs per PR.

```rust
#[cfg(kani)]
#[kani::proof]
fn verify_decode_no_panic() {
    let data: [u8; 1024] = kani::any();
    let _ = decode(&data); // must not panic or cause UB
}
```

---

## 9. Build and binary hardening **[H-31, H-32]**

Linux flags: full RELRO, `noexecstack`, PIE, frame pointers, overflow checks, `panic=abort`,
symbol strip. Verify with `checksec` / `hardening-check` / `readelf` — RELRO full, NX yes,
PIE yes, no executable stack.

Windows: set process mitigation policies at startup (ASLR, strict handle checks, dynamic
code restriction) via `win_mitigations` or equivalent.

Auditable builds: `cargo auditable build --release`; record the exact toolchain, flags, and
dependency tree; `SOURCE_DATE_EPOCH` and deterministic settings for release artifacts.
Strip production symbols; prefer multi-stage builds producing distroless or scratch images.

---

## 10. Runtime privilege **[H-33]**

Even a perfect binary runs with reduced privilege.

**Linux** — Landlock (allow-list files and network) via the `landlock` crate after startup;
seccomp-bpf syscall filtering (`seccompiler`); dropped capabilities; user namespaces; never
root in production containers.

**Design for it** — avoid shared `/tmp`; open every required file early, then lock down;
pass only the descriptors or handles needed (capability-oriented design).

**Containers** — distroless or scratch, read-only rootfs, no-new-privileges, CPU/memory/PID/FD
limits.

**macOS / Windows** — App Sandbox, process mitigations, Job Objects.

---

## 11. Cryptography **[H-34 – H-36]**

- **RustCrypto, pure Rust, by default** — Argon2id for key derivation, AES-256-GCM
  (authenticated, per-entry, random 96-bit nonce) at rest. It builds for every target
  including `wasm32` with no C toolchain. `aws-lc-rs` or `ring` (C/assembly cores) only
  with the reason stated in the PR — e.g. a FIPS-validated module is contractually
  required. Never roll your own.
- 256-bit symmetric keys; SHA-512 / SHAKE256 / BLAKE3 for hashing where appropriate.
- Constant-time comparison (`subtle`) for every secret equality check.
- Zeroize on drop; no secret-dependent branches or memory accesses in crypto paths.
- Plan the post-quantum migration (hybrid KEMs) for long-lived keys.
- Never implement a custom primitive without a formal-verification and audit plan.

---

## 12. CI/CD, release, and operations **[H-37 – H-41]**

**Per PR** — `cargo fmt --check`; `cargo clippy -- -D warnings` under the hardened policy;
`cargo test` including doc-tests; `cargo deny check`; `cargo audit`; `cargo vet`; Miri on
the relevant packages; short fuzz runs plus regression of past crashers. Nightly or
scheduled: the full sanitizer matrix and long fuzzing. Pin action versions; least-privilege
tokens.

**Release** — signed tags and commits (Sigstore, GPG, or SSH); SBOM and provenance
(SLSA-style); binary attestation; a changelog that calls out security-relevant changes; a
coordinated disclosure process in `SECURITY.md`.

**Monitoring** — subscribe to the ecosystem advisory feed; re-run the full suite quarterly
at minimum; dependency bot with human review; track the geiger score, unsafe-block count,
and fuzz coverage as a trend.

---

## 13. The recursive loop

```
1. Threat-model the unit or the change
2. Apply the relevant techniques from §2–§11
3. Measure (tests, fuzz coverage, geiger, audit status, proofs)
4. Fix findings
5. Re-measure
6. Deepen (more proofs, more fuzz targets, tighter policies)
7. Document residual risk
8. Only when residual risk is accepted -> allow the version bump toward 1.0.0
```

**New unit** — start with §1 + §3 + §4 (threat model, dependencies, lints). Add fuzzing and
Miri early. Formal methods and full sandboxing come once the surface stabilizes.

**Existing unit joining the portfolio** — run the full audit, produce the gap analysis
(that is the plan file), build a prioritized roadmap with milestones, and do not call it
1.0.0 until the roadmap is complete.

---

## 14. The v1.0.0 gate

A unit ships `1.0.0` only when **every** criterion below holds, or a criterion carries a
written, time-bounded residual-risk acceptance from the project lead.

| # | Criterion | Evidence | Gates |
|---|---|---|---|
| 1 | Threat model documented and reviewed | `docs/threat-model.md` | H-01 |
| 2 | `cargo deny check` + `cargo audit` clean, or justified | CI logs | H-08, H-09 |
| 3 | `cargo vet` coverage complete | `supply-chain/` | H-10 |
| 4 | Workspace clippy policy clean | CI | H-15 |
| 5 | No undocumented `unsafe`; isolated and SAFETY-commented | Review + `UNSAFE.md` | H-16 |
| 6 | All tests pass under Miri | CI | H-23 |
| 7 | Fuzz targets on critical parsers; no open crashers | Corpus + CI | H-26, H-27 |
| 8 | Overflow checks enabled in release | `Cargo.toml` | H-05 |
| 9 | Binary hardening applied and verified | `checksec` output | H-31 |
| 10 | Secrets zeroized; no secret logging | Review | H-20 |
| 11 | SBOM published with the release | Release assets | H-12 |
| 12 | `SECURITY.md` with a disclosure process | Repo root | H-39 |
| 13 | Residual risks listed and accepted | The plan file | H-41 |
| — | Lockfile committed (precondition for 2 and 3) | `git ls-files` | H-07 |
| — | No `unwrap` on untrusted paths (DoS precondition) | Review | H-18 |

---

## 15. Tooling matrix

| Concern | Primary | Secondary / advanced |
|---|---|---|
| Known vulnerabilities | cargo-audit, cargo-deny | cargo-vet, cargo-crev |
| Unsafe inventory | cargo-geiger | manual `UNSAFE.md` |
| UB detection | Miri | ASan, MSan, Kani |
| Fuzzing | cargo-fuzz | honggfuzz, OSS-Fuzz |
| Properties | proptest | Kani, Creusot |
| Formal proofs | Kani | Creusot, Verus, Prusti |
| Binary hardening | RUSTFLAGS + linker | win_mitigations, checksec |
| Runtime sandbox | landlock, seccomp | containers, capabilities |
| SBOM / auditability | cargo-cyclonedx, cargo-auditable | SLSA provenance |
| Lint / style | clippy (pedantic) | rust-analyzer, Semgrep |

---

## Appendix A — CI skeleton

```yaml
name: Hardening gate
on: [push, pull_request]
jobs:
  harden:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy, rustfmt
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --check
      - run: cargo clippy --all-targets --all-features -- -D warnings
      - run: cargo install cargo-deny && cargo deny check
      - run: cargo install cargo-audit && cargo audit
      - run: cargo test --all-features
      # matrix jobs: Miri, sanitizers, fuzz regression
      - name: Hardening table is current
        run: python tools/render_hardening_table.py --all --root . --check
```

The last step is what keeps the README tables honest: a plan file edited without
re-rendering fails the build.

> **Vendor the renderer to use it in CI.** The skill lives in `~/.claude/skills`, which a
> CI runner cannot see. Copy `scripts/render_readme_table.py` into the repo (e.g.
> `tools/render_hardening_table.py`) and commit it — it is stdlib-only Python 3.8+ with no
> imports outside the standard library, so the copy is the whole dependency. Re-copy it
> when the skill's version changes; the plan-file format is the contract between them.

---

## Appendix B — Residual risk register

Lives in each unit's `docs/plans/use-protection-please.md`:

| ID | Risk | Likelihood | Impact | Mitigation status | Accepted by | Review date |
|---|---|---|---|---|---|---|
| R-001 | | | | | | |

---

**End of the standard.** Version it, review it, improve it recursively. When a new
technique becomes production-ready, add it here, add its gate to
[CHECKLIST.md](CHECKLIST.md) with the **next free ID**, append the row to
[templates/use-protection-please.md](templates/use-protection-please.md), and re-apply to
every existing unit. Never renumber.
