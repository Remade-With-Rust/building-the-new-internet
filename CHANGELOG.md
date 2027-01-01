# Changelog

## 0.1.0 (unreleased)

First version.

- The public playbook in `content/`: stack, architecture, deploy, performance, unsafe, workflow,
  UI.
- The Agent Skill in `skills/`, with Claude, Codex and Cursor packaging, generated from
  `content/` and kept in sync by tests.
- The `use-protection-please` skill: a static security audit against 41 hardening gates and 14
  compliance gates, with a plan file per crate and a status table in the README.
- A catalogue of 83 house crates with fit ratings, sourced measurements and fair alternatives.
- `newinternet check` with 18 mechanical gates (one opt-in) and 15 manual ones; human, JSON
  (`newinternet/check@1`) and SARIF 2.1.0 output.
- `newinternet swap`, `crates`, `gates`, `learn` (list, show, check), `new` (`cli` and
  `service` templates) and `deploy` (status only).
- Three tutorial tracks: first app, sign-in with mID, sync with SpaceDB.
- `action.yml` for GitHub Actions.
- A design page in the playbook, with the Freehold tools, credit to unslop, and a manual gate (NI115) for screens that
  work for people.
- Post-quantum guidance built to CNSA 2.0, following the NSA advisory "Immediate Actions to Push
  Toward Post-Quantum" (December 2026): ML-KEM-1024 and ML-DSA-87, hybrids during the transition,
  TLS 1.3, the sizes that break first, and the rules for rolling it out (playbook stack §8, skill
  table and checklist).
- The 2026-12-24 inventory: catalogue pages for rusty_exr, rusty_nvenc, rusty_nvpower,
  starfire-protocol and mid-sovereign-signup, Mylodon refreshed to v0.2.0, and every public
  repository named in stack §8. The JSON recipe now patches at the fork's own
  `rusty_json_turbo-v<x.y.z>` tags; its `v1.0.<n>` tags hold upstream serde_json.
- The 2027-01-01 update: catalogue pages for rusty_bincode, ffai-minerva and rusty_ternary; a playbook
  section on binary encoding and one on templates you did not write; stricter post-quantum rules (P-256,
  X25519 and Ed25519 count as weak now, both halves of a pair stay, SLH-DSA beside the pair on
  long-lived roots, post-quantum TLS without aws-lc, the iroh traps); the public repositories re-listed.
