+++
id = "sync-01"
track = "sync"
track_title = "Data that syncs without a server (SpaceDB)"
order = 1
title = "Your first local-first data"
minutes = 30
status = "ready"

[check]
run_tests = true
deps = ["spacedb-sdk"]

[[check.contains]]
pattern = "Tier::"
why = "Every SpaceDB field declares its consistency tier (Tier::Convergent, Tier::Causal or Tier::Strong) in the Schema."

[[check.contains]]
pattern = "with_budget"
why = "Give the capability a budget with `.with_budget(...)`; without one, every write fails with OverBudget."
+++

## What you'll build

A `Notebook` that keeps a note (a title, a body and an edit counter) on the device, with no
database server and no connection string. Every write tells you honestly what it achieved.

Start from the app you made in `first-app-01` (or run `newinternet new cli my-app`).

## The prompt to give your AI

> Using the building-the-new-internet skill, add local-first storage to `crates/core` with
> SpaceDB:
>
> 1. In `crates/core`, `cargo add spacedb-sdk` and set `default-features = false` on it (the app
>    already chooses its allocator in `main.rs`, and a library must not choose one).
> 2. A module `notes` with a `Notebook` that opens a `spacedb_sdk::Database` for a device,
>    registers the owner's `Identity`, defines a schema `notes` with `title` (Register,
>    Convergent), `body` (Text, Convergent) and `edits` (Counter, Convergent), and holds a
>    session from a capability the owner grants with `.with_budget(1_000_000)`.
> 3. Methods `set_title`, `append` (which also increments `edits`), `title`, `body` and `edits`.
> 4. A test that writes a title and checks that `set_title` returns `Outcome::Local`.
>
> Run `newinternet check` and apply every fix it prints, then run `cargo test` and show me both.

## What good output looks like

The first `newinternet check` after adding SpaceDB usually fails in two or three places. That is
the lesson working:

```text
  FAIL  no-c-toolchain     cc: a build script compiles C through `cc`, used by blake3 (turn on its `pure` feature: run `cargo add blake3 -F pure` in the crate that depends on it) ...
  WARN  house-json         serde_json resolves to upstream crates.io (my-app-core -> spacedb-sdk -> spacedb-crdt -> serde_json)
```

(and, if `default-features = false` was missed, `allocator-in-binary` and
`library-installs-allocator`). After the fixes, `crates/core/Cargo.toml` has:

```toml
[dependencies]
blake3 = { version = "...", features = ["pure"] }
spacedb-sdk = { version = "...", default-features = false }
```

the workspace `Cargo.toml` has the serde_json patch, and the schema reads:

```rust
db.define(
    Schema::new("notes")
        .field("title", CrdtType::Register, Tier::Convergent)
        .field("body",  CrdtType::Text,     Tier::Convergent)
        .field("edits", CrdtType::Counter,  Tier::Convergent),
);
```

`newinternet check` then shows PASS on every gate that applies.

## Check it

```sh
newinternet check
newinternet learn check sync-01
```

## Why this matters

- **Local-first** means the data lives on the person's device first. The app works offline, is
  fast, and the person's notes do not depend on a company's server staying up.
- **A CRDT** (conflict-free replicated data type) is a kind of data that two devices can change
  separately and then merge automatically, with the same result on both. Text, counters and
  "last write wins" values are all CRDTs; you choose one per field.
- **The tier** says how sure a write must be. `Convergent` means "save it here now and merge
  later", which is right for notes. `Strong` is for things that must be unique everywhere, like a
  username, and it will honestly say "not now" when it cannot be sure.
- **The capability and its budget**: every read and write is allowed by a signed permission with
  a scope, an expiry and a spending limit, for a person or for an AI agent. That is why the
  notebook needs a session before it can write.
- **Why two of the fixes exist**: `blake3`'s fast path is written in C and assembly unless you
  ask for its pure-Rust version, and serde_json should be the house fork across the whole build.
  The check found both for you; most builds never notice.
