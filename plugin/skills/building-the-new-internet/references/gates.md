# Gates

<!-- Generated from content/ by `UPDATE_GENERATED=1 cargo test`. Edit the source file, not this one. -->

`newinternet check [path]` runs every mechanical gate and prints PASS, FAIL, WARN or SKIP with a one-line fix. `--json` and `--sarif` give the same result to agents and code scanning. The manual gates are printed as a checklist, because no machine can decide them.

A project can state an exception with a reason in `Cargo.toml`, which the check reports instead of failing:

```toml
[workspace.metadata.newinternet]   # or [package.metadata.newinternet]
allow-c = { ring = "pulled in by <crate>; tracked upstream at <link>" }
allow = { wasm32-builds = "a server binary; never runs in a browser" }
```

| Code | Gate | Kind | Severity | Playbook |
|---|---|---|---|---|
| NI001 | `no-c-toolchain` No C toolchain in the build | mechanical | error | G2 |
| NI002 | `name-traps` No crate whose crates.io name belongs to someone else | mechanical | error | G1 |
| NI003 | `allocator-in-binary` Every binary runs on rusty_alloc, declared once | mechanical | error | G4 |
| NI004 | `no-allocator-in-library` No library declares the allocator | mechanical | error | G4 |
| NI005 | `library-installs-allocator` Libraries leave the allocator to the app | mechanical | error | G4 |
| NI006 | `rusty-alloc-floor` rusty_alloc is at or above its safety floor | mechanical | error | G7 |
| NI007 | `house-json` JSON goes through the house serde_json fork, across the whole build | mechanical | warning | G5 |
| NI008 | `house-zlib` Deflate goes through the house zlib fork | mechanical | warning | stack |
| NI009 | `no-database-client` No database client and no connection string | mechanical | error | deploy |
| NI010 | `unsafe-has-safety-comment` Every unsafe block says why it is sound | mechanical | error | unsafe |
| NI011 | `unsafe-lint-posture` Packages deny unsafe code by default | mechanical | warning | unsafe |
| NI012 | `version-policy` Requirements are floors or caret ranges | mechanical | error | G7 |
| NI013 | `git-deps-at-tag` Git dependencies point at a release tag | mechanical | error | stack |
| NI014 | `lockfile-committed` Cargo.lock exists and is committed | mechanical | error | stack |
| NI015 | `candle-lockstep` candle crates move in lockstep | mechanical | error | stack |
| NI016 | `mid-verify-hygiene` Sign-in verification checks rollback and pins the audience | mechanical | error | deploy |
| NI017 | `license` Licensed MIT OR Apache-2.0 with both files | mechanical | warning | G10 |
| NI018 | `wasm32-builds` Every library builds for wasm32-unknown-unknown | mechanical, opt-in | error | G3 |
| NI101 | `supply-chain` Dependencies are vaulted and scanned | manual | error | G6 |
| NI102 | `current-versions` House crates are current | manual | error | G7 |
| NI103 | `ci-green` CI is green on the default branch | manual | error | G8 |
| NI104 | `publishes` A library packages cleanly | manual | error | G9 |
| NI105 | `honest-claims` Every claim in the README is measured | manual | error | G10 |
| NI106 | `service-shape` A service is ready to run on someone else's machine | manual | error | G11 |
| NI107 | `site-sealable` A static site is ready to seal | manual | error | G12 |
| NI108 | `per-entry-storage` Every stored item has its own key | manual | error | architecture |
| NI109 | `ops-before-buttons` Every feature is an op before it is a button | manual | error | architecture |
| NI110 | `compress-then-encrypt` Compress before encrypting, secrets in their own frame | manual | error | stack |
| NI111 | `real-topology-tests` Tests exercise the real deployment shape | manual | error | workflow |
| NI112 | `unsafe-miri` New unsafe code passes Miri | manual | error | unsafe |
| NI113 | `llm-seam` Language models sit behind one seam | manual | error | stack |
| NI114 | `no-panics-on-user-paths` No unwrap on a path a user can reach | manual | error | workflow |
| NI115 | `screens-work-for-people` Every screen was designed on purpose and works for people | manual | warning | design, ui |

## NI001 `no-c-toolchain`: No C toolchain in the build

A mesh node has no C compiler, and `wasm32` has none at all. A dependency that compiles C (a `-sys` crate, or a build script using `cc`, `cmake` or `bindgen`) breaks cross-compiling, browser builds and the memory-safety story at once.

The check walks every package your build can reach through normal and build dependencies, for every target, and names the chain that pulls each C crate in. Bindings that compile nothing (`windows-sys`, `js-sys`, `web-sys`, `linux-raw-sys`) are allowed. When a C crate arrives only through a house crate that has a known upstream issue, the check reports a warning instead of a failure, because your manifest cannot fix it.

