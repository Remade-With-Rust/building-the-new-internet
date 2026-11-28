+++
title = "Unsafe: the five patterns, when it has been earned"
order = 5
summary = "Read after performance.md section 3. The five unsafe patterns (unchecked indexing, uninitialised buffers, sharing pointers across threads, exact-length iterators, zero-copy reinterpretation) with their invariants, contract templates, the review checklist and the anti-patterns."
+++

Read `performance.md` §3 first. Its two checks (count the bounds checks the compiler really
emitted; find out whether a safe kernel already exists and is reached) dissolve most `unsafe`
plans before this page is needed. This page is for what survives: a bound you have **proven**
and the compiler **cannot**.

> **Unsafe is a contract, not a permission slip.** You uphold the invariant the compiler can no
> longer check. Small, documented blocks, each behind a safe public surface, so callers never
> write `unsafe` themselves.

Posture: `unsafe_code = "deny"` at the workspace (or `"forbid"` per package), lifted per crate on
purpose. Concentrate it in a few kernel modules, ideally one crate, with every other crate at
`forbid(unsafe_code)`. `newinternet check` enforces two parts of this: every `unsafe` block and
`unsafe impl` has a `// SAFETY:` comment (`unsafe-has-safety-comment`), and every package denies
unsafe code by default (`unsafe-lint-posture`).

## 1. Unchecked indexing: `get_unchecked`

**When:** a hot loop over indices already proven in bounds, where the compiler could not remove
the check (look at the assembly; usually it already did).

```rust
/// # Safety
/// `indices` must only contain values < `values.len()`.
pub unsafe fn sum_at(values: &[i64], indices: &[u32]) -> i64 {
    let mut acc = 0;
    for &i in indices {
        // SAFETY: the caller guarantees every index is < values.len().
        acc += unsafe { *values.get_unchecked(i as usize) };
    }
    acc
}

pub fn sum_selected(values: &[i64], sel: &Selection) -> i64 {
    // SAFETY: a Selection is built against values.len() and never outlives it.
    unsafe { sum_at(values, sel.as_slice()) }
}
```

**Try first:** give the compiler the bound instead (`let n = n.min(buf.len());`, slice to the
exact length before the loop, iterate zipped slices). That removes the check with no `unsafe`.

## 2. Uninitialised buffers: `spare_capacity_mut` + `set_len`

**When:** every element is written exactly once before any read.

```rust
let mut buf: Vec<T> = Vec::with_capacity(n);
for (i, slot) in buf.spare_capacity_mut()[..n].iter_mut().enumerate() {
    slot.write(compute(i));
}
// SAFETY: the loop above initialised slots 0..n exactly once; if compute panics we never get here.
unsafe { buf.set_len(n) };
```

**Measure first:** for `Copy` types `vec![0; n]` often becomes `calloc`, whose zeroed pages cost
nothing. The waste you want to remove may not exist.

## 3. Sharing raw pointers across threads: custom `Send` / `Sync`

**Before reaching for it:** `&[T]` of `Sync` data is already shareable, and contiguous disjoint
writes are safe with `split_at_mut`, `chunks_mut` or Rayon's `par_chunks_mut`. Raw pointers are
for partitions that are not contiguous chunks, such as tiles of a 2-D plane with a stride.

```rust
#[derive(Clone, Copy)]
struct SyncPtr<T>(*mut T);
// SAFETY: workers write only the disjoint tiles assigned at spawn (see tile_ranges); the plane
// outlives every worker; nobody reads a tile until all workers have joined.
unsafe impl<T: Send> Send for SyncPtr<T> {}
// SAFETY: as above; shared access never overlaps a write.
unsafe impl<T: Send> Sync for SyncPtr<T> {}
```

Write the partitioning scheme next to the `unsafe impl`.

## 4. Exact-length iterators: `TrustedLen` is nightly-only

On stable you cannot implement `std::iter::TrustedLen`. Get the same single allocation safely:
report an exact `size_hint()` and implement `ExactSizeIterator` (a wrong hint on an ordinary
iterator is a performance bug, not undefined behaviour), or use `Vec::with_capacity` and push.

## 5. Zero-copy reinterpretation: `transmute` / `from_raw_parts`

**Prefer `bytemuck` or `zerocopy`**, which check the layout rules for you:

```rust
let bytes: &[u8] = bytemuck::cast_slice(samples);   // &[i16] viewed as bytes, no copy, no unsafe
```

If you must do it by hand, assert the layout at compile time:

```rust
const _: () = assert!(std::mem::size_of::<A>() == std::mem::size_of::<B>());
const _: () = assert!(std::mem::align_of::<A>() == std::mem::align_of::<B>());
```

Usually the struct can simply be built field by field, which needs no `unsafe` at all.

## Contract templates: paste above the block, then adapt

```rust
// Unchecked indexing
/// # Safety
/// - Every index is strictly less than `values.len()`, from a length-checked source.
/// - `values` stays live and unmodified for the call.

// Uninitialised buffer
/// # Safety
/// - Exactly `n` elements were written into spare capacity before `set_len(n)`.
/// - No element is read or dropped before that.

// Raw pointer Send/Sync
/// # Safety
/// - Memory is immutable while shared, or partitioned so no two threads write the same index
///   (state the partition).
/// - The allocation outlives every thread holding the pointer.

// Transmute / from_raw_parts
/// # Safety
/// - Same size and alignment (const-asserted); every bit pattern valid for the target.
/// - The pointer is aligned and valid for `len` elements for the result's lifetime.
```

## Checklist: before every pull request that adds unsafe

- [ ] `performance.md` §3's two checks are done: the check is really emitted, on the path that
      ships, and no safe kernel covers it.
- [ ] The safe version was measured first, and the unsafe one moves the number past the noise
      floor (`performance.md` §2).
- [ ] A `// SAFETY:` comment sits directly above the block and states the invariant.
- [ ] The block is as small as possible, never a whole `unsafe fn` body.
- [ ] All callers go through a safe wrapper; the public API never requires `unsafe`.
- [ ] The safe twin stays as the reference and is tested against the unsafe one on every change.
- [ ] `cargo +nightly miri test` runs over the new paths (gate `unsafe-miri`).

## Anti-patterns

- `get_unchecked` because "the index is probably fine".
- `set_len` on a buffer that still has uninitialised slots.
- Sharing a mutable raw pointer without exclusive partitions.
- Transmuting between types that differ in padding or invalid values.
- `unsafe` spread across many files instead of a few kernel modules.
