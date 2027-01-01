+++
title = "The stack, with the traps"
order = 1
summary = "Every dependency decision with features, code that compiles against the published crates, and the mistake each choice prevents: mID, SpaceDB, media, AI, the allocator, compression, JSON, CSV, UI chrome, crypto, tunnels, and how to check what exists."
+++

The table in `SKILL.md` §1 is the summary. This page is the detail. Version numbers are
deliberately absent: `cargo add <crate>` writes today's newest compatible requirement, and
`Cargo.lock` records what you built.

**Version policy, in one place.** Requirements are floors or caret ranges, never an `=` pin and
never an upper bound. A git dependency points at a release tag, never a branch and never a bare
commit; list the tags with `gh api repos/<owner>/<repo>/tags --jq '.[].name'`. A fork also carries
upstream's tags, and those hold upstream's code: take the fork's own release tag (the JSON fork's
are `rusty_json_turbo-v<x.y.z>`, §8). The one floor with a reason: rusty_alloc 0.4.0 or later (§5).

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
- Up to mid-verify 0.2.1, its dependency tree reached `ring` (through `mid-issuer`, `kms-client`
  and `reqwest`), so building it needed a C compiler. From 0.3.0, `mid-issuer` takes `kms-client`
  without its `http` feature and none of them arrive; a crate that turns that feature back on
  brings them with it. `newinternet check` reports that as a known upstream issue rather than
  your mistake.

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
`rusty_jbig2`; documents `rusty_pdf_core`; graphics `rusty_svgtree`, `rusty_raster`, `rusty_icc`;
OpenEXR `rusty_exr`. Each crate's entry in `crates.md` says how well it fits, what was measured and
how, and where an established alternative is still better.

**NVIDIA hardware encode.** `rusty_nvenc` drives NVENC (H.264, HEVC, AV1) with no C headers, no
bindgen and no `-sys` crate; its streams are byte-identical to FFmpeg's nvenc encoders at matched
settings. It needs an NVIDIA GPU and driver, and nothing falls back to software. At a light, steady
load the driver drops the GPU to low clocks and each frame takes several times longer:
`rusty_nvpower` (Windows) sets the driver's "prefer maximum performance" mode for your program.
Call it before the first GPU device exists.

**PDF: `rusty_pdf_core`.** `cargo add rusty_pdf` installs a stranger's crate. Ours reads objects
and cross-reference tables, repairs a broken xref, decrypts (RC4, AES-128, AES-256), decodes every
stream filter, walks the page tree, extracts text, edits and saves. The image filters go through
the house crates (`rusty_jpeg`, `rusty_jpx`, `rusty_jbig2`, `rusty_tiff`), each behind a default
feature (`dct`, `jpx`, `jbig2`, `ccitt`) that a build reading only objects can turn off. It is
`forbid(unsafe_code)` and builds for wasm32. Hostile input returns an error or a bounded result:
every stream decode takes a byte cap, and nothing is allocated from a number in the file before it
is checked.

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
entry says where it is behind. It is the one exception to "a second tensor type", and only as a
separate `mylodon serve` process behind your seam over HTTP: it has tensor code of its own, so
never link its `mylodon-*` crates into a deliverable. `emptyhand-cli` is an agent harness that
runs against a local model or a hosted one. It gives the model a shell with no approval prompt, so
run it in a folder or container you can afford to lose.

**Ternary models need no card.** `ffai-minerva` runs BitNet b1.58 models, whose weights are only -1,
0 or +1, on an ordinary CPU and in a browser, and gives the same tokens for the same file on every
device. `minerva-server` answers llama-server's `/completion` API, so it fits behind the same seam.
The weight format is its own crate, `rusty_ternary`. An adapter belongs to the base model it was
trained on: ship the two together.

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

The patch resolves to a shim in that repository, a package named `zlib-rs` at 0.6.9 that
re-exports rusty_zlib. Take the newest `v*` tag from the repository; do not copy one from a
document.