**Fix:** Swap the crate for a pure-Rust one (`newinternet swap` suggests one), turn on the feature named above, or state the exception with a reason under [workspace.metadata.newinternet] allow-c.

## NI002 `name-traps`: No crate whose crates.io name belongs to someone else

Seven obvious names on crates.io belong to unrelated authors. `cargo add rff` gives you a fuzzy text selector, not the media toolkit, and the build succeeds, so nothing warns you. The check compares every registry dependency against that list.

**Fix:** Replace the dependency with the crate named above; `cargo add <the obvious name>` installs a stranger's crate.

## NI003 `allocator-in-binary`: Every binary runs on rusty_alloc, declared once

The allocator hands out memory to your whole program. rusty_alloc is pure Rust, and a double free makes it stop the program instead of quietly handing the same memory to two owners: on a machine you do not own, a visible crash is the safe failure.

A program may have exactly one global allocator, and it belongs in the binary, the thing you run. The check reads each binary's entry file. It passes when the binary declares rusty_alloc (directly or through a seam crate in your workspace), or when a dependency installs it through a default feature (for example `spacedb-sdk`). It fails when there is none, when it is a different allocator, or when there are two.

**Fix:** In each binary's main.rs add `#[global_allocator] static GLOBAL_ALLOC: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;` after `cargo add rusty_alloc-api`; if a dependency already installs one, keep only one.

## NI004 `no-allocator-in-library`: No library declares the allocator

A library that picks the allocator forces that choice on every program that uses it, and two such libraries can never be linked into one program. The check looks for `#[global_allocator]` in library source files (everything under the library's `src/` except binaries).

**Fix:** Move `#[global_allocator]` out of the library and into the binary that uses it (src/main.rs).

## NI005 `library-installs-allocator`: Libraries leave the allocator to the app

Some crates install rusty_alloc through a default feature, which is right for an app and wrong for a library: Cargo features add up across the whole build, so a library that keeps the default makes the choice for every app downstream, and an app that already has an allocator then fails to link. The check looks at library-only packages.

**Fix:** Add `default-features = false` to that dependency in the library's Cargo.toml.

## NI006 `rusty-alloc-floor`: rusty_alloc is at or above its safety floor

rusty_alloc 0.3.2 and earlier are unsound on every target; 0.4.0 fixed three use-after-free bugs. This is the one place the playbook states a version, and it states it as a floor: requirements must not admit anything older.

**Fix:** Run `cargo add rusty_alloc-api` to take the current release (and `cargo update`).

## NI007 `house-json`: JSON goes through the house serde_json fork, across the whole build

rusty_json_turbo is serde_json with the same API and the same output bytes, gated against upstream on every commit, and faster. It must reach every crate in the build, not only your own calls, so it is installed as one `[patch]` table in the workspace root.

Four traps the check catches. Renaming the dependency (`serde_json = { package = "rusty_json_turbo" }`) converts only your calls and leaves every other crate on upstream as a different type. A stale lockfile makes Cargo ignore the patch with only a warning. A patch that points at a local folder leaves serde_json off the fork in every other checkout. And the fork's repository also carries `v1.0.<n>` tags, which mirror upstream serde_json and hold no shim: a patch at one of them installs upstream from git while the source still names the fork, so the check warns when the patch's tag is not a `rusty_json_turbo-v<x.y.z>` tag, or when serde_json comes from the fork's git source and the build has no `rusty_json_turbo` package. The check reads the resolved graph (or `Cargo.lock` when the graph is unavailable), so it reports what the build really uses. It is a warning so it never blocks a first project; `newinternet check --strict` (and the CI action's strict mode) treats it as a failure, which is what a shipping app should aim for.

**Fix:** Add `[patch.crates-io] serde_json = { git = "https://github.com/Remade-With-Rust/rusty_json_turbo", tag = "rusty_json_turbo-v<newest>" }` to the workspace root (never a `v1.0.x` tag: those hold upstream serde_json), run `cargo update -p serde_json`, and confirm that `cargo tree -i serde_json` names that tag and `Cargo.lock` has a `rusty_json_turbo` package.

## NI008 `house-zlib`: Deflate goes through the house zlib fork

Anything that inflates or deflates (PNG, PDF, zip, gzip) should use rusty_zlib, the house fork of zlib-rs. Under flate2 that is one `[patch]` line on the `zlib-rs` package. A patch to the name `rusty_zlib` is silently ignored, which is why the check reads the resolved graph.

**Fix:** Use flate2 with `default-features = false, features = ["zlib-rs"]` and add `[patch.crates-io] zlib-rs = { git = "https://github.com/Remade-With-Rust/rusty_zlib", tag = "<newest tag>" }` to the workspace root.

## NI009 `no-database-client`: No database client and no connection string

