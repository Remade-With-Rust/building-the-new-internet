+++
title = "Workflow: build, validate, debug"
order = 6
summary = "Compile-check every target before every push, validate the mechanism before the app, the green test that tests the wrong thing, instrument before you guess, reviewing claims first-hand, the tooling baseline, and keeping the repository clean."
+++

Each habit here exists because it caught a real break that a normal-looking green build did not.
They are cheap. Run them.

## 1. Compile-check every target before every push

```sh
cargo check --workspace --all-targets
cargo check --lib --target wasm32-unknown-unknown   # anything a browser or the UI touches
newinternet check --wasm                            # the same, plus every other gate
```

`cargo check` type-checks without linking, so you can check other platforms without a
cross-linker:

```sh
rustup target add x86_64-unknown-linux-gnu aarch64-apple-darwin
cargo check --all-targets --features <the ones CI uses> --target aarch64-apple-darwin
```

That finds, in a minute, the classic CI failures: a helper defined under `#[cfg(windows)]` but
called everywhere, or a test that assumed an x86 CPU feature. Note `--all-targets` and the
features: failures often sit in an example or a test, under the feature set CI uses.

**The wasm default-target trap.** If `.cargo/config.toml` sets `build.target = "wasm32-unknown-unknown"`,
a bare `cargo test` builds for wasm and native-only crates fail with confusing errors ("this wasm
target is unsupported by mio"). That is a missing `--target`, not a bug.

**Native-only dependencies in a UI that also builds for wasm:** declare them under
`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`, keep UI types as local mirror structs,
gate every call with `#[cfg(not(target_arch = "wasm32"))]`, and give a wasm stub for any function
the UI calls on both targets.

**Cargo facts that cost an hour each:**
- Features merge across every declaration of a dependency; check all of them.
- `!Send` types cannot cross `.await`; keep them inside sync helpers called between awaits.
- `#[tokio::test]` is single-threaded by default; use `flavor = "multi_thread"` for real
  concurrency.
- A killed build can leave cargo's package-cache lock held, so the next command hangs with no
  output. Kill the orphaned process.

## 2. Validate the mechanism before the app

The app needs sign-in, a full build and a browser. The mechanism usually needs none of that.
Write a small standalone harness in a scratch folder outside the repository, or a pure
end-to-end test with no network that uses the same building blocks the app uses. Assert the
strong property (the recovered key decrypts real data, not merely that some bytes match) and the
adversarial cases (tampered data is rejected, a wrong passphrase fails closed). Prove the moving
part works, then wire it in; when something fails after that, you know which half it is in.

## 3. A green test can test the wrong scenario

> Ask of every passing test: does this exercise the real deployment shape?

A test that shares state in one process (one pointer, one connection) can hide a cross-process
gap completely. Two real processes may not be able to open the same embedded database at all,
because it takes an exclusive file lock. Before believing a gap is closed, add a test that opens
two independent connections to the real backing (gate `real-topology-tests`).

## 4. When something silently does nothing, instrument before you guess

- **On the client:** a staged progress indicator for every long action. It is good UX and a
  debugger at the same time: "stuck somewhere" becomes "stuck here".
- **On the server:** a searchable log marker at each hop, so you can find the last one that fired.
- In a long chain, each fix reveals the next blocker. Instrument the boundary so the next one is
  visible, instead of re-guessing from the top.

## 5. When a result defies expectation

A surprising result is where the finding lives. Check the units first. Then go down exactly one
layer and look at what sits next to the thing you came to check, before you explain it away.

## 6. Reviewing: verify every headline claim first-hand

Broad automated sweeps are good at locating evidence and bad at grading it: they over-rate
severity. Read the decision point yourself for every high or critical finding before you write
it up. Separate a bug from a gate that is deferred by design. Collapse many findings into the few
real fixes. And state what you did not look at: "no findings" is not "clean" if you never looked.

## 7. Tooling baseline

Check what is already configured before adding any of it.

- **Local loop:** `bacon` (re-runs cargo on save), `cargo nextest` (parallel tests, clean output).
- **Debugging:** `dbg!(x)` over `println!`; `todo!()` over a `// TODO` comment, because it panics
  loudly if reached. Strip `dbg!` before committing.
- **Lints:** `cargo clippy -- -D warnings` in CI; `#[must_use]` on values that must not be dropped
  (a built request, a capability).
- **Reproducibility:** `rustfmt.toml`, and `rust-toolchain.toml` pinning the compiler.
- **Supply chain:** `cargo audit`, `cargo deny`, Deputy, and `newinternet check` in CI (the
  GitHub Action in this repository).

Two common tips deliberately not adopted: "start with trait objects, switch to generics for
speed" (prefer generics; use `dyn` deliberately), and "move repeated methods into a macro"
(prefer a trait with default methods; macros break go-to-definition).

## 8. Keep the repository clean

Scratch harnesses, probe binaries and logs go in a folder outside the repository. A probe worth
keeping becomes a test or an example whose name says what it answers.

An untracked file is also a file CI has never compiled. A `mod` declared in `lib.rs` whose file
was never committed builds on your machine and nowhere else. Before a release, read `git status`
for untracked files under `src/` and `tests/`, and run `cargo package` without `--allow-dirty`,
which fails when the repository is missing something the crate needs.
