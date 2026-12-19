+++
title = "The stack, with the traps"
order = 1
summary = "Every dependency decision with features, code that compiles against the published crates, and the mistake each choice prevents: mID, SpaceDB, media, AI, the allocator, compression, JSON, UI chrome, crypto, and how to check what exists."
+++

The table in `SKILL.md` §1 is the summary. This page is the detail. Version numbers are
deliberately absent: `cargo add <crate>` writes today's newest compatible requirement, and
`Cargo.lock` records what you built.

**Version policy, in one place.** Requirements are floors or caret ranges, never an `=` pin and
never an upper bound. A git dependency points at a release tag (`tag = "vX.Y.Z"`), never a branch
and never a bare commit; find the newest with `gh api repos/<owner>/<repo>/tags --jq '.[0].name'`.
The one floor with a reason: rusty_alloc 0.4.0 or later (§5).

**Rust in every part**: the app, the service, the tooling and the build scripts; WebAssembly for
browsers. A dependency that drags in a C or C++ build breaks cross-compiling, `wasm32` and the
safety story at once. Treat it as a defect with a stated reason, not a convenience.

## 1. Identity and access: mID

Repository: github.com/Remade-With-Rust/mid. MIT OR Apache-2.0.

A user's identity is a keypair they hold on their own device, not a row in your database. They
hand your server a token signed by their key; you verify it **entirely locally**, with no call to
MATA or anyone else.

| Crate | Use it for |
|---|---|
| `mid-verify` | **Start here.** The server side: four checks (genesis self-signature, roster chain, head-roster membership, JWS signature) as a pure function with no I/O. |
| `mid-signin` | A drop-in kit around it for axum servers: nonces, anchoring, rollback detection, routes. |
| `mid-issuer` | The wallet side: mints the self-issued sign-in token. Useful in tests (see the lesson). |
| `mata-sign` | Sign any content as a `did:mata`, verifiable offline by anyone. |
| `mata-cap` | One capability model (`Capability`, `Caller`, `authorize`) so every service gates the same way. |
| `mata-identity` | The user-owned keypair, the `did:mata` root. |

```rust
use mid_verify::{verify_mid_response, VerifyConfig};

let config = VerifyConfig {
    expected_audience: "https://notes.example".into(), // your origin, exactly; must equal the token's `aud`
    expected_nonce: nonce_you_issued,                   // single use, issued by your server
    max_iat_skew_secs: 120,
    now_unix_secs: now,                                 // you supply the clock; verify stays pure
};
let verified = verify_mid_response(&jwt, &config)?;
// verified.did                 the stable user id: your primary key for this person
// verified.genesis_roster_hash record on first sight; it must never change for this DID
// verified.current_version     record the highest seen per DID
verified.check_rollback(last_seen_version)?;           // stops a stolen device replaying an old roster
```

**What you do not build:** a client id, redirect-URI allowlists, a `/token` back channel, a key
endpoint, a resolver call, password reset or a session table for passwords. The token carries
what it needs, and the DID *is* the public key.

**Traps** (gate `mid-verify-hygiene` catches the first two):
- Skipping `check_rollback` leaves stolen-device replay open. It is one line.
- `expected_audience` must be your real origin. A wildcard is a sign-in bypass.
- The nonce must be single-use and issued by your server. A reused nonce turns a captured token
  into a login.
- As of mid-verify 0.2.1, its dependency tree reaches `ring` (through `mid-issuer`, `kms-client`
  and `reqwest`), so building it still needs a C compiler. `newinternet check` reports that as a
  known upstream issue rather than your mistake.

## 2. Storage: SpaceDB, and only SpaceDB

Repository: github.com/Remade-With-Rust/spacedb. MIT OR Apache-2.0. `cargo add spacedb-sdk`.

Local-first and CRDT-native: data lives on the device, works offline, and replicas converge when
they meet. Every access is gated by a signed, scoped, expiring, revocable capability, for people
and for AI agents alike. No connection string, no server, no network needed to start.

**Never** ad-hoc JSON files as a store, SQLite compiled from C (`rusqlite`, `libsqlite3-sys`), or
a cloud database as the record of truth. Each is a single blob, a C build, or a data centre the
mesh does not have. (Gate `no-database-client`.)

