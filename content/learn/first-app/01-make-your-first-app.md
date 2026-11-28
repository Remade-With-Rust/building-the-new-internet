+++
id = "first-app-01"
track = "first-app"
track_title = "Your first app on the New Internet in an hour"
order = 1
title = "Make your first app"
minutes = 15
status = "ready"

[check]
run_tests = true
+++

## What you'll build

A small command-line app that counts the lines, words and characters in any text. It is tiny on
purpose: by the end of this lesson it already follows every rule that `newinternet check` knows
about, so the next lessons can grow it without breaking anything.

You need three things installed once:

1. **Rust**, from <https://rustup.rs>. It gives you `cargo`, the tool that builds Rust programs.
2. **newinternet**: `cargo install newinternet`.
3. **The skill for your AI tool**, so it knows the house rules:
   - Claude Code: `/plugin marketplace add Remade-With-Rust/building-the-new-internet`, then
     `/plugin install building-the-new-internet@building-the-new-internet`.
   - Cursor: copy `.cursor/rules/building-the-new-internet.mdc` from this repository into your
     project's `.cursor/rules/` folder.
   - Codex and other tools that read Agent Skills: copy the `skills/building-the-new-internet`
     folder into your tool's skills folder.

## Make it

In a terminal, in the folder where you keep projects:

```sh
newinternet new cli my-app
cd my-app
cargo run -p my-app -- "hello new internet"
```

## The prompt to give your AI

Open the `my-app` folder in your AI coding tool and paste:

> Using the building-the-new-internet skill, read this project and explain to me, in plain words
> and without Rust jargon, what each file does and why the app is split into `crates/core` and
> `crates/cli`. Then run `cargo test` and `newinternet check` and tell me what they say.

## What good output looks like

The app prints:

```text
1 lines, 3 words, 18 characters
```

Your AI should tell you, in its own words, that `crates/core` holds the actual work (the
`summarize` function and its tests), that `crates/cli` is the program you run, and that the
program picks its memory allocator once, at the top of `main.rs`. If it starts changing files,
tell it this lesson is read-only.

## Check it

```sh
newinternet check
newinternet learn check first-app-01
```

Every line should say PASS or SKIP. SKIP means a rule does not apply to this app yet (for
example, there is no database to check).

## Why this matters

- **Operations before buttons.** The counting lives in `crates/core` as a plain function. The
  command-line app is one way to call it; a test is another; later, a web page or an AI agent can
  call the very same function. Nothing useful is trapped inside one screen.
- **The allocator** is the part of a program that hands out memory. This app uses rusty_alloc,
  which is written in Rust: if a memory bug ever happens, the program stops with a clear crash
  instead of quietly corrupting data. On the New Internet your code runs on machines you do not
  own, so failing loudly is the safe choice.
- **A gate** is a rule a machine can check. `newinternet check` runs the playbook's gates and
  prints a one-line fix for each one that fails, so you (or your AI) never have to remember them
  all.
