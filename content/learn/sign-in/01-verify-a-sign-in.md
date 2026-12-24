+++
id = "sign-in-01"
track = "sign-in"
track_title = "Sign in without passwords (mID)"
order = 1
title = "Verify a sign-in, with no password and no identity provider"
minutes = 30
status = "ready"

[check]
run_tests = true
deps = ["mid-verify"]

[[check.contains]]
pattern = "check_rollback"
why = "Call `verified.check_rollback(last_seen_version)` after `verify_mid_response`; it stops a stolen device from replaying an old roster."

[[check.contains]]
pattern = "expected_audience"
why = "Build the `VerifyConfig` with `expected_audience` set to your exact origin."
+++

## What you'll build

The server half of "Sign in with mID": an operation `sign_in(token, origin, nonce, now,
last_seen_version)` that checks a sign-in token and returns who signed in. You will test it with
a pretend wallet, so the whole lesson runs on your machine with no network.

Start from the app you made in `first-app-01` (or run `newinternet new cli my-app`).

## The prompt to give your AI

> Using the building-the-new-internet skill, add mID sign-in to `crates/core`:
>
> 1. `cargo add mid-verify` in `crates/core`, and as dev-dependencies `mid-issuer`, `kms-client`
>    and `serde_json` (write the serde_json requirement as `"1"`).
> 2. A module `signin` with `pub fn sign_in(token, origin, nonce, now_unix_secs,
>    last_seen_version) -> Result<SignedIn, mid_verify::VerifyError>` that builds a `VerifyConfig`
>    (audience = origin, the nonce, 120 seconds of clock skew), calls `verify_mid_response`, then
>    calls `check_rollback(last_seen_version)`, and returns the DID and the roster version.
> 3. Tests with a test wallet built from `kms_client::InMemoryDeviceSigner::generate`,
>    `mid_verify::keys::did_from_pubkey`, `mid_issuer::bootstrap::sign_genesis_roster` and
>    `mid_issuer::build_mid_jwt`. Test four cases: a fresh token signs in; a token made for
>    another site is refused; a wrong nonce is refused; an old roster version is refused.
> 4. Add the house serde_json patch to the workspace root and run `cargo update -p serde_json`.
>
> Run `cargo test` and `newinternet check` and show me the results.

## What good output looks like

The heart of it is short:

```rust
pub fn sign_in(token: &str, origin: &str, nonce: &str, now_unix_secs: u64,
               last_seen_version: Option<u64>) -> Result<SignedIn, mid_verify::VerifyError> {
    let config = VerifyConfig {
        expected_audience: origin.to_string(),
        expected_nonce: nonce.to_string(),
        max_iat_skew_secs: 120,
        now_unix_secs,
    };
    let verified = verify_mid_response(token, &config)?;
    verified.check_rollback(last_seen_version)?;
    Ok(SignedIn { did: verified.did, roster_version: verified.current_version })
}
```

`cargo test` shows the four sign-in tests passing. `newinternet check` shows PASS everywhere,
including `mid-verify-hygiene`. With mid-verify 0.2.x it also showed **one WARN** for
`no-c-toolchain`:

```text
  WARN  no-c-toolchain  ring comes in only through a house crate (my-app-core -> mid-verify -> mid-issuer -> kms-client -> reqwest -> rustls -> ring): a known upstream issue, ...
```

That chain is gone from 0.3.0: mid-issuer 0.3.0 takes kms-client with its default features off,
so reqwest, rustls and `ring` no longer arrive through mid-verify. If `no-c-toolchain` still
warns, the message names the chain it found; it is not something you did. If
`house-json` warns instead, your `serde_json` requirement is newer than the house fork; set it to
`"1"` and run `cargo update -p serde_json`.

## Check it

```sh
newinternet check
newinternet learn check sign-in-01
```

## Why this matters

- **No passwords to leak.** The person's identity is a key pair (a secret key and a matching
  public key) that lives on their own device. Your server never stores a password, so there is
  no password database to steal.
- **No identity provider in the middle.** The token carries everything needed to check it, and
  the person's ID (their DID) *is* their public key. Your server checks the signature itself,
  offline, in a pure function: no call to Google, to MATA or to anyone.
- **The three things still your job**: the nonce (a random value your server makes up for each
  sign-in and accepts only once, so a copied token cannot be replayed), the audience (your exact
  web address, so a token for another site cannot sign in to yours), and the rollback check (so a
  stolen phone that was removed from someone's devices cannot sign in with an old list).
- **A test wallet** lets you prove all of this in tests. The real wallet that people will use to
  sign in from a browser is covered in a later lesson.
