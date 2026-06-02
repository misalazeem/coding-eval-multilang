# Calibration notes (TypeScript)

Ten attempts, 60% pass.

Where the failures clustered:

- **`Math.max` vs ternary.** One attempt wrote `last[1] = end` after detecting overlap, dropping the case where the existing interval already extended past the new one (case 6, nested). Fixed by `Math.max(last[1], end)`. The Python attempts had the same failure pattern in roughly the same proportion.
- **Sorted in place (case 15).** Same failure as Python. The fix is `[...intervals].sort(...)` or `intervals.slice().sort(...)`.
- **Typed `intervals` as `number[][]` instead of a tuple type.** Not a test failure, but it breaks the second the consumer expects `[number, number]`. I left the type as `[number, number]` to keep the contract honest.

Difficulty band: same as Python, medium. The TS version is slightly easier because the explicit tuple type rules out a class of careless return shapes that the Python version still allows.