On the New Internet there is no data centre to connect to: data lives encrypted on the devices and nodes near its owner. A Postgres URL or a SQL client crate means the app depends on a server that the mesh does not have, and that its users do not control. The check looks for database client crates in your manifests and for connection strings (`postgres://`, `mongodb://`, `DATABASE_URL` and so on) in your code and configuration.

**Fix:** Keep data in SpaceDB (`cargo add spacedb-sdk`, then `newinternet learn show sync-01`) and remove the client crate and the connection string.

## NI010 `unsafe-has-safety-comment`: Every unsafe block says why it is sound

`unsafe` tells the compiler "trust me": it stops checking, and you promise the code is still correct. The promise has to be written down where the next reader will see it, so every `unsafe { }` block and `unsafe impl` needs a `// SAFETY:` comment just above it (or on the same line). The check ignores comments and strings, so the word `unsafe` in prose does not count.

**Fix:** Put a `// SAFETY:` comment directly above each unsafe block or impl, stating the invariant that makes it sound; if you cannot state one, remove the unsafe.

## NI011 `unsafe-lint-posture`: Packages deny unsafe code by default

Most code never needs `unsafe`. Denying it by default means it can only appear where someone turned it back on deliberately, which keeps it in a few reviewed places.

**Fix:** Add `[lints.rust] unsafe_code = "forbid"` to the package (or `"deny"` at the workspace, lifted per crate on purpose).

## NI012 `version-policy`: Requirements are floors or caret ranges

An exact pin (`=1.2.3`) or an upper bound (`<2`) freezes a dependency while fixes, including security fixes, ship without you. The lockfile already records exactly what you built; the requirement in Cargo.toml should only say "this version or a compatible newer one".

**Fix:** Replace the requirement with the plain version `cargo add <crate>` writes (a caret range); `Cargo.lock` is what pins the build.

## NI013 `git-deps-at-tag`: Git dependencies point at a release tag

A branch moves under you; a bare commit says nothing about what it is. A tag is a named release a reviewer can read, and the lockfile still records the exact commit it resolved to. A `rev` pin is reported as a warning: acceptable only with a stated reason, for a repository that has no release tag yet.

**Fix:** Add `tag = "vX.Y.Z"` (the newest release tag: `gh api repos/<owner>/<repo>/tags --jq '.[0].name'`; for a fork, take its own release tag, not upstream's mirrored tags: the JSON fork's are `rusty_json_turbo-v<x.y.z>`, not `v1.0.<n>`) and remove `branch`.

## NI014 `lockfile-committed`: Cargo.lock exists and is committed

The lockfile is the record of exactly which version of every crate you built and tested. Without it, the same source builds differently next week. For a project with a binary it is required; for a library-only workspace it is a warning.

**Fix:** Run `cargo generate-lockfile`, commit Cargo.lock, and remove it from .gitignore.

## NI015 `candle-lockstep`: candle crates move in lockstep

candle-core, candle-nn and candle-transformers share one `Tensor` type. Mixing minor versions gives two different `Tensor` types, which is a type error, not a warning.

