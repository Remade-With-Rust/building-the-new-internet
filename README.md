# Building the New Internet

Build apps that keep people's data on their own devices, sign them in without passwords, and run
on machines nobody owns centrally. In Rust, with your AI coding tool doing the typing.

This repository is the front door for building on the MATA network. It gives you five things:

- **A playbook your AI can read.** An Agent Skill (and Claude, Codex and Cursor packaging) with
  the house stack and rules, so the code your AI writes fits the network from the first line.
- **`newinternet check`**, which turns the playbook's rules into checks on your project. Each
  result is PASS, FAIL, WARN or SKIP with a one-line fix you can paste back to your AI.
- **A catalogue of pure-Rust crates**, each with an honest fit rating, a measured number with its
  method, and the established alternative named fairly.
- **Tutorials** for people who build ideas with AI tools and are new to Rust.
- **A design page** that helps you and your AI make screens that look like yours, and that
  everyone can use.

## What you can build

| You want | You use | Lesson |
|---|---|---|
| A command-line tool, in an hour | the `cli` template | `first-app-01` |
| Sign-in with no passwords and no identity provider | mID (`mid-verify`) | `sign-in-01` |
| Notes, lists or settings that sync between devices with no server | SpaceDB (`spacedb-sdk`) | `sync-01` |
| A small web service | the `service` template | its README |
| Audio, video, images, PDF, OCR, speech | the media and AI crates | `newinternet crates` |

## Install

```sh
cargo install newinternet
```

You need Rust first: <https://rustup.rs>. Then give your AI the playbook:

- **Claude Code**: `/plugin marketplace add Remade-With-Rust/building-the-new-internet`, then
  `/plugin install building-the-new-internet@building-the-new-internet`
- **Codex**: add this repository as a plugin marketplace (`.agents/plugins/marketplace.json`)
- **Cursor**: copy `.cursor/rules/building-the-new-internet.mdc` into your project's
  `.cursor/rules/`
- **Any tool that reads Agent Skills**: copy `skills/building-the-new-internet/`

### The security audit: use-protection-please

The plugin installs a second skill beside the playbook. **use-protection-please** has your AI
measure each crate against 41 hardening gates, plus 14 compliance gates when a framework such as
SOC 2 or GDPR applies. It writes a plan file with evidence for every gate and renders the result
as a table in your README. A gate nobody checked stays `Incomplete`.

Any tool that reads Agent Skills can use it too: copy `skills/use-protection-please/`, then ask
your AI to "run use-protection-please on this repo". The renderer needs Python 3.8 or newer and
the evidence script needs PowerShell; neither installs anything.

## Sixty seconds

```sh
newinternet new cli my-app        # a starter app that already follows every rule
cd my-app
cargo run -p my-app -- "hello new internet"
newinternet check                 # every gate: PASS or SKIP
newinternet learn                 # the tutorials
```

When something fails, the check says what and how to fix it:

```text
  FAIL  allocator-in-binary  binary `my-app` declares an allocator and spacedb-sdk installs another: the build will fail to link. Set `default-features = false` on spacedb-sdk
        at crates/cli/src/main.rs:3
        fix: In each binary's main.rs add ... if a dependency already installs one, keep only one.
```

## The commands

| Command | What it does |
|---|---|
| `newinternet check [path]` | Runs the playbook's gates. `--json` for agents, `--sarif` for GitHub code scanning, `--wasm` to also build for the browser, `--strict` to fail on warnings. |
| `newinternet gates` | Lists every gate, and whether a machine or a person decides it. |
| `newinternet swap [path]` | Reads your dependencies and suggests pure-Rust replacements from the catalogue. |
| `newinternet crates [name]` | Browses the catalogue. |
| `newinternet learn` | Lists lessons; `learn show <id>` prints one; `learn check <id>` checks your exercise. |
| `newinternet new <cli\|service> <name>` | Writes a starter app. |
| `newinternet deploy` | Prints what is live on the network today. Deploy preflight is coming. |

## What the check covers

Eighteen gates run on every check, including: no C toolchain anywhere in the dependency graph;
no crate whose crates.io name belongs to a stranger; every binary on the rusty_alloc allocator
and no library choosing one; the house serde_json fork resolved across the whole build (read
from the resolved graph, so a stale lockfile cannot hide); no database client or connection
string; every `unsafe` block with a `// SAFETY:` comment; no exact pins or upper bounds; git
dependencies at release tags; and, with `--wasm`, every library building for
`wasm32-unknown-unknown`. Fifteen more need a person and are printed as a checklist. The full
list is [`skills/building-the-new-internet/references/gates.md`](skills/building-the-new-internet/references/gates.md).

A project can state an exception with its reason in `Cargo.toml`; the check reports it instead
of failing:

```toml
[workspace.metadata.newinternet]
allow-c = { ring = "pulled in by <crate>; tracked upstream at <link>" }
```

## Add it to CI

```yaml
# .github/workflows/newinternet.yml
name: New Internet check
on: [push, pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: Remade-With-Rust/building-the-new-internet@v0.1.0
        with:
          path: .
```

Badge for your README, once that workflow exists:

```markdown
[![New Internet check](https://github.com/<you>/<repo>/actions/workflows/newinternet.yml/badge.svg)](https://github.com/<you>/<repo>/actions/workflows/newinternet.yml)
```

Set `sarif: true` on the action to send results to GitHub code scanning.

## Numbers, with where they come from

Every number in the catalogue names its method and its source, usually the crate's own README on
the date checked. Some examples, including where the house crate is behind:

| Crate | Measured | Source |
|---|---|---|
| `rusty_flac` | encodes 17% and decodes 23% faster than FFmpeg, smaller files | its README, 0.5.2 |
| `rusty_xml` | 1.6-2.2x faster than libxml2 on every file, paired runs with a C-vs-C null arm | its README, 0.10.6 |
| `rusty-opus` | bit-exact on all 12 official RFC 6716 / 8251 decoder vectors | its README, 1.2.1 |
| `rusty_zstd` | decode at 0.42-0.86x of C zstd's speed: C is faster | its README, 0.5.1 |
| `rusty_raster` | tiny-skia takes 0.582x its time: tiny-skia is faster | its README, 0.1.7 |

## Honest status

- Sign-in (mID identity) is **available** on the MATA network today. Hosting, edge functions,
  object storage, CDN, DNS and managed SpaceDB are in **preview**: built, not yet open for
  self-serve. Containers and GPU compute are **planned**. The lessons mark anything that depends
  on a preview service as coming soon.
- `mid-verify` 0.2.1 still reaches `ring` through its dependencies, so it needs a C compiler to
  build. The check reports this as a known upstream issue instead of blaming your project.
- The MCP server (`newinternet mcp`), the website and the evals are not built yet; see
  [`website/`](website/README.md) and [`evals/`](evals/README.md).

## Repository layout

```
content/      the single source: playbook, crate catalogue, gates, lessons
skills/       the Agent Skills: building-the-new-internet, generated from content/,
              and use-protection-please, edited in place
plugin/       Claude and Codex packaging (a test keeps it identical to skills/)
src/          the newinternet CLI
templates/    starter apps (cli, service)
action.yml    the GitHub Action
showcase/     apps people shipped
```

Edit `content/`, then run `UPDATE_GENERATED=1 cargo test` to regenerate `skills/`, the plugin
copy, the Cursor rule and the CLI's embedded data. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT OR Apache-2.0, at your option. Parts of the design page are adapted from
[unslop](https://github.com/heydamir/unslop) by Damir Sokolovsky under CC BY 4.0, as that page says. "Rust" refers to the programming language; this project is not
affiliated with the Rust Foundation.
