# content/

The single source for the playbook, the catalogue, the gates and the lessons. Front matter is
TOML between `+++` lines. After editing, run `UPDATE_GENERATED=1 cargo test`.

- `skill.md`: the front page of the Agent Skill.
- `playbook/`: the reference pages, ordered by `order`.
- `crates/`: one file per house crate.
- `gates/`: one file per gate; mechanical ones have their logic in `src/gates.rs`.
- `learn/<track>/`: the lessons.
