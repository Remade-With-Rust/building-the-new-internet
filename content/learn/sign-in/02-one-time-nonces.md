+++
id = "sign-in-02"
track = "sign-in"
track_title = "Sign in without passwords (mID)"
order = 2
title = "Nonces that work exactly once"
minutes = 20
status = "ready"

[check]
run_tests = true
deps = ["mid-verify"]

[[check.contains]]
pattern = "check_rollback"
why = "Keep the rollback check from sign-in-01."
+++

## What you'll build

The part of sign-in that `mid-verify` deliberately leaves to you: a `NonceBook` that issues a
random nonce for each sign-in attempt and lets each one be used **exactly once**, plus a record
of the highest roster version seen per person. Then `sign_in` uses both.

## The prompt to give your AI

> Using the building-the-new-internet skill, in `crates/core`:
>
> 1. Add a `NonceBook` with `issue(&mut self, now) -> String` (a random nonce, valid for five
>    minutes) and `consume(&mut self, nonce, now) -> bool`, which returns true only the first
>    time a nonce is used and only before it expires. Removing it is what makes it single use.
>    Use `getrandom` or `rand` for the random bytes.
> 2. Add a `RosterBook` that remembers the highest roster version seen per DID.
> 3. Add `sign_in_once(book, rosters, token, origin, nonce, now)` that consumes the nonce first,
>    then calls the `sign_in` from sign-in-01 with the stored roster version, then records the new
>    version.
> 4. Tests: the same token and nonce sign in once and are refused the second time; an expired
>    nonce is refused; a nonce the book never issued is refused.
>
> Keep `newinternet check` passing and show me the results.

## What good output looks like

- `NonceBook::consume` removes the nonce as it checks it (for example with `HashMap::remove`),
  so a second call with the same nonce returns `false`.
- The replay test signs in once, then gets an error with the very same token.
- `newinternet check` is the same as after sign-in-01: PASS everywhere, one honest WARN.

## Check it

```sh
newinternet check
newinternet learn check sign-in-02
```

## Why this matters

- **A nonce is a number used once.** Your server makes one up for each sign-in attempt and puts
  it in the request; the wallet signs it into the token. If someone copies the token off the
  network, it is useless, because that nonce has already been used.
- **"Check, then delete" must be one step.** If the code checks a nonce in one step and deletes
  it in another, two copies of the same token arriving at the same moment can both pass. Removing
  it while checking closes that gap.
- **Today the books live in memory**, which is fine for a lesson and for one server. When you
  finish the SpaceDB track you can store them there, so they survive restarts. A nonce store
  that grows forever is a way to run a server out of memory, which is why nonces expire.
