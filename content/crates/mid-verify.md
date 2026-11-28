+++
name = "mid-verify"
title = "Verify a \"Sign in with mID\" token on your server, entirely locally: no network call, no identity provider, no password table."
category = "Identity and sign-in"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/mid"
version_checked = "0.2.1"
checked = "2026-11-28"
replaces = ["jsonwebtoken", "openidconnect", "oauth2"]
alternative = "If you need to accept accounts from Google, GitHub or a company directory, OAuth/OpenID Connect (the `openidconnect` and `oauth2` crates) is the established way and mID does not replace it; mID is for identities your users hold themselves."
caveat = "As of 0.2.1 it depends on mid-issuer and kms-client, which pull reqwest, rustls and ring, so a C compiler is still needed to build it; `newinternet check` reports this as a known upstream issue. Call `check_rollback` on every sign-in and pin `expected_audience` to your exact origin."
+++

The relying-party half of mID. It runs four checks on a token: the genesis self-signature (the DID *is* the public key), the roster chain, head-roster membership of the signing device, and the ES256 signature with audience, nonce, issue time and expiry. Your server stores three small things per user: the nonce it issued (single use), the genesis hash it saw first, and the highest roster version seen.

Related crates from the same repository: `mid-issuer` (the wallet side that mints tokens), `mid-types` (the wire types), `mid-signer` (the device-signing seam), `kms-client` / `kms-verifier` / `kms-types` (sovereign-auth envelopes). Lesson: `newinternet learn show sign-in-01`.
