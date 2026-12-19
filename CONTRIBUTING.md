# Contributing

Thank you for helping. This repository is written for people new to Rust as much as for people
who know it well, so plain words matter as much as correct code.

## The one rule: write once, generate the rest

`content/` is the single source. Everything else that says the same thing is generated from it:

| You change | It lives in | Generated into |
|---|---|---|
| a playbook page | `content/playbook/*.md` | `skills/.../references/`, `plugin/skills/...` |
| the skill's front page | `content/skill.md` | `skills/.../SKILL.md`, the Cursor rule |
| a crate in the catalogue | `content/crates/<name>.md` | `references/crates.md`, `newinternet crates`, `newinternet swap` |
| a gate's words or data | `content/gates/NI###-<id>.md` | `references/gates.md`, `newinternet check` |
| a lesson | `content/learn/<track>/NN-<slug>.md` | `references/learn.md`, `newinternet learn` |
| a starter app | `templates/<name>/` | `newinternet new` |

After editing, run:

```sh
UPDATE_GENERATED=1 cargo test   # regenerate
cargo test                      # must pass with no drift
```

Never edit `skills/building-the-new-internet/`, `plugin/skills/`, `.cursor/rules/` or
`src/embedded.rs` by hand; the drift test will fail.

One exception: `skills/use-protection-please/` is its own source, because it ships scripts and
templates. Edit it there, then regenerate to refresh the plugin's copy.

## Adding a crate to the catalogue

A crate belongs here only if it is published on crates.io from a public repository under
github.com/Remade-With-Rust, or is a public repository there used by release tag. Each entry
needs:

- `fit`: `good`, `partial` or `not-yet`, judged against what it replaces, not against itself.
- `measured`: only numbers the crate's own README (or another public source) reports, with the
  method and the source. No number is better than an unsourced one.
- `alternative`: the established crate people would otherwise use, said fairly, including where
  it is still better.

## Adding a gate

1. Write `content/gates/NI0##-<id>.md` with the front matter fields the others use and a body
   that explains why in plain words.
2. Add the logic to `src/gates.rs` (the `implementation` table and `implemented_ids`).
3. Add a failing fixture test in `tests/cli.rs`.

A rule that a machine cannot decide is a `kind = "manual"` gate: it is printed as a checklist.

## Adding a lesson

Each lesson has: what you'll build; the prompt to give your AI; what good output looks like;
`newinternet check` to verify it; and "why this matters" in plain language, defining any term a
newcomer would not know. Mark it `status = "coming-soon"` if any step depends on something not
publicly available today.

## Before you open a pull request

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- check . --strict
```

To share an app you built, see [showcase/](showcase/README.md).