```rust
use spacedb_sdk::{Capability, CrdtType, Database, Identity, Ops, Outcome, Schema, Scope,
                  SignedCapability, StrongResult, Tier};

// 1. Open an offline-first local replica for this device.
let mut db = Database::open(Identity::generate("did:mata:laptop")?);

// 2. Each field picks its CRDT type AND its consistency tier.
db.define(
    Schema::new("profile")
        .field("bio",          CrdtType::Text,     Tier::Convergent) // merges automatically
        .field("display_name", CrdtType::Register, Tier::Convergent)
        .field("visits",       CrdtType::Counter,  Tier::Convergent)
        .field("username",     CrdtType::Register, Tier::Strong),    // globally unique
);

// 3. The owner grants a capability: scoped, expiring, budgeted.
let owner = Identity::generate("did:mata:owner")?;
db.register_identity(&owner)?;
let cap = Capability::grant(owner.did().clone(), "did:agent:assistant",
        Scope::Collection("profile".into()), Ops::READ | Ops::WRITE)?
    .with_expiry(1_702_592_000)
    .with_budget(1_000_000);          // without a budget, writes fail with OverBudget
let mut session = db.session(SignedCapability::sign(cap, &owner)?);

// 4. Write offline. Every operation returns what it actually achieved.
let outcome = db.put_register(&mut session, "profile", "display_name", "Ada")?;
assert_eq!(outcome, Outcome::Local);  // durable here, converging outward

// 5. Strong tier when you mean it: unique, or it refuses cleanly.
match db.claim_unique(&mut session, "profile", "username", "ada")? {
    StrongResult::Committed      => { /* yours */ }
    StrongResult::Rejected(_)    => { /* taken */ }
    StrongResult::Unavailable(_) => { /* no quorum right now: never a divergent commit */ }
}

// 6. Sync two replicas with no server: export, carry the bytes, import.
let update = laptop.export("profile");
phone.import("profile", &update)?;
```

**Pick the tier on purpose.** `Convergent` for anything that can merge (text, counters, sets).
`Causal` for anything a user must see their own write of. `Strong` only for global uniqueness: it
can return `Unavailable` during a network split, and that is the feature.

**The layers**, each published separately and each a seam an operator fills: `spacedb-store`
(encrypted key-value), `spacedb-crdt`, `spacedb-replica` (`Transport`), `spacedb-durability`
(`ShardStore`), `spacedb-access`, `spacedb-query` / `spacedb-vector`, `spacedb-consistency`,
`spacedb-meter` (`Settlement`).

**Traps.**
- `spacedb-sdk`'s default `rusty-alloc` feature installs rusty_alloc as the program's allocator.
  An app that declares its own allocator must set `default-features = false`, and a library must
  always do so: Cargo features add up across the whole build, so a library that keeps the default
  makes the choice for every app downstream. (Gates `allocator-in-binary`,
  `library-installs-allocator`.)
- `spacedb-sdk` depends on `blake3`, whose build script compiles C and assembly unless its `pure`
  feature is on. Add `blake3 = { version = "1", features = ["pure"] }` to your own dependencies
  (Cargo merges features across the build). `newinternet check` tells you when it is needed.
- Export a collection only after it has been written; an empty export is rejected on import.

## 3. Media: remade-ffmpeg and the codec crates

Repository: github.com/Remade-With-Rust/remade_ffmpeg_rs. Apache-2.0.

Decode, encode, transcode, mux and probe audio and video, rebuilt in Rust with no FFmpeg C
libraries. It covers a subset of FFmpeg's codecs: check its codec table first.

```toml
[dependencies]
remade-ffmpeg = "<what cargo add writes>"   # code says `use rff::...`
```

`cargo add remade-ffmpeg`, never `cargo add rff`. The `ffmpeg` / `ffprobe` command-line tools are
the `rff-cli` package. Its default build uses the AV1 assembly, which needs `nasm`; install with
`--no-default-features` for a Rust-only build (slower AV1, identical output).

When you need one format, take its crate instead of the facade: `rusty_aac`, `rusty_mp3`,
`rusty-opus`, `rusty_flac`, `rusty_vorbis`, `rusty_h264`, `rusty_h265` (decode),
`rusty_vp9`, `rusty_av1d` / `rusty_av1e`, `rusty_av2d`; images `rusty_png`, `rusty_jpeg`,
`rusty_gif`, `rusty_webp`, `rusty_tiff`, `rusty_image`, `rusty_dds`; PDF filters `rusty_jpx`,
`rusty_jbig2`; documents `rusty_pdf_core`; graphics `rusty_svgtree`, `rusty_raster`, `rusty_icc`.
Each crate's entry in `crates.md` says how well it fits, what was measured and how, and where an
established alternative is still better.

For untrusted input: `rusty_tiff`, `rusty_jpx` and `rusty_jbig2` take a `Limits`; `rusty_svgtree`
bounds depth, canvas and filter work through its options. Check other crates' limits before
handing them uploads.