**Fix:** Give candle-core, candle-nn and candle-transformers the same requirement in one place (the workspace's [workspace.dependencies]).

## NI016 `mid-verify-hygiene`: Sign-in verification checks rollback and pins the audience

`verify_mid_response` checks a token; two things stay your job. `check_rollback` stops a stolen device from replaying an old list of devices that still includes it. `expected_audience` must be your real origin, or a token issued to another site would sign someone in to yours. The check runs when `mid-verify` is a dependency.

**Fix:** Call `verified.check_rollback(last_seen_version)` after every `verify_mid_response`, and set `expected_audience` to your exact origin, never `*` or empty.

## NI017 `license`: Licensed MIT OR Apache-2.0 with both files

The house licence lets anyone use, change and ship the code, under either licence they prefer. It is a warning, not a failure: your app may have a reason to differ.

**Fix:** Set `license = "MIT OR Apache-2.0"` in Cargo.toml and add LICENSE-MIT and LICENSE-APACHE at the root (copy them from this repository).

## NI018 `wasm32-builds`: Every library builds for wasm32-unknown-unknown

Browsers and edge functions run WebAssembly, and anything the UI touches must build for it. Building every library for `wasm32-unknown-unknown` also proves there is no C hiding anywhere, because that target has no C toolchain. It is slow, so it runs only with `newinternet check --wasm`.

**Fix:** Run `cargo check --lib --target wasm32-unknown-unknown` and fix what fails: target-gate native-only dependencies, or set `[package.metadata.newinternet] wasm = false` on a package that never runs in a browser.

## NI101 `supply-chain`: Dependencies are vaulted and scanned

Every dependency is code you run. Deputy downloads the whole dependency tree into a vault you own, verifies hashes and flags a re-published version with different bytes; `cargo deny` applies licence and source policy.

**Fix:** Run `deputy gate .` and `cargo deny check`; fix what they report.

**Check it with:** `deputy gate . && cargo deny check`

## NI102 `current-versions`: House crates are current

No house crate a major version (or a 0.x minor) behind its latest release. This needs the network and your judgement about breaking changes, so a person runs it.

**Fix:** Run `cargo update` and re-test; take a new major with `cargo add <crate>`.

**Check it with:** `cargo update --dry-run`

## NI103 `ci-green`: CI is green on the default branch

A gate that runs only on your machine is a gate that stops running. The GitHub Action in this repository runs `newinternet check` on every push.

**Fix:** Fix the failing job, or run `newinternet check` in CI with the GitHub Action (see the README).

**Check it with:** `gh run list -L 1`

## NI104 `publishes`: A library packages cleanly

A library that cannot be packaged cannot be used by anyone else. Packaging without `--allow-dirty` also catches source files that exist on your machine but were never committed.

**Fix:** Run `cargo publish --dry-run` (and `cargo package` without --allow-dirty) and fix what it reports.

**Check it with:** `cargo publish --dry-run`

## NI105 `honest-claims`: Every claim in the README is measured

A number needs a method: what was compared, on what data, how many runs, and how noisy the measurement was. The playbook's performance page has the bar.

**Fix:** Remove any speed or size claim you cannot back with a measurement and its method; copy service statuses from the playbook's deploy page, never upgrade them.

## NI106 `service-shape`: A service is ready to run on someone else's machine

A service that generates a fresh key when its real one is missing orphans every piece of data encrypted with the old one. Refuse with a sentence instead. Start it with an empty environment and check that it refuses clearly.

**Fix:** Work through the deploy page's readiness list: mID sign-in, SpaceDB with an off-box copy, a health route, config from environment and secrets only, and refusing to start without its keys.

## NI107 `site-sealable`: A static site is ready to seal

Hosting on the mesh (Preview) takes a folder of content-addressed files. The deploy command that seals it is not publicly released yet, so this is a checklist item for now.

**Fix:** Build the site into one folder of static files, compress assets with rusty_zstd, and keep it free of any server it depends on.

## NI108 `per-entry-storage`: Every stored item has its own key

Two devices editing different items offline must both keep their edits when they sync. If the whole collection is one value, every offline edit conflicts with every other and one side's work is lost.

**Fix:** Store each item (note, contact, setting) under its own key such as `notes:{id}`; never serialize a whole collection into one value.

## NI109 `ops-before-buttons`: Every feature is an op before it is a button

If a feature only exists inside a button's click handler, nothing else can use it: not a test, not a script, not an agent. Build the op, then the button that calls it.

**Fix:** Move the behaviour out of the UI event handler into a function (an op) that a test, the CLI and an AI agent can call.

## NI110 `compress-then-encrypt`: Compress before encrypting, secrets in their own frame

Encrypted data does not compress, so compressing afterwards does nothing. Compressing a secret together with data an attacker can influence leaks the secret through the compressed size.

**Fix:** Compress first, then encrypt; never compress attacker-influenced data in the same frame as a secret.

## NI111 `real-topology-tests`: Tests exercise the real deployment shape

A test that shares one in-memory object between two "clients" can pass while two real processes cannot share anything at all. Ask of every passing test: does this run the way it will be deployed?

**Fix:** Add a test that uses two independent connections or processes, the way production does, not one shared in-memory object.

## NI112 `unsafe-miri`: New unsafe code passes Miri

Miri runs your tests in an interpreter that catches undefined behaviour the compiler cannot see.

**Fix:** Run `cargo +nightly miri test` over the paths that use unsafe, and keep a safe version of each kernel as the reference it is tested against.

**Check it with:** `cargo +nightly miri test`

## NI113 `llm-seam`: Language models sit behind one seam

When every feature calls the model through one interface, swapping or upgrading the engine is one file. Local inference is the default; sending a user's data to a remote model is the user's explicit choice.

**Fix:** Route every model call through one trait in one crate; use mistral.rs for LLM serving and candle for other models; no ONNX Runtime, torch or llama.cpp.

## NI114 `no-panics-on-user-paths`: No unwrap on a path a user can reach

A panic on bad input is a crash a user (or an attacker) can trigger at will. Return an error that says what went wrong instead.

**Fix:** Replace `unwrap()`/`expect()` on user input, files and network data with an error the user can read.

## NI115 `screens-work-for-people`: Every screen was designed on purpose and works for people

Private, fast software still fails if people find it ugly or cannot work out how to use it. A machine can measure contrast, but only a person can say whether a screen makes sense, so look at it yourself before you ship.

**Fix:** Open each screen on a real phone and use it with only a keyboard. Design its empty, loading, error and offline states, and replace anything that would fit any other product.

