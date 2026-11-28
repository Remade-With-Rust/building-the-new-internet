+++
id = "first-app-03"
track = "first-app"
track_title = "Your first app on the New Internet in an hour"
order = 3
title = "Catch a hidden C dependency before it ships"
minutes = 15
status = "ready"

[check]
run_tests = true
deps = ["rusty_zstd"]
+++

## What you'll build

A `--save <file>` option that writes the summary to a compressed file. On the way, you will see
`newinternet check` catch a problem that a normal build does not: a dependency that secretly
needs a C compiler.

## Step 1: the prompt most people would write

> Add a `--save <file>` flag that writes the summary to a file compressed with zstd.

Most AI tools reach for the popular `zstd` crate. It builds fine on your laptop. Now run:

```sh
newinternet check
```

You should see something like:

```text
  FAIL  no-c-toolchain  zstd: binds facebook's C zstd; use rusty_zstd (my-app-core -> zstd)
        fix: Swap the crate for a pure-Rust one (`newinternet swap` suggests one), ...
```

## The prompt to give your AI: ask for the swap

```sh
newinternet swap
```

```text
  zstd (direct) -> rusty_zstd   fit: good
      Zstandard compression (RFC 8878), levels -7 to 22, ...
      measured: Codec-only encode at 0.89-1.30x C zstd's speed at level 1 ...
      fair to say: The `zstd` crate binds facebook's C library and is faster, especially at decode. ...
```

Then give your AI this prompt:

> Using the building-the-new-internet skill: `newinternet check` says the `zstd` crate needs a C
> toolchain. Replace it with `rusty_zstd` (`rusty_zstd::compress(&bytes, 3)` and
> `rusty_zstd::decompress(&packed)`), put the save-and-load logic in `crates/core` with a test
> that saves, loads and compares, and keep `newinternet check` passing.

## What good output looks like

- `crates/core/Cargo.toml` lists `rusty_zstd` and no longer lists `zstd`.
- A test in `crates/core` compresses a summary, decompresses it, and checks it came back the same.
- `newinternet check` shows PASS for `no-c-toolchain`.

## Check it

```sh
newinternet check
newinternet learn check first-app-03
```

## Why this matters

- **C code is code with no memory-safety checks.** Many popular crates are thin wrappers around
  libraries written in C. They work, but they bring C's bugs and need a C compiler wherever you
  build.
- **On the New Internet, that compiler is not there.** Your app may be built for a browser
  (WebAssembly, which has no C toolchain at all) or for a mesh node that only has Rust. A hidden C
  dependency is a build that fails on launch day.
- **Honest trade-offs.** `newinternet swap` tells you what you give up: here, C zstd is still
  faster at decompressing. For a tool like this one it does not matter; for a busy server it
  might. The catalogue says so, so you can decide.
