# Evals (planned)

Each eval will give an AI coding tool a small task from a lesson (for example "add sign-in to
this app"), with and without the skill installed, and grade the result mechanically:

- did `newinternet check` and `newinternet learn check <lesson>` pass;
- did `cargo test` pass;
- did the agent load the skill.

The same tasks run against several tools, so the skill's effect is measured rather than assumed.
