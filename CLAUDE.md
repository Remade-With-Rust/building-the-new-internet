# building-the-new-internet

`content/` is the single source (except `skills/use-protection-please/`, which is edited in
place); `skills/building-the-new-internet/`, `plugin/skills/`, `.cursor/rules/` and
`src/embedded.rs` are generated from it. After editing content or templates:
`UPDATE_GENERATED=1 cargo test`. Choices and their reasons: `DECISIONS.md`.

Before finishing a change: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, and `cargo run -- check . --strict` (the repository must pass its own check).

The binary declares `rusty_alloc_api::RustyAlloc` as its global allocator in `src/main.rs`; the
library never does. Everything in `content/` must be public: crates published on crates.io or
public repositories under Remade-With-Rust, and only claims those public sources make.