## 4. AI: FFAI, and the two-layer rule

Repository: github.com/Remade-With-Rust/FFAI. Published on crates.io.

OCR (`ffai-carmenta`), speech recognition and synthesis (`ffai-mercury`), object detection
(`ffai-diana`) and captioning (`ffai-argus`), in Rust on candle, with no Python runtime and no
ONNX Runtime. Add `ffai-core` and only the engines you use; the `-wasm` crates run each engine in
a browser.

**candle and mistral.rs are layers, not alternatives.** mistral.rs is built on candle. Use
mistral.rs for language-model serving (paging, quantisation, sampling, constrained decoding, tool
calling) behind **one seam you own**, so swapping the engine is one file. Use candle for
everything else (OCR, speech, detection, embeddings). `candle-core`, `candle-nn` and
`candle-transformers` move in lockstep: mixing minor versions is a type error (gate
`candle-lockstep`).

**Never** llama.cpp, Ollama, ONNX Runtime, torch, or a second tensor type. Local inference is the
default; sending a user's data to a remote model is that user's explicit, per-user choice.

**Two house pieces sit beside that seam.** `mylodon` serves GGUF models on NVIDIA cards behind an
OpenAI-compatible API, so your seam can talk to it over localhost; it is young, and its catalogue
entry says where it is behind. `emptyhand-cli` is an agent harness that runs against a local model
or a hosted one. It gives the model a shell with no approval prompt, so run it in a folder or
container you can afford to lose.

**State the C caveats; never paper over them.** candle's `cuda` and `metal` features pull
CUDA/Metal tooling, a knowing exception. And native candle builds have pulled `onig_sys` (a C
regex engine) through the `tokenizers` crate, so never claim "no C" for a candle build without
running `newinternet check` on it.

## 5. The allocator: rusty_alloc

Repository: github.com/Remade-With-Rust/rusty_alloc. MIT.

A pure-Rust rebuild of mimalloc's design. No C, a permissive licence, and it runs on
`wasm32-unknown-unknown`. Adopt it for the safety posture, not for speed: a double free **stops
the program** instead of handing the same memory to two owners. On a node you do not own, a
visible crash is the safe failure; treat that abort as a bug to fix, never a check to disable.

```rust
// src/main.rs of every binary, exactly once
#[global_allocator]
static GLOBAL_ALLOC: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;
```

**The law: declare it exactly once, in the binary, never in a library.** A library that declares
it forces the choice on every program that uses it, and two such libraries cannot be linked
together. In a workspace with several binaries, a small seam crate (say `my-app-alloc`) can hold
the dependency and any startup configuration, and each binary names `my_app_alloc::Alloc`.
`rusty_alloc_default` is a ready-made seam.

The published evidence is **parity**: instruction counts at or below mimalloc's on real programs,
below jemalloc's. Never claim a speed or memory win without a measurement (`performance.md` §2).
The `secure` feature (guard pages, encrypted free lists; about 4-7% more instructions, per the
project) is for services that take untrusted input.

## 6. Compression: rusty_zstd and rusty_zlib

`rusty_zstd`: Zstandard (RFC 8878), levels -7 to 22, dictionaries, seekable frames, multiple
threads, no dependencies. **Never** `zstd`/`zstd-sys` (C), `lz4-sys` or C brotli.

```rust
let packed   = rusty_zstd::compress(&bytes, 3)?;
let restored = rusty_zstd::decompress(&packed)?;
```

What you may claim: its README reports encode speed close to C zstd and decode at 0.42-0.86x of
C's on large inputs, with output about 1.8% larger at level 3. Do not claim it is faster than C.

**Compress, then encrypt, and keep secrets in their own frame.** Ciphertext does not compress.
Compressing attacker-influenced data in the same frame as a secret leaks the secret through the
compressed size.

`rusty_zlib` is the house fork of zlib-rs, with output byte-identical to zlib-ng. Under flate2 it
is one patch line in the workspace root:

```toml
[dependencies]
flate2 = { version = "1", default-features = false, features = ["zlib-rs"] }

[patch.crates-io]
zlib-rs = { git = "https://github.com/Remade-With-Rust/rusty_zlib", tag = "<newest v-tag>" }
```

Traps: a patch to the package name `rusty_zlib` is silently ignored (patch `zlib-rs`); a `[patch]`
binds only the workspace that declares it; verify with `cargo tree -i zlib-rs`. Gate `house-zlib`
reads the resolved build.

## 7. UI chrome: thoth, or the split crates

