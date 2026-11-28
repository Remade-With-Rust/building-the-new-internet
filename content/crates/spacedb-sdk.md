+++
name = "spacedb-sdk"
title = "SpaceDB: a local-first, CRDT-native database. Open a replica on the device, declare each field's merge type and consistency, and sync replicas with no server."
category = "Storage"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/spacedb"
version_checked = "0.7.4"
checked = "2026-11-28"
replaces = ["rusqlite", "sqlx", "diesel", "sea-orm", "postgres", "tokio-postgres", "mongodb", "redis", "sled", "automerge", "yrs"]
alternative = "If you need SQL queries, joins and an existing operations team, Postgres or SQLite are the established answer and SpaceDB is not a drop-in for them. Automerge and Yjs (`yrs`) are established CRDT libraries; SpaceDB builds on `yrs` and adds per-field consistency tiers, capabilities and metering."
caveat = "Its default `rusty-alloc` feature installs rusty_alloc as the global allocator: an app that declares its own must set `default-features = false`, and so must any library. It depends on blake3, whose build script compiles C and assembly unless you turn on blake3's `pure` feature (`newinternet check` tells you how). Mesh replication (the `managed-db` service) is in Preview; local replicas and export/import sync work today."
+++

The model in one line: open, schema, grant, write and read with an honest outcome, strong only when you mean it. Every write returns what it actually achieved (`Local`, `Committed`, `Stale`, `Unavailable`), and a `Strong` field refuses under a network split instead of diverging.

The layers, each published on its own: `spacedb-store` (encrypted key-value), `spacedb-crdt` (convergent documents), `spacedb-replica` (anti-entropy sync over a `Transport` seam), `spacedb-durability` (erasure-coded shards and self-repair), `spacedb-access` (signed capabilities), `spacedb-query` and `spacedb-vector` (compute and private RAG next to the data), `spacedb-consistency` (the tiers), `spacedb-meter` (budgets). Lesson: `newinternet learn show sync-01`.
