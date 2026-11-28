+++
title = "Performance: fast, without breaking it or lying about it"
order = 4
summary = "Profile first, then the five safe moves that cover most codebases (allocations, repeated work, every core, complexity, built-in kernels), the bar a number must clear before you act on it or publish it, when unsafe is earned, and the memory model behind the rules."
+++

Rust is fast. Idiomatic-looking Rust still leaves large multiples on the table through needless
allocation, repeated work, single-threading and accidentally quadratic container operations.
The order matters more than any one technique:

```
profile  ->  the five safe moves  ->  measure  ->  only then consider unsafe
```

Every step is skippable except the first and the third.

## 1. The five moves

The running example: `top_users(log: &str)` over a 20-million-line CSV, about 1.5 s to start.

### Move 1: stop allocating memory you do not need

Every `.to_string()`, `.clone()`, `format!` or intermediate `.collect()` in a hot loop is a heap
allocation.

```rust
// before: two allocations per line
let mut counts: HashMap<String, u64> = HashMap::new();
let user = line.split(',').nth(1).unwrap().to_string();

// after: the key borrows from `log`; allocate only what you return
let mut counts: HashMap<&str, u64> = HashMap::new();
let user = line.split(',').nth(1).unwrap();
```

About 1.5 s to 1 s from deleting allocations alone. Prefer `&str` / `&[T]` in signatures and loop
bodies; reuse buffers (`clear()` and refill); pre-size with `with_capacity`; `Cow<str>` when a
value is usually borrowed; drop throwaway intermediates (`.map(..).sum()`, not
`.collect::<Vec<_>>().iter().sum()`).

### Move 2: stop repeating work

`contains_key` then `insert` then `get_mut` hashes the same key three times:

```rust
*counts.entry(user).or_insert(0) += 1;    // one hash, one lookup
```

Hoist loop-invariant work (compiling a regex, reading config) out of the loop; memoise pure
functions called with repeating inputs; merge two passes into one.

### Move 3: use every core (Rayon)

```rust
use rayon::prelude::*;
let counts: HashMap<&str, u64> = log
    .par_lines()
    .fold(HashMap::new, |mut m, line| { *m.entry(line.split(',').nth(1).unwrap()).or_insert(0) += 1; m })
    .reduce(HashMap::new, |mut a, b| { for (k, v) in b { *a.entry(k).or_insert(0) += v; } a });
```

About 90 ms, over 7x the baseline. **Private per-thread results merged at the end, never a shared
locked map**: lock contention can erase the whole win. Rayon's `fold` and `reduce` take an
identity *closure* (`HashMap::new`), not a value. Parallelism has fixed overhead and loses on
small inputs; measure both sides of any size threshold.

### Move 4: pick the right complexity

`Vec::remove(i)` shifts every later element: O(n) per call, O(n^2) across a sweep. `retain` is
one compacting pass; `swap_remove` is O(1) when order does not matter. `Vec::contains` is a linear
scan; a `HashSet` is not. **The largest wins are almost always algorithmic.**

### Move 5: use the built-in kernel, then check it is called

| You wrote | Use instead |
|---|---|
| `for x in s.iter_mut() { *x = v }` | `s.fill(v)` |
| `for i in 0..n { d[i] = s[i] }` | `d.copy_from_slice(s)` |
| a byte-at-a-time search | `memchr` |
| a hand-rolled checksum loop | the crate's kernel |

Then **verify the fast path is reached**. A tested, benchmarked SIMD kernel that nothing on the
shipping path calls passes every correctness test, because the slow path gives the same answer.
Settle it with a counter: tally bytes down each path on a real workload and print the percentage.
Anything under 100% is a bug.

Quick checklist when a hot path is slow: profile, allocations, repeated work, parallelism,
complexity, kernels, then re-measure in `--release` and keep only what moved the number.

## 2. The measurement bar: when a number counts

No claim without a number that clears this bar, in your code reviews and in your README (gate
`honest-claims`):

- **`--release`, profile first** (`cargo flamegraph`, `samply`, `perf`), then baseline, change one
  thing, re-measure; revert what does not pay.
- **Correctness first**: byte-identical output for integer work, a stated tolerance for floats.
- **Both arms do identical work.** Compare a count of work done, not only a time.
- **Pin the process, interleave the runs (A B B A), and run a null arm** (the same program
  against itself) to see your noise floor. Use enough repetitions (20 or more pairs for effects
  under about 5%), and never quote a single pair.
- **Prefer a deterministic count to a duration.** For single-threaded, cache-resident work, an
  instruction count (callgrind) gives a verdict on a 0.05% change.
- **Check the reference's settings** before comparing against it.
- **Say what you compared against.** "2.6x faster than image-png" and "2.6x faster than FFmpeg"
  are different claims.

The house crates hold themselves to this: rusty_alloc publishes **parity** with mimalloc, not a
win; rusty_zstd publishes that C is faster at decoding. Do not repeat a claim that the crate's own
README does not make.

## 3. When unsafe is earned, and the two checks that usually make it unnecessary

An `unsafe` backlog is a list of guesses about generated code. Most are wrong.

**Check one: count the bounds checks the compiler actually emitted.**
`cargo rustc --release --lib -- --emit asm`, then find the `panic_bounds_check` calls in the
function you care about. Two common results: the code does not run on the path you ship, or the
compiler already removed the check. When a real one survives, the fix is often still safe Rust:
slice to the exact length before the loop, or hoist an edge test out of the inner loop, so the
compiler can prove the index.

**Check two: does a safe kernel already exist, and does production reach it?** (Move 5.)

> Reach for `unsafe` when the bound genuinely cannot be proven, not when it has not been yet.

When you do write it: the smallest possible block, a `// SAFETY:` comment naming the invariant
(if you cannot state it, you cannot uphold it), a safe public API so callers never write
`unsafe`, and the safe version kept as the reference it is tested against. `unsafe.md` has the
patterns.

## 4. Why the rules are shaped this way

| Question | The usual bad answers | Rust's answer |
|---|---|---|
| Who frees memory? | manual (leaks, double frees, use-after-free) or a garbage collector (pauses you do not control) | **ownership**: one owner, freed when it goes out of scope |
| How is memory shared? | aliased mutable access (one part frees while another reads) | **borrowing**: many readers XOR one writer |
| How is invalid memory prevented? | null pointers; data races | **no null** (`Option<T>`); data races are prevented by the same reader-XOR-writer rule across threads |

Three principles that generalise beyond Rust: push checks from run time to compile time; find
the one invariant that kills several bug classes; make illegal states unrepresentable. Two
techniques implement the last one:

```rust
// Parse, don't validate: the only way to get an Email is through parse().
pub struct Email(String);
impl Email { pub fn parse(raw: &str) -> Result<Self, EmailError> { /* ... */ } }

// Type-state: an unverified user has no send_email method at all.
impl User<Unverified> { pub fn verify(self) -> User<Verified> { /* ... */ } }
impl User<Verified>   { pub fn send_email(&self, body: &str) { /* ... */ } }
```

The stack uses both: capability-scoped sessions, sealed records, and SpaceDB's `Outcome::Local`
versus `Committed`.
