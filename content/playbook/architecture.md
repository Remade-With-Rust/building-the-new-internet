+++
title = "Architecture: the shape that survives a mesh"
order = 2
summary = "General primitives with thin consumers, operations before UI, the per-entry storage law, local-first encryption, content addressing, the trust boundary, identity as the account, and why bugs live at the seams."
+++

These patterns are not style preferences. Each one is what lets the same code run on a laptop, a
phone, in a browser and on a node you do not own, without a rewrite at any step.

## 1. General primitive, thin consumer

**The primitive** speaks only in bytes, content hashes, DIDs and capabilities: no product types,
no UI framework, no template knowledge. **The consumer** produces a generic artifact and calls the
primitive; it holds all the product-specific knowledge.

> **Litmus:** could a developer who has never heard of your product use this operation? If not,
> product logic has leaked into the primitive.

Example: a `sites::Deploy` operation takes a content-addressed bundle and some config. A
"Publish" button, an admin console and a CLI are three consumers of the same operation. When the
last mile starts working, it works for all three at once.

## 2. Operations first, UI second

Build the operation, then the surface. Every capability must be callable by **an agent, a CLI
and a test**. The UI is the first consumer, never the only one.

> If a behaviour only exists inside a component's event handler, it isn't built yet.

This is also what makes your app usable by AI agents on day one: on this network, capabilities
are granted to `did:agent:*` identities the same way they are granted to people.

To add a service, write one module with three parts:

1. **Contract**: a struct per operation declaring its output type, its service, its path and the
   capability it requires.
2. **Client**: checks the capability client-side (fail fast, good errors), serialises, sends over
   a `Transport` trait, and deserialises. Ship an HTTP transport for real use and a mock
   transport for tests.
3. **Gateway**: a backend that re-checks the capability server-side and runs the operation.

> **The 404 trap.** Registering the backend is often not enough: routers usually keep a second,
> hand-maintained list of service names. Forget it and a finished backend returns 404 while every
> test passes. When you add a service, search for every place a service name appears.

**Keep the catalogue honest.** One registry of services, each with a `status` (Available,
Preview, Planned, Internal) and the crate that implements it, with a test that refuses a "live"
service that names no implementation.

## 3. The per-entry storage law

**Every data type is stored per entry.** Each note, contact, document, preference and paired
device is encrypted and synced on its own, under its own compound key:

```
"notes:{uuid}" -> Entry { blob, updated_at, device_id }
```

> **No single-blob formats. Ever.**

Two devices editing *different* entries offline must **both** keep their work when they sync.
A single blob makes every offline edit a whole-collection conflict and silently destroys one
side. Only edits to the same key may conflict.

For review: a struct that serialises a whole collection into one value before it is stored is
the bug. Model an app's documents as a file tree in the database (`{ path, kind, bytes }`), and
store bytes, so images live next to text, versioned and synced.

## 4. Local-first encrypted storage

- **Encrypt per record**: a random data key per record, wrapped under the vault key (AEAD).
- **Bind the associated data to position**, not just identity:
  `namespace ‖ record_id ‖ field ‖ format_version`, or ciphertexts can be moved and swapped.
- **Per-record keys exist so the vault key can rotate**: rotation becomes "re-wrap N keys", not
  "re-encrypt everything". A key with no rotation path is a permanent liability.
- **96-bit random GCM nonces** are safe up to about 2^32 messages per key; per-record keys keep
  you far below that.
- **Zeroise secrets on every path**, including error returns, and redact them from `Debug`.
- **Scope every per-account key by user**, and clear derived state on account switch.
- **State the real guarantee of where data rests**, not the one you hope for. Browser session
  storage is in memory, not "encrypted at rest".

## 5. Content addressing: delivery that checks itself

Name objects by the hash of their content (BLAKE3), and **verify the hash on every hop**. You get,
for free: wrong content can never be cached or served; a lying node is rejected automatically;
retrieval can fail over between replicas; and a writer and a reader compute the same name
independently.

## 6. The trust boundary and thin clients

**The process holding the vault key, the database or the provider API keys is the trust
boundary.** Everything else is a thin client that sends intent (text), never keys. A browser
page, a CLI and a mobile shell each POST to a **localhost-only** server inside the boundary.

Gate that server three ways: a per-session token baked into the served client, a localhost bind,
and explicit CORS. `Access-Control-Allow-Origin: *` lets any page POST, so the token is the real
defence and must reach only the legitimate client.

## 7. Identity is the account

There is no separate login. **The DID is the account.** A signed action is trusted because an
enrolled device key signed it; removing a device from the roster revokes everything it signed,
for free. Each request proves who sent it with a single-use nonce from the server, signed by the
device: a per-request handshake, not a cached bearer token.

> **Prove the loop against a real bound server** (a real socket and a real serve), not an
> in-process shortcut. Only the socket path exercises the signing and nonce round trip.

## 8. Cores are sound; bugs live at the seams

Crypto and accounting *primitives* are almost always right. Serious bugs sit at the seams:

- **How an identity is bound.** A `did:mata` is self-certifying only if the verifier enforces it.
  Trusting whatever roster a mutable central table returns is identity squatting. Litmus: *with
  any valid account, can I claim someone else's unprovisioned DID?*
- **Where keys come to rest**, and whether they can rotate (§4).
- **The same policy on every surface.** The most common real bug is a check applied on one path
  and missing on another, such as rejecting high-s ECDSA signatures in one verifier out of four.
  Fix it once, in the shared primitive every surface imports.
- **Operational edges**: silent decrypt failures, state leaking across accounts, unbounded nonce
  stores on unauthenticated endpoints.

**Verify a signed assertion in this order, failing closed:** shape, audience, purpose, issuer,
resolve the DID document, device in roster, signature (with low-s and point-on-curve checks),
then atomically consume the nonce, then check the stored envelope byte-equals the embedded one.
Return one opaque error to the client; log the precise reason on the server.

## 9. The durable seam, and the test that lies about it

Give storage an interface with two implementations: in-memory for tests, durable or networked for
production. **The trap:** an in-memory implementation shared through one pointer passes a "two
readers share state" test without exercising the real cross-process shape at all. Always add a
test with two *independent* connections to the real backing (or honestly gated on a live
server) before claiming the gap is closed.
