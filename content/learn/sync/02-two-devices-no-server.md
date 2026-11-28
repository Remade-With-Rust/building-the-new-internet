+++
id = "sync-02"
track = "sync"
track_title = "Data that syncs without a server (SpaceDB)"
order = 2
title = "Two devices, no server"
minutes = 20
status = "ready"

[check]
run_tests = true
deps = ["spacedb-sdk"]

[[check.contains]]
pattern = ".export("
why = "Use `Database::export(collection)` to get the changes to send to the other device."

[[check.contains]]
pattern = ".import("
why = "Use `Database::import(collection, &bytes)` to merge the other device's changes."
+++

## What you'll build

A test that plays two devices, a laptop and a phone, editing the same note while offline, then
syncing by handing each other a few bytes. Both edits survive, and both devices end up with the
same note. No server is involved at any point.

## The prompt to give your AI

> Using the building-the-new-internet skill, extend the `Notebook` from sync-01 with
> `export(&self) -> Vec<u8>` (wrapping `Database::export("notes")`) and
> `import(&mut self, update: &[u8])` (wrapping `Database::import`). Then write a test
> `two_devices_edit_offline_and_both_edits_survive`: one owner identity, two notebooks for two
> device identities; the laptop sets the title and appends "eggs ", the phone appends "milk ";
> they swap exports and import each other's; assert both have the same title and body, the body
> contains both words, and `edits` is 2 on both. Keep `newinternet check` passing.

## What good output looks like

```rust
let (a, b) = (laptop.export(), phone.export());
phone.import(&a)?;
laptop.import(&b)?;

assert_eq!(phone.title()?, Some("Groceries".into()));
assert_eq!(laptop.body(), phone.body());
assert!(phone.body().contains("eggs") && phone.body().contains("milk"));
assert_eq!(laptop.edits(), 2);
assert_eq!(phone.edits(), 2);
```

`cargo test` passes, and `newinternet check` is unchanged from sync-01.

## Check it

```sh
cargo test
newinternet learn check sync-02
```

## Why this matters

- **Both edits survive.** In a normal app, two offline edits to the same note usually mean one
  overwrites the other. Because the body is a text CRDT, the merge keeps both, and both devices
  agree on the result without asking anyone.
- **The bytes can travel any way.** Here the test passes them directly. In a real app they can go
  over Wi-Fi between two phones, through a USB stick, or across the MATA mesh. The data does not
  care, because merging does not depend on who sent it or in what order.
- **Export after writing.** Exporting a collection that was never written produces an empty
  update that `import` refuses. That is a real rule of the SDK, and the kind of detail a test
  like this one catches early.
- **One item per key.** Keep each note under its own key as your app grows (`notes:{id}`), never
  all notes in one value, so edits to different notes never conflict (the playbook's per-entry
  law).
