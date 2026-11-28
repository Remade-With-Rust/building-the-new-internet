+++
id = "first-app-02"
track = "first-app"
track_title = "Your first app on the New Internet in an hour"
order = 2
title = "Add a feature with your AI"
minutes = 20
status = "ready"

[check]
run_tests = true

[[check.contains]]
pattern = "#[test]"
why = "Ask your AI to add a test for the new operation in crates/core."
+++

## What you'll build

A `--top` option that prints the five most common words in the text. You will not write the
Rust yourself: you will describe the feature, and check that what your AI built is right.

## The prompt to give your AI

> Using the building-the-new-internet skill: add an operation `top_words(text, n)` to
> `crates/core` that returns the `n` most common words, ignoring upper/lower case, with ties
> broken alphabetically. Add tests for it, including empty text and a tie. Then add a `--top`
> flag to the CLI that prints the top five words, one per line, with their counts. Keep the
> counting logic out of `main.rs`. Run `cargo test` and `newinternet check` before you finish
> and show me both results.

## What good output looks like

```sh
cargo run -p my-app -- --top "the cat and the hat and the bat"
```

```text
the 3
and 2
bat 1
cat 1
hat 1
```

Look for these in what your AI changed:

- `top_words` is in `crates/core/src/lib.rs`, next to `summarize`, with at least two new
  `#[test]` functions.
- `crates/cli/src/main.rs` only reads the flag, calls `top_words` and prints.
- No new dependency was added for something this small. If one was, ask why.

## Check it

```sh
cargo test
newinternet check
newinternet learn check first-app-02
```

## Why this matters

- **Tests are how you check work you did not type.** A test is a small program that runs your
  code on known input and compares the answer. When an AI writes the code, the tests are your
  proof that it does what you asked, today and after every later change.
- **Ties broken alphabetically** is the kind of detail that decides whether output is the same
  every time. Programs that give different answers on different runs are hard to trust and hard
  to test; asking for a fixed order up front avoids that.
- **Keeping logic out of `main.rs`** means a future web page, a test or an agent can use
  `top_words` without running the command-line program.
