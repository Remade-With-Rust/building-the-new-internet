+++
name = "mid-sovereign-signup"
title = "Headless email and one-time-code sign-up for Rust services: the sibling of mid-signin for users who do not hold a did:mata yet."
category = "Identity and sign-in"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/mid"
version_checked = "0.1.0"
checked = "2026-12-24"
replaces = []
alternative = "Hosted auth services and OAuth/OpenID Connect providers do this job for you, at the price of holding your users' records."
caveat = "Young (0.1). The default build is a pure core with no clock, I/O, store, mail provider or HTTP: you fill those seams, or turn on the `store`, `server`, `mail-ses` (AWS SES), `cli` and `client` features. `server` brings axum, reqwest and the kms crates, so run `newinternet check` on the features you use. Keep the pepper out of the store it protects."
+++

The flow: `start` mints a six-digit code and a challenge to store; your mailer sends the code; `verify` checks it and returns the user. Codes are never stored, only an HMAC-SHA256 commitment under your pepper; guesses are limited (5 by default within 10 minutes) and compared in constant time; a resend kills the old code; addresses are indexed by HMAC, never exposed in keys or audit rows. Always write back what `verify` returns, failures included, so attempts are counted.

After a verify, the service can sign a short-lived attestation (a `mata-sign` statement) that any backend verifies offline. A user who signs up by email can later link a DID, and the record carries both. The `cli` feature's `signupctl` migrates a user base in, keeping ids. MIT OR Apache-2.0.
