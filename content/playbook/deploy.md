+++
title = "Deploy: what is live, and what to build against now"
order = 3
summary = "The honest status of every MATA network service, the five seams to build against so launch day is a command, mID and SpaceDB end to end, the readiness checklist, and how to run a service today on a host of your choice."
+++

This page is what you build against now so that deploying to the MATA network is a command, not
a migration. Read the status table before you promise anything to anyone.

## 1. What is actually live

<!-- status:start -->
| Service | Status | Like | What it is |
|---|---|---|---|
| identity | **Available** | IAM / Cognito | Sign in with mID; the DID is the account |
| hosting | Preview | Vercel / Amplify | seal a static site and serve it off the mesh |
| edge-functions | Preview | Lambda / Workers | WebAssembly functions, scale to zero, metered |
| object-storage | Preview | S3 | durable, content-addressed, self-verifying blobs |
| cdn | Preview | CloudFront | edge cache and content-addressed serving |
| bandwidth | Preview | data transfer | metered egress |
| dns | Preview | Route 53 | owner-gated zones on your domain |
| managed-db | Preview | RDS / Supabase | hosted SpaceDB, metered |
| containers | Planned | Fargate | microVM compute |
| gpu-compute | Planned | EC2 GPU | GPU passthrough |
| source-control | Planned | CodeCommit | git over storage with mID sign-in |

**Available** means you can use it today. **Preview** means the building blocks exist and are
tested, but self-serve deploy is not open to the public yet. **Planned** means not built yet.
<!-- status:end -->

Statuses here are copied from the network's service catalogue on 2026-11-02. **Never write a
claim ahead of this table**: copy the status, never upgrade it. The deploy command line and the
resource SDK that will drive the Preview services are not publicly released yet; this page says
"coming soon" wherever they would appear.

## 2. The five seams: build against these and deploy is free

The network does not ask you to port your app. It asks that you built against seams it can fill:

| Seam | You build against | The network fills it with |
|---|---|---|
| Identity | `mid-verify`: verify locally, no network | the mID roster |
| Storage | `spacedb-sdk`: a local replica | `managed-db`, mesh-replicated |
| Transport | SpaceDB's `Transport` trait | iroh and relays across the mesh |
| Placement | SpaceDB's `ShardStore` | erasure-coded shards, anti-affinity, self-repair |
| Settlement | SpaceDB's `Settlement` trait | per-use metering |

The dependency arrow always points from the operator to your app, never the reverse: you never
depend on an operator crate. That is what keeps your app deployable anywhere, including on your
own hardware, forever.

## 3. Identity: available today

Wire this first. It works completely, offline, right now.

```
wallet                  your frontend            your backend
  |   1. sign-in request    |   0. issue a nonce ---->|
  |<------------------------|                         |
  | 2. user consents,       |                         |
  |    wallet signs a token |                         |
  |------------------------>| 3. POST {token} ------->|
  |                         |                         | 4. verify_mid_response()
  |                         |                         | 5. check_rollback()
```

Steps 4 and 5 are pure functions: no key fetch, no resolver call, no back channel. Your backend
can be offline and sign-in still works. The lesson `sign-in-01` builds this with a test wallet;
`stack.md` §1 has the code and the traps.

## 4. Storage: the same API on your laptop and on the mesh

```rust
// Today: a local replica on your own machine. No server, no network.
let mut db = Database::open(Identity::generate("did:mata:my-node")?);
// When managed-db opens: the same Database, schema and operations;
// the Transport / ShardStore / Settlement seams are filled underneath.
```

Two things to get right now, because they are expensive later: **tier every field on purpose**
(changing a tier changes how your app behaves during a network split), and **store per entry,
never a blob** (`architecture.md` §3).

## 5. Running a service today

`containers` is Planned, so a long-running service (an API, a daemon) runs on a host of your
choice for now. Build it so that moving to the network later is configuration, not code:

| Piece | Today | What replaces it on the network |
|---|---|---|
| Compute | any container host or your own machine | containers (Planned) |
| State | SpaceDB on a persistent volume, per entry, sealed | managed-db (Preview) |
| The copy that is not on that disk | compress (rusty_zstd), encrypt with a per-snapshot key wrapped by a tier key, erasure-code (`spacedb-durability`), store off-box, restore at boot into an empty volume | object-storage and placement (Preview) |
| Sign-in | `mid-verify`, with single-use nonces your server issues | identity (Available) |

Rules this recipe earned:

- **Refuse, never improvise.** A service exits with a clear sentence when it is in production
  with no off-box copy, when off-box storage is configured but its key is missing, or when a
  restore fails over a populated store. A freshly generated key would orphan every snapshot
  already written.
- **Name the irreplaceable keys** when you create them, and record who holds them.
- **One writer for single-writer state.** Scale the read paths, not that machine.
- **Write the off-box copy on every acknowledged write that matters**, and on a timer.
- **Deploy in wire order**: when a record's shape changes, deploy the reader before the writer.
- **CORS and CSP are part of the deploy.** A missing origin fails only in production.

## 6. Readiness checklist

`newinternet check` runs the mechanical half of this list; the rest is printed as a checklist.

**Identity**
- [ ] Sign-in verifies through `mid-verify` with a server-issued, single-use nonce
- [ ] `check_rollback` is called against the last roster version stored per DID
- [ ] `expected_audience` is your exact origin
- [ ] Authorisation is capability-based, so an agent can be granted scoped, expiring access

**Storage**
- [ ] All persistence goes through `spacedb-sdk`; no connection string anywhere
- [ ] Every field has a deliberate CRDT type and tier
- [ ] Per-entry keys; nothing serialises a whole collection into one value
- [ ] Per-record keys with position-bound associated data, and a written rotation path

**Build**
- [ ] Builds on every target you ship, including `wasm32-unknown-unknown`
- [ ] No `-sys` crate, `protoc`, CMake or system C library in the tree
- [ ] `#[global_allocator]` exactly once per binary, never in a library
- [ ] Dependencies vaulted and scanned (Deputy)
- [ ] JSON goes through rusty_json_turbo as a workspace `[patch]` at a `rusty_json_turbo-v<x.y.z>`
      tag, verified with `cargo tree` and a `rusty_json_turbo` package in `Cargo.lock`

**Shape**
- [ ] Every capability is an operation callable by a CLI, a test and an agent
- [ ] Content-addressed artifacts, hash verified on every hop
- [ ] Static assets compressed with rusty_zstd before they are sealed

**Honesty**
- [ ] Every status claim matches the table in §1
- [ ] Every performance number clears the bar in `performance.md` §2
- [ ] No `unwrap()` on a path a user can reach

## 7. Operating on a mesh

- **Mis-tuned throttles starve real peers** more often than they stop abuse. Tune against
  observed traffic and log rejections.
- **Transport authentication is per stream.** Gate each stream; remember identity rotation can
  dodge a throttle keyed on identity.
- **Stale capability views** are the quiet failure: a node caches a grant that was revoked. Bound
  the cache lifetime and re-check on any authorisation failure.
- **Instrument the boundary before you guess** (`workflow.md` §4).