`rusty_symbols` (glyph constants, so source files stay ASCII and render the same everywhere),
`rusty_tokens` (semantic CSS custom properties like `--rt-color-fg`; override in CSS) and
`rusty_a11y` (labelled glyphs and ARIA live regions as HTML strings). `thoth` combines all three
and is used **by git at a release tag**, because `thoth` on crates.io is someone else's crate.
All of them default-install rusty_alloc; set `default-features = false` if your app declares its
own allocator.

## 8. The rest of the ladder

### Crypto: never roll it

| Concern | Use | Never |
|---|---|---|
| Key derivation | Argon2id | PBKDF2, bcrypt, raw hashes |
| Encryption at rest | AES-256-GCM, per item, random 12-byte nonce | ECB/CBC, unauthenticated modes, reused nonces |
| Primitives | RustCrypto, the default for every primitive | OpenSSL or libsodium bindings; `ring` / `aws-lc-rs` only with a stated reason |
| TLS | rustls | native-tls / openssl-sys where rustls fits |

### Post-quantum: build to CNSA 2.0

The target is the NSA's Commercial National Security Algorithm Suite 2.0, as summarized in the
appendix of the NSA Cybersecurity Advisory "Immediate Actions to Push Toward Post-Quantum"
(PP-26-4956, December 2026; CNSS Policy 15, March 2025). CNSA 2.0 is required only for national
security systems. Build to it anyway: it is the strictest public profile, and meeting it answers
the question for every buyer who asks.

A quantum computer that can run Shor's algorithm recovers the private key behind every elliptic
curve public key (P-256, P-384, Ed25519, X25519, BLS12-381) and factors RSA. Anything encrypted to
such a key today can be recorded now and opened later. A signature can only be forged once the
machine exists. So key establishment moves first, and signatures second.

| Job | Use | During the transition | Never, in new code |
|---|---|---|---|
| Key establishment (envelopes, sealed messages, key wraps) | **ML-KEM-1024** (`ml-kem`) | A hybrid with ECDH P-384 in HPKE (the `MLKEM1024-P384` KEM of draft-ietf-hpke-pq), HKDF-SHA-384, AES-256-GCM | X25519, P-256 ECDH, ML-KEM-768 or X-Wing (secure, but not CNSA 2.0), RSA key transport |
| Signatures | **ML-DSA-87** (`ml-dsa`), with a distinct context string per use | ML-DSA-87 beside the existing classical signature, both required, until every verifier requires ML-DSA-87 | Ed25519, P-256 ECDSA, RSA-2048, FN-DSA (its signing uses floating point) |
| Software and firmware signing | **ML-DSA-87**, which CNSA 2.0 approves "in any use case, including signing firmware and software" | Verify with two independent implementations (RustCrypto `ml-dsa` and `aws-lc-rs`) and accept only if both agree. LMS (`lms-signature`, SP 800-208; SHA-256/192 recommended) is also allowed, but its keys are stateful: a key restored from a backup can sign with a one-time key twice | Ed25519 alone |
| Threshold secrets and recovery | **Shamir** secret sharing, each share sealed with the hybrid KEM | | Pairing-based (BLS12-381) threshold encryption |
| Hashing in new formats | **SHA-384 or SHA-512**, HKDF-SHA-384, HMAC-SHA-384 | | SHA-256 in a new signed format |
| TLS | **TLS 1.3 only**, rustls with the **aws-lc** provider, the `MLKEM1024` group; a hybrid where one is needed, per RFC 10024 | Classical or smaller hybrid groups only for peers not yet upgraded, removed at cutover | TLS 1.2, P-256 or X25519 on their own, finite-field DH. rustls's `ring` provider has no ML-KEM |
| Classical interim (CNSA 1.0) | P-384, RSA-3072, SHA-384, AES-256 | Roots of trust and certificates: P-384 or RSA-3072 | P-256, RSA-2048, AES-128 |

The sizes are what break first:

| | Public key | Signature or ciphertext |
|---|---|---|
| ML-KEM-1024 | 1,568 B | 1,568 B ciphertext |
| ML-KEM-1024 + P-384 hybrid | 1,665 B | 1,665 B |
| ML-DSA-87 | 2,592 B | 4,627 B, about 6.2 KB in base64 |

The rules:

1. **Confidentiality first.** Move anything that seals a long-lived secret to the hybrid KEM
   before starting on signatures. If every key derives from one root secret, protect every path
   that carries that root first.
2. **Hybrid until audited.** The RustCrypto post-quantum crates state that they have not been
   independently audited. Pair ML-KEM-1024 with P-384, and verify ML-DSA-87 with a second
   implementation, until that changes. Both choices stay CNSA-compliant.
