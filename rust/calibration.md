# Calibration notes (Rust)

Ten attempts, 40% pass. The Rust version is the hardest of the three because the type system pushes the candidate toward decisions the Python and TypeScript versions allow them to defer.

Where the failures clustered:

- **Borrow vs own.** Three submissions returned `Vec<&(i64, i64)>` instead of `Vec<(i64, i64)>` because the candidate iterated with `.iter()` and never cloned. The verifier expects an owned vector, so the type check is the failure surface, not the runtime behavior.
- **Sort signature.** Two attempts used `sort()` on `Vec<(i64, i64)>`, which works (tuples are Ord), but one then wrote a `sort_by_key` with a closure returning a reference, which doesn't borrow-check. They ran out of time fixing it.
- **`last_mut().unwrap()` panicked on empty input.** One submission forgot the early return and the test for case 1 panicked at unwrap. I count this as a failure (test exits non-zero) and keep the case in.

Difficulty band: medium-hard. Useful as the third item in a four-item Rust set, not the first.

The key insight for keeping Rust calibration honest in a multi-language bundle: do not port the test signature word-for-word. The right Rust signature takes a slice and returns an owned vector. Trying to mirror the Python signature exactly (`Vec<Vec<i64>>` in, `Vec<Vec<i64>>` out) makes the problem feel un-idiomatic and changes the pass rate for the wrong reason.
