+++
name = "mid-verify"
title = "Verify a \"Sign in with mID\" token on your server, entirely locally: no network call, no identity provider, no password table."
category = "Identity and sign-in"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/mid"
version_checked = "0.3.0"
checked = "2026-12-24"
replaces = ["jsonwebtoken", "openidconnect", "oauth2"]
alternative = "If you need to accept accounts from Google, GitHub or a company directory, OAuth/OpenID Connect (the `openidconnect` and `oauth2` crates) is the established way and mID does not replace it; mID is for identities your users hold themselves."
caveat = "Up to 0.2.1 it pulled reqwest, rustls and ring (C) through mid-issuer and kms-client. In 0.3.0 mid-issuer takes kms-client without its default `http` feature, so none of them arrive through mid-verify; another crate that turns that feature on brings them back, so run `newinternet check`. Call `check_rollback` on every sign-in and pin `expected_audience` to your exact origin."
+++

The relying-party half of mID. It runs four checks on a token: the genesis self-signature (the DID *is* the public key), the roster chain, head-roster membership of the signing device, and the ES256 signature with audience, nonce, issue time and expiry. Your server stores three small things per user: the nonce it issued (single use), the genesis hash it saw first, and the highest roster version seen.

Related crates from the same repository: `mid-issuer` (the wallet side that mints tokens), `mid-types` (the wire types), `mid-signer` (the device-signing seam), `kms-client` / `kms-verifier` / `kms-types` (sovereign-auth envelopes). `mata-ecdsa` verifies existing P-256 signatures with a precomputed generator table; from 0.1.2 it also has a separate constant-time module for secret keys. For a website, `mid-signin` wraps this verifier with the stateful parts (single-use nonces, first-sight anchoring, rollback detection) and axum routes. For users without a did:mata yet, `mid-sovereign-signup` does email and one-time-code sign-up. Lesson: `newinternet learn show sign-in-01`.