3. **One seam crate.** Application code never calls `ml-kem` or `ml-dsa` directly. One library
   crate owns the primitives, the HPKE construction, and the key-derivation labels, with the
   labels frozen in a test vector file.
4. **Readers before writers.** Ship the ability to read a new envelope or signature format to
   every device before anything writes it. Keep old formats readable.
5. **Budget the bytes.** A token carrying an ML-DSA-87 signature is several kilobytes. Keep it
   out of headers, cookies (4 KB) and query strings: exchange it once, in a request body, for a
   small HMAC-SHA-384 ticket bound to one service. Check every frame size limit a post-quantum
   payload crosses.
6. **Use the published construction.** Never invent a combiner or a parameter set. Follow the
   RFC or draft, and cross-test against an independent implementation (`hpke-rs` has the
   `MlKem1024P384` HPKE KEM).
7. **`aws-lc-rs` has a stated reason here.** rustls's post-quantum key exchange lives in its
   aws-lc provider, and aws-lc is the second ML-DSA implementation. Everything else stays
   RustCrypto. No liboqs.
8. **Measure what is left.** Count the negotiated TLS group, the envelope versions and the
   signature types at every endpoint. A cutover is finished when the classical-only count is
   zero. The advisory calls this live detection of residual weak cryptography.

### Regex, XML, CSV, erasure coding, time

- **`rusty_expressions`**: Oniguruma's syntax (look-around, backreferences) in Rust, `no_std` and
  wasm32. Use the `regex` crate when you do not need those features; never `onig_sys`.
- **`rusty_xml`**: libxml2's features (parse, SAX, XPath, validation) with no C.
- **`rusty_csv`**: CSV with borrowed fields. Give it `Limits` for anything a user uploads, so one
  hostile line cannot eat your memory. No headers or type guessing; that is your code's job.
- **`rusty_erasure`**: Reed-Solomon. If you are storing data, use `spacedb-durability` instead,
  which already places and repairs shards on top of it.
- **`rusty_time-api`** plus the `rtimed` daemon: NTPv4 with NTS (authenticated time). Use it where
  "whose clock?" is a security question: capability expiry, sign-in skew. Not `rusty_time`.

### JSON: rusty_json_turbo, installed by patch

`rusty_json_turbo` is serde_json with byte-identical output (gated against upstream in the same
process on every commit) and modest, honestly measured speed-ups. Its package is
`rusty_json_turbo` but its **library is still named `serde_json`**, so no `use` line changes. It
must reach every crate in the build, so it goes in **one table in the workspace root**:

```toml
[patch.crates-io]
serde_json = { git = "https://github.com/Remade-With-Rust/rusty_json_turbo", tag = "v1.0.<n>" }  # newest tag
```

Then run `cargo update -p serde_json`, and verify. **The verification is not the edit, it is this
command**, which must name the fork's git source:

```bash
cargo tree -i serde_json
```

Three ways this goes wrong, all caught by gate `house-json`:

| Symptom | Cause | Fix |
|---|---|---|
| `warning: patch ... was not used in the crate graph` | the lockfile pins a newer upstream than the fork's tag, or your requirement asks for one | `cargo update -p serde_json`; keep your own requirement at `"1"` |
| your calls use the fork, axum's do not, and a `Value` will not cross between them | you renamed the dependency (`package = "rusty_json_turbo"`) instead of patching | use the `[patch]` table |
| a committed patch points at someone's local folder | a local path override written into a tracked config file | use `cargo --config 'patch.crates-io.serde_json.path="..."'` for local experiments |

### Tunnels: rusty_wires (experimental)

WireGuard in pure Rust: `cargo install rusty_wires` for a Linux interface, or
`rusty_wires_engine` to run a tunnel inside your own program. Nobody outside has reviewed it yet,
so do not protect anything with it today. Between two of your own programs use iroh, and for a web
service use rustls; neither needs a tunnel underneath.

### Supply chain: Deputy

`cargo install deputy-cli`. It takes the full dependency tree, downloads every crate into a vault
you own, verifies hashes, flags a re-published version with different bytes, and gates what
reaches production. Stand it up before your first production build.

### What exists: check before you build

```sh
gh repo list Remade-With-Rust --limit 300 --json name,description,visibility
curl -s -A inventory-check "https://crates.io/api/v1/crates?q=rusty_&per_page=100"
```

Crates published from inside a bigger repository (the image and audio crates from
remade_ffmpeg_rs, for example) never appear in a repository list, so search crates.io too. If
something does what you were about to write, use it; if it almost does, open an issue there.