Traps (gate `house-zlib` reads the resolved build):
- **A patch to the package name `rusty_zlib` is silently ignored.** `[patch]` matches on the
  package name and the dependent's version requirement; patch `zlib-rs`. Verify with
  `cargo tree -e normal,features -i rusty_zlib`: it must print rusty_zlib under the git `zlib-rs`.
  Cargo does not warn when a patch does not match.
- **If you also depend on `rusty_zlib` directly, patch it to the same tag**, or Cargo links two
  copies.
- **A `[patch]` binds only the workspace that declares it.** A library you publish still gives its
  users upstream zlib-rs; to reach them, depend on `rusty_zlib` directly and drop flate2.
- **Check the SIMD path.** `rusty_zlib::simd_path()` reports what a build reaches (`"avx2"`,
  `"neon"`, `"scalar"`, ...). Assert it in a test.
- **Its output is byte-identical to zlib-ng, not to miniz_oxide, fdeflate or madler zlib.** An
  encoder pinned to another library's bytes changes output when you swap the backend. The opt-in
  compat modes give those bytes back: `miniz-compat` (miniz_oxide 0.8.9; port by swapping the path
  prefix `miniz_oxide::` for `rusty_zlib::compat::miniz::`; 0.9's output differs),
  `fdeflate-compat` (fdeflate 0.3.7; keep the same chunking of `write_data` calls) and
  `madler-compat` (madler zlib 1.3.2, which is what CPython's `zlib`, `gzip` and `zipfile` use).
  Decoders can be swapped freely.
- **Bytes can depend on the output space per call,** as in zlib. For golden files, keep the call
  pattern of the writer you are matching.
- **Under `forbid(unsafe_code)`, use `Inflate::decompress_vec` and `Deflate::compress_vec`**, which
  have flate2's semantics; zero-filling a buffer instead cost rusty_tiff 101 ms against 26 ms on
  1,024 one-row strips (from the repository's `HOUSE.md`).

The opt-in dense level table (`LevelTable::Dense`, or the `dense-levels` feature) compresses
smaller and is still faster than miniz_oxide, per the repository's README. Its output is not
zlib-ng-identical and may change between releases, so it is a binary's choice, never a library's.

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

**Treat P-256, X25519 and Ed25519 as weak today**, not from some later cutover. In December 2026 the
NSA asked for the move to be accelerated. So the classical half of every pair is P-384, both halves
stay (the post-quantum code is young, and a break of one half then opens nothing), and long-lived
roots get a third signature that does not rest on lattices.

| Job | Use | During the transition | Never, in new code |
|---|---|---|---|
| Key establishment (envelopes, sealed messages, key wraps) | **ML-KEM-1024** (`ml-kem`) | A hybrid with ECDH P-384 in HPKE (the `MLKEM1024-P384` KEM of draft-ietf-hpke-pq), HKDF-SHA-384, AES-256-GCM | X25519, P-256 ECDH, ML-KEM-768 or X-Wing (secure, but not CNSA 2.0), RSA key transport |
| Signatures | **ML-DSA-87** (`ml-dsa`), with a distinct context string per use | ML-DSA-87 **and** ECDSA P-384 (ES384), both required, kept as a pair. An existing P-256 signature is something you still read, never something you write beside the new one | Ed25519, P-256 ECDSA, RSA-2048, FN-DSA (its signing uses floating point) |
| Software and firmware signing | **ML-DSA-87**, which CNSA 2.0 approves "in any use case, including signing firmware and software" | Verify with two independent implementations (RustCrypto `ml-dsa` and `aws-lc-rs`) and accept only if both agree. LMS (`lms-signature`, SP 800-208; SHA-256/192 recommended) is also allowed, but its keys are stateful: a key restored from a backup can sign with a one-time key twice | Ed25519 alone |
| Long-lived roots (a release key, the start of an identity) | The pair above **and SLH-DSA-SHA2-256s** (`slh-dsa`), all required. CNSA 2.0 does not list SLH-DSA; here it is an addition, never a replacement | Keep these signers offline | SLH-DSA on anything signed often: it is slow, and a signature is 29,792 bytes |
| Threshold secrets and recovery | **Shamir** secret sharing, each share sealed with the hybrid KEM | | Pairing-based (BLS12-381) threshold encryption |
| Hashing in new formats | **SHA-384 or SHA-512**, HKDF-SHA-384, HMAC-SHA-384 | | SHA-256 in a new signed format |
| TLS | **TLS 1.3 only**, the `MLKEM1024` group or a P-384 hybrid per RFC 10024, listed first | `X25519MLKEM768` for peers that offer nothing better: not CNSA 2.0, but far better than a classical group | TLS 1.2, P-256 or X25519 on their own, finite-field DH, and rustls's bare `ring::default_provider()`: it has no post-quantum group, and is deprecated since rustls 0.23.48 for that reason |
| Classical interim (CNSA 1.0) | P-384, RSA-3072, SHA-384, AES-256 | Roots of trust and certificates: P-384 or RSA-3072 | P-256, RSA-2048, AES-128 |

The sizes are what break first:

| | Public key | Signature or ciphertext |
|---|---|---|
| ML-KEM-1024 | 1,568 B | 1,568 B ciphertext |
| ML-KEM-1024 + P-384 hybrid | 1,665 B | 1,665 B |
| ML-DSA-87 | 2,592 B | 4,627 B, about 6.2 KB in base64 |
| ML-DSA-87 + ES384 pair | 2,689 B | 4,723 B |
| SLH-DSA-SHA2-256s | 64 B | 29,792 B |

The rules:

1. **Confidentiality first.** Move anything that seals a long-lived secret to the hybrid KEM
   before starting on signatures. If every key derives from one root secret, protect every path
   that carries that root first.
2. **Hybrid, and stay hybrid.** The RustCrypto post-quantum crates state that they have not been
   independently audited. Pair ML-KEM-1024 with P-384 and ML-DSA-87 with ES384, and verify
   ML-DSA-87 with a second implementation. Do not plan a step that drops the P-384 half.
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
7. **A post-quantum TLS group does not need aws-lc.** rustls's own groups live in its aws-lc
   provider, but a provider is a list of key-exchange groups and you can put one in front. iroh
   does: its QUIC crate `noq-proto` has a pure-Rust `X25519MLKEM768` on RustCrypto's `ml-kem`.
   `aws-lc-rs` keeps one stated reason, as the second ML-DSA implementation. No liboqs. Some
   clients build their own TLS and ignore the provider your program installed, so check what is
   negotiated.
8. **Measure what is left.** Count the negotiated TLS group, the envelope versions and the
   signature types at every endpoint. A cutover is finished when the classical-only count is
   zero. The advisory calls this live detection of residual weak cryptography.
9. **iroh: 1.7 or later.** Its default feature `tls-ring-ml-kem` negotiates `X25519MLKEM768`. Two
   traps: `Builder::empty()` sets no crypto provider, compiles, and then fails at run time (start
   from `presets::Minimal`); and with `default-features = false` you must list `tls-ring-ml-kem`
   yourself. Endpoint ids are still Ed25519, so where it matters, authenticate the peer in your own
   protocol too.

### Regex, XML, CSV, erasure coding, time

- **`rusty_expressions`**: Oniguruma's syntax (look-around, backreferences) in Rust, `no_std` and
  wasm32. Use the `regex` crate when you do not need those features; never `onig_sys`.
- **`rusty_xml`**: libxml2's features (parse, SAX, XPath, validation) with no C.
- **`rusty_csv`**: CSV with borrowed fields. Give it `Limits` for anything a user uploads, so one
  hostile line cannot eat your memory. No headers or type guessing; that is your code's job. The
  CSV section below has the rest.
- **`rusty_erasure`**: Reed-Solomon. If you are storing data, use `spacedb-durability` instead,
  which already places and repairs shards on top of it.
- **`rusty_time-api`** plus the `rtimed` daemon: NTPv4 with NTS (authenticated time). Use it where
  "whose clock?" is a security question: capability expiry, sign-in skew. Not `rusty_time`.

### CSV: rusty_csv, before the `csv` crate

`rusty_csv` is a byte-level RFC 4180 reader with borrowed fields (`Reader` over `&[u8]`,
`StrReader` over `&str`, `read_owned` for records you keep), plus `decode_text`,
`sniff_delimiter` and field quoting. Its README measures 1.33-2.05x the `csv` crate on borrowed
fields and 1.08-1.46x on owned records. No `unsafe`, no C, no dependencies in the default build,
and wasm32 with every feature.

- **Bound hostile input with `Limits`** (`max_input_bytes`, `max_records`, `max_fields`,
  `max_field_bytes`). Nothing is quadratic. `Limits::unlimited()` is for trusted files only.
- **To reproduce pandas' splitting**, set `Dialect`'s `delimiter`, `quote`, `doublequote` and
  `escape` to what you pass pandas, and `blank_lines: BlankLines::SkipWhitespace` for its default
  `skip_blank_lines=True`. pandas pads ragged rows to the widest row; rusty_csv does not.
- **It does not raise where pandas does.** An unterminated quote, or an escape as the last byte,
  is kept as data. If you need pandas' errors, check the final record yourself.
- **Compressed input:** the `gzip` (rusty_zlib) and `zstd` (rusty_zstd) features, off by
  default. `decompress_auto` detects by magic bytes or extension and stops a decompression bomb at
  the byte limit.
- **No headers, no type inference, no serde.** Those belong to the caller.

### Binary encoding: rusty_bincode

Repository: github.com/Remade-With-Rust/rusty_bincode. `cargo add rusty_bincode`, with
`--features serde` for serde types.

For frames between your own programs, caches and stored records. **Not for a public API:** browsers
and third parties get JSON. It continues bincode, which is no longer developed, in the same format:
`config::standard()` is bincode 2's default and `config::legacy()` is bincode 1's, so stored data
stays readable. It is a fork of oxicode; from either, follow `MIGRATION.md` in its repository and
try it on real stored data before you switch.

- **The format goes by position.** Every field must be written: a field left out by
  `skip_serializing_if` is an error, and `#[serde(tag)]`, `untagged`, `flatten` and
  `serde_json::Value` cannot work. A type that is JSON outside and binary inside needs a second form
  for the binary side.
- **There is no version in the bytes.** Adding, removing or reordering a field breaks older readers.
  Put a version or tag byte in front of anything you store or send between versions of your app.
- **Decode other people's bytes with a limit:** `config::standard().with_limit::<N>()`.

### JSON: rusty_json_turbo, installed by patch

`rusty_json_turbo` is serde_json with byte-identical output (gated against upstream in the same
process on every commit) and modest, honestly measured speed-ups. Its package is
`rusty_json_turbo` but its **library is still named `serde_json`**, so no `use` line changes. It
must reach every crate in the build, so it goes in **one table in the workspace root**:

```toml
[patch.crates-io]
serde_json = { git = "https://github.com/Remade-With-Rust/rusty_json_turbo", tag = "rusty_json_turbo-v<x.y.z>" }  # newest release tag
```

**The tag must be one of the fork's own release tags, `rusty_json_turbo-v<x.y.z>`.** The
repository also carries `v1.0.<n>` tags. Those mirror upstream serde_json releases and contain no
shim, so a patch at one of them installs upstream serde_json from git, and the build looks
patched. The patch works because, at a release tag, the repository holds a shim
(`crates/serde_json-shim`): a package named `serde_json` that re-exports the fork. List the
release tags, newest last, with
`gh api repos/Remade-With-Rust/rusty_json_turbo/git/matching-refs/tags/rusty_json_turbo-v --jq '.[].ref' | sed 's#.*/##' | sort -V`.

Then run `cargo update -p serde_json`, and verify. **The verification is not the edit, it is these
two checks**:

```bash
cargo tree -i serde_json            # must show the rusty_json_turbo?tag=rusty_json_turbo-v... source
grep -A1 'name = "rusty_json_turbo"' Cargo.lock   # must find a rusty_json_turbo package
```

The shim and upstream share the version number (1.0.151 at rusty_json_turbo-v0.3.3), so the version
cannot tell them apart: check the source and the lockfile.

Four ways this goes wrong, all caught by gate `house-json`; run both checks above as well:

| Symptom | Cause | Fix |
|---|---|---|
| `warning: patch ... was not used in the crate graph` | the lockfile pins a newer upstream than the fork's tag, or your requirement asks for one | `cargo update -p serde_json`; keep your own requirement at `"1"` |
| your calls use the fork, axum's do not, and a `Value` will not cross between them | you renamed the dependency (`package = "rusty_json_turbo"`) instead of patching | use the `[patch]` table |
| a committed patch points at someone's local folder | a local path override written into a tracked config file | use `cargo --config 'patch.crates-io.serde_json.path="..."'` for local experiments |
| `cargo tree` shows the fork's git URL, but `Cargo.lock` has no `rusty_json_turbo` package and nothing is faster | the tag is a `v1.0.<n>` tag, which holds upstream serde_json | patch at a `rusty_json_turbo-v<x.y.z>` tag, then `cargo update -p serde_json` |

### SSH: the russh fork

github.com/Remade-With-Rust/russh is upstream russh with one change: a pure-Rust `rustcrypto`
backend, so an SSH client or server builds with no ring, no aws-lc and no C. The work is on branch
`rustcrypto-backend` and has no release tag yet, which collides with the tag-only rule. Ask for a
tag before depending on it; until one exists, a `rev` pin needs its reason stated in the PR.

### Templates you did not write: the minijinja fork

Upstream `minijinja` is fine for templates you wrote. A template from a file you did not write (a chat
template inside a downloaded model, a user's theme) can double a string until memory runs out, and
upstream's fuel does not stop that, because it counts instructions and not bytes.
github.com/Remade-With-Rust/minijinja adds `set_size_limit`, a limit per thread, and `overflowed()`,
which tells you a render was cut short; never use such a result. Take it as a `[patch.crates-io]` so
every copy in your build gets it. Like russh it has no release tag of ours yet (branch
`v2.24-size-limit`), so a `rev` pin needs its reason in the PR.

### Tunnels: rusty_wires (experimental)

Repository: github.com/Remade-With-Rust/rusty_wires, published as seven crates. MIT OR Apache-2.0.
**Experimental:** its README says not to protect anything with it yet, and nobody outside has
reviewed it.

| You want | Add |
|---|---|
| A tunnel inside your own program | `rusty_wires_engine`: peers, timers, key changes, roaming. It owns no socket, interface, clock or thread; you feed it packets and the time |
| Only the protocol (handshake, sessions, cookies, replay window) | `rusty_wires_proto`, `no_std` |
| A Linux interface on the command line | `cargo install rusty_wires`, then `rusty-wires wg0` and the real `wg`, or `rusty-wires wg ...` |
| WireGuard configuration files, or the control socket | `rusty_wires_conf` |
| The post-quantum key agreement alone | `rusty_wires_pq` (ML-KEM-1024 beside P-384) |

**When to reach for it.** It is for IP traffic between machines: a site link, a private network,
traffic through routers you do not trust. For streams and messages between two of your own
programs use iroh, and for a web service use rustls; neither needs a tunnel underneath.

**Post-quantum.** Two rusty_wires agree on a second key inside the tunnel and hold packets until it
is in use. The default, `prefer`, can be forced down to ordinary WireGuard by someone who drops
packets, so **where you own both ends, say `require`**: `--post-quantum require`, or
`RUSTY_WIRES_POST_QUANTUM=require` for `wg-quick`. Peers are still identified by X25519, which the
CNSA 2.0 rules above count as weak: it protects what is recorded today, not a tunnel set up after a
quantum computer exists. State that in the PR.

**Traps.**
- `wg-quick` uses a userspace program only where the kernel's WireGuard module is **not** loaded.
  Where it is, it silently uses the kernel's, and nothing is post-quantum. Start `rusty-wires wg0`
  yourself and check `rusty-wires status`.
- An ordinary WireGuard at the other end costs a one-second wait, once, before the first packet.
- **Never read or port the Linux kernel's WireGuard source into it: that is GPL-2.0.** The
  published protocol and wireguard-go (MIT) are the references. "WireGuard" is a registered
  trademark: it names the protocol, never our project.

**Speed** (two dual-core Cortex-A53 routers, from its README): one TCP stream level with the
kernel's WireGuard, four streams received at the kernel's speed, four sent 21% behind. The README
carries the current figures, the losing ones included.

### Supply chain: Deputy

`cargo install deputy-cli`. It takes the full dependency tree, downloads every crate into a vault
you own, verifies hashes, flags a re-published version with different bytes, and gates what
reaches production. Stand it up before your first production build.

### What exists: check before you build

The public repositories on 2027-01-01 (97). The list moves; re-check it.

- Infrastructure: `mid`, `sovereign-id` (JavaScript), `spacedb`, `rusty_alloc`,
  `rusty_alloc_default`, `deputy`, `rusty_json_turbo` (the serde_json fork), `rusty_zstd`,
  `rusty_zlib` (the zlib-rs fork), `rusty_erasure`, `rusty_time`, `rusty_expressions`,
  `rusty_xml`, `mata-oem-sidecar`.
- Data and documents: `rusty_bincode` (bincode's format, a fork of oxicode), `rusty_csv`, `rusty_pdf` (the crate is `rusty_pdf_core`).
- Media: `remade_ffmpeg_rs`, `rusty_png`, `rusty_jpeg`, `rusty_gif`, `rusty_flac`, `rusty-opus`,
  `rusty_h264`, `rusty_h265`, `rusty_av2d`, `rusty_av2f`, `rusty-av1-toolkit` (publishes
  `rusty_av1d` and `rusty_av1e`), `rusty_dds`.
- Published from inside `remade_ffmpeg_rs`, with no repository of their own: `rusty_aac`,
  `rusty_mp3`, `rusty_vorbis`, `rusty_vp9`, `rusty_webp`, `rusty_tiff`, `rusty_jpx`,
  `rusty_jbig2`, `rusty_image`, `rusty_icc`, `rusty_svgtree`, `rusty_raster`, `rusty_exr`,
  `rusty_nvenc`, `rusty_nvpower`.
- AI: `FFAI`, `mercury`, `carmenta`, `diana`, `argus`, `emptyhand` (the agent harness), `mylodon`
  (a GGUF model server for NVIDIA GPUs), `rusty_ternary` (the BitNet b1.58 weight format;
  `ffai-minerva`, which runs such models, is published from `FFAI`).
- UI chrome: `thoth`, `rusty_symbols`, `rusty_tokens`, `rusty_a11y`.
- Networking and streaming: `rusty_wires` (WireGuard), `starfire` (a Sunshine/GameStream client;
  the crate is `starfire-protocol`, which pulls `ring`, C and assembly, through `rcgen`'s default
  features).
- Devices: the `rusty_esp_*` family (ESP32): `rusty_esp_core`, `rusty_esp_arduino`,
  `rusty_esp_audio`, `rusty_esp_dsp`, `rusty_esp_image`, `rusty_esp_iroh`, `rusty_esp_mid`,
  `rusty_esp_sense` (Wi-Fi channel-state sensing), `rusty_esp_signal` and `rusty_esp_video`.
  `kairos` and the `rusty_rtos_*` family (FreeRTOS remade): `rusty_rtos_core` (the shared
  vocabulary: ticks, priorities, handles, the port and heap seams), `rusty_rtos_kernel`,
  `rusty_rtos_port`, `rusty_rtos_heap`, `rusty_rtos_backoff`, `rusty_rtos_json`,
  `rusty_rtos_mqtt`, `rusty_rtos_sntp`, `rusty_rtos-capi` (the FreeRTOS C ABI), `rusty_rtos_control` and `rusty_rtos_demo` (the
  FreeRTOS standard demo tasks, remade as the conformance corpus).
- Apps: the Freehold desktop apps, pure Rust, each with a CLI and MCP: `freehold-docs` (word
  processor), `freehold-grid` (spreadsheet), `freehold-deck` (slides), `freehold-pdf`,
  `freehold-photo`, `freehold-light` (photo library and RAW), `freehold-film` (video editor),
  `freehold-sound` (multitrack audio), `freehold-vector`, `freehold-design` (page layout),
  `freehold-fig` (interface screens), `freehold-effect` (motion graphics), `freehold-ani`
  (animation), `freehold-cad` (2D drafting), `freehold-solid` (parametric 3D), `freehold-texture`
  (texture painting) and `freehold-material` (procedural materials). Beside them:
  `freehold-craft-libs` (the crates they share), `freehold-brandkit` (brand assets), and five
  build mirrors, not apps: `freehold-mirror-craft-i18n`, `freehold-mirror-craft-libs`,
  `freehold-mirror-egui`, `freehold-mirror-winit` and `freehold-mirror-winprint`.
- Forks: `candle`, `serde`, `tokenizers` (Oniguruma swapped for `rusty_expressions`), `russh`
  (RustCrypto backend), `minijinja` (a per-thread size limit, so an untrusted template cannot
  exhaust memory).
- Not part of the stack: `space-sdk-turbocharged`, an unofficial fork of a game's telemetry viewer.
- This playbook: `building-the-new-internet` (the `newinternet` crate), and `.github`.

```sh
gh repo list Remade-With-Rust --limit 300 --json name,description,visibility
curl -s -A inventory-check "https://crates.io/api/v1/crates?q=rusty_&per_page=100"
```

Crates published from inside a bigger repository (the image and audio crates from remade_ffmpeg_rs,
for example) never appear in a repository list, so search crates.io too. Most of them are layers of
a family, listed here by pattern rather than one by one: `rff-codec` and `rff-format` with their
`rff-codec-*` and `rff-format-*` crates (one per codec and container, under `remade-ffmpeg`), `spacedb-*` (the layers under `spacedb-sdk`,
`spacedb-console` and `spacedb-sim` among them), `deputy-*` (under `deputy-cli`), `rusty_xml-*`
(the parser, reader, writer, tree, SAX, XPath, validation and HTML layers under `rusty_xml`),
`rusty_time-*` (under `rusty_time-api`), `rusty_erasure-*`, `rusty_h264-*` (encoder, decoder,
common, accel), `rusty_h265-accel`, `rusty_json_turbo-accel` and `rusty_json_turbo-alloc`, the rest
of the `rusty_esp_*` crates (the `-core` and `-esp` halves, `rusty_esp_alloc`, `rusty_esp_rtos`,
the iroh bridge and host), the rest of the `rusty_rtos_*` crates (the `-core` halves, a port per
chip family, `rusty_rtos_alloc`) and `rusty_rtos-capi-core`, the `emptyhand-*` family and the seven
`rusty_wires_*` crates. One crate there is a republish rather than a remake:
`rustls-rustcrypto-gated` is n0-computer's feature-gated branch of rustls-rustcrypto, published
unchanged and not maintained here, so an ESP32 build can select P-256 alone. If something does what
you were about to write, use it; if it almost does, open an issue on its repository.
