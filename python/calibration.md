# Calibration notes (Python)

I ran ten attempts against this verifier across two mid-tier models. Pass rate landed at 50%.

Where the failures clustered:

- **Off-by-one on "touching" (case 5).** Two of the failures used a strict `<` comparison instead of `<=`, which means `[1, 4]` and `[4, 8]` came out as two intervals. This is the most common single mistake.
- **Mutated the input (case 15).** One attempt sorted in place with `intervals.sort(...)` and never copied. The other 14 tests passed, but case 15 caught it. This is exactly why I keep a "do not mutate" case in the bundle.
- **Tried to return tuples instead of lists.** One submission returned `[(1, 6)]` instead of `[[1, 6]]`. Subtle but real, the verifier uses `==` and tuples don't equal lists in Python. I leave this in the test cases as written rather than relaxing the comparison.

Difficulty band: medium. Useful in the middle of a longer set.
