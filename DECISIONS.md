# Decisions

Choices made so far, with reasons. Each one can be revisited.

## Product

| # | Decision | Reason |
| --- | --- | --- |
| D1 | One repository: CLI, Agent Skill, plugin packaging, catalogue, tutorials, templates and the GitHub Action. | The same shape as erkamyaman/rust-anything: one place to install from, one version, tests that keep the parts in step. |
| D2 | A toolkit your agent drives, not a code generator that calls a model. | Works with any AI tool and costs nothing to run. The checks are the part an agent cannot do reliably by reading. |
| D3 | The audience is students and people who build with AI tools, new to Rust. | The README and lessons lead with what you can build, define every term, and show prompts rather than Rust to type. |
| D4 | The public edition is separate from the internal playbook and aims at the same outcomes. | The internal one carries private repositories, paths and unreleased work. The public one keeps every rule a public crate can satisfy, and says "coming soon" for the rest. |
| D5 | CLI name `newinternet`, crate name `newinternet`. | Short, says what it is for, and does not lean on the Rust trademark. |

## Content

| # | Decision | Reason |
| --- | --- | --- |
| C1 | `content/` is the single source; front matter is TOML between `+++`. | One parser (`toml`) for everything; no YAML dependency. |
| C2 | Generated files are checked by a drift test; `UPDATE_GENERATED=1 cargo test` rewrites them. | Same mechanism as rust-anything's plugin test, extended to every generated file. Nothing generated is edited by hand. |
| C3 | Content and templates are embedded in the binary through a generated `src/embedded.rs` of `include_str!` lines, not a build script. | `cargo install` works from the published crate with no build-time file walking, and the list is reviewable. |
| C4 | The catalogue lists only crates published on crates.io from Remade-With-Rust repositories, or public repositories there used by tag. | Users must be able to `cargo add` or clone everything listed. Each was checked against the crates.io API and `gh repo list` on 2026-11-28; rusty_csv, rusty_wires, Emptyhand and Mylodon were added on 2026-12-19, once public; rusty_exr, rusty_nvenc, rusty_nvpower, starfire-protocol and mid-sovereign-signup on 2026-12-24; rusty_bincode, ffai-minerva and rusty_ternary on 2027-01-01. |
| C5 | Catalogue numbers come only from the crate's own public README or description, with method and source; where the house crate is slower, the entry says so. | The terms on which rust-anything accepted these crates; also the playbook's own honesty gate. |
| C6 | Families (`rff-*`, `spacedb-*` layers, `ffai-*` support crates, `rusty_esp_*` and `rusty_rtos_*` sub-crates, `deputy-*`, `mid-*`/`kms-*` internals) are listed through their front-door crate, with the rest named in its body. | Over two hundred published crates is not a catalogue anyone can read. |
| C7 | Deploy statuses are copied from the network's service catalogue (identity Available; hosting, edge-functions, object-storage, cdn, bandwidth, dns, managed-db Preview; containers, gpu-compute, source-control Planned). The deploy command line and resource SDK are described as not yet public. | Never ship a claim ahead of the catalogue. |
| C8 | The design page names the Freehold tools and how to drive them, and says they are alpha. Until 2026-12-19 they were left out. | They now have public repositories and downloads, so a reader can use what the page describes. |

## The check

| # | Decision | Reason |
| --- | --- | --- |
| K1 | Gates read manifests directly, and the resolved graph from `cargo metadata` when it is available; `--no-graph` checks manifests only. | Most gates work offline; the graph-based ones (C toolchain, JSON fork, allocator installers) report what the build really resolves, which is the only honest answer for `[patch]`. |
| K2 | `cargo metadata` creates a lockfile when none exists; the check removes it again in that case. | A checker leaves the project as it found it. The lockfile gate reports the missing file. |
| K3 | "No C toolchain" means a `-sys` crate that is not a pure binding, a crate on the known-C list, or a build-dependency on `cc`, `cmake`, `bindgen`, `pkg-config` and similar, across normal and build edges for every target. Workspace dev-dependencies are ignored. | Matches the playbook's gate G2. Dev-only C does not reach a node. |
| K4 | A C build tool whose only parents have an escape feature turned on (blake3 with `pure`) does not count. | Precise enough to tell a user the one line that fixes it. |
| K5 | A C crate that reaches the project only through a named house crate (ring through mid-verify) is a warning, not a failure, and the message says so. | The user cannot fix it from their manifest, and hiding it would be dishonest. `--strict` fails on it. |
| K6 | Exceptions are stated in `[workspace.metadata.newinternet]` or `[package.metadata.newinternet]`, always with a reason, and are reported, not hidden. | The playbook's rule: a `-sys` crate is a decision stated out loud. |
| K7 | The allocator gate accepts a declaration naming rusty_alloc or a workspace seam crate that depends on it, or no declaration when a dependency installs rusty_alloc through a feature; two allocators fail. | spacedb-sdk and the UI chrome crates install rusty_alloc by default; the duplicate is a link error users would otherwise hit. |
| K8 | The unsafe gate uses a small lexer, not a parser. | Enough to ignore comments, strings and char literals, with no heavy dependency. |
| K9 | Output formats: human, `--json` with `schema: newinternet/check@1`, and SARIF 2.1.0. | Agents read JSON; GitHub code scanning reads SARIF. The JSON is a contract and is versioned. |
| K10 | Gates that need the network or judgement (Deputy, CI, publishing, current versions, service and site readiness, per-entry storage, honest claims) are manual and printed as a checklist. | A pass a machine cannot vouch for would be a lie. |

## Dogfooding

| # | Decision | Reason |
| --- | --- | --- |
| F1 | The binary runs on `rusty_alloc_api::RustyAlloc`, declared once in `src/main.rs`. | House rule; the check enforces it on this repository. |
| F2 | serde_json is patched to rusty_json_turbo at one of the fork's own release tags (`rusty_json_turbo-v0.3.3`), and our own requirement is `"1"`. | A newer requirement than the fork's tag makes cargo ignore the patch with only a warning; the check caught exactly this while the repository was being built. Until 2026-12-24 the patch was at `v1.0.151`, one of the fork's mirrored upstream tags, which holds upstream serde_json with no shim: `Cargo.lock` had no `rusty_json_turbo` package, and the check passed it. It now warns on both. |
| F3 | Dependencies are clap, serde, serde_json, toml, semver and rusty_alloc-api. | All pass `newinternet check`, including `--wasm` for the library. |
| F4 | Templates use only the standard library and rusty_alloc-api. | They pass every gate the moment they are created, and build fast for a first lesson. |

## Not yet

| # | Decision | Reason |
| --- | --- | --- |
| N1 | `newinternet mcp` is a stub, so there is no `.mcp.json` or `server.json` yet. | The skill and `check --json` cover agents today; an MCP server comes after the JSON contract settles. |
| N2 | The website and evals are stubs. | Planned phases; their READMEs say what they will hold. |
| N3 | `newinternet deploy` prints the live status only. | Deploy preflight depends on the network's deploy command, which is not public yet. |
