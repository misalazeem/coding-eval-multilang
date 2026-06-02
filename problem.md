# Problem: merge overlapping intervals

You are given a list of intervals. Each interval is a two-element list `[start, end]` where `start` and `end` are integers and `start <= end`.

Write a function `merge_intervals(intervals)` that returns a new list of intervals where:

- Any two intervals that overlap have been merged into one.
- Any two intervals that touch (the end of one equals the start of the next) have been merged into one.
- The returned list is sorted by `start` ascending.

## Examples

| Input | Output | Note |
|---|---|---|
| `[]` | `[]` | empty list returns empty list |
| `[[1, 3]]` | `[[1, 3]]` | single interval is returned as-is |
| `[[1, 3], [2, 6]]` | `[[1, 6]]` | overlapping |
| `[[1, 4], [4, 8]]` | `[[1, 8]]` | touching counts as overlapping |
| `[[1, 2], [3, 4]]` | `[[1, 2], [3, 4]]` | not touching, not overlapping |
| `[[5, 8], [1, 3]]` | `[[1, 3], [5, 8]]` | unsorted input is sorted on output |
| `[[1, 10], [2, 3], [4, 5]]` | `[[1, 10]]` | nested intervals collapse into the outer one |

## Constraints

- The input list may be empty.
- Each interval is well-formed (`start <= end`).
- Negative values are allowed.
- The same interval may appear more than once in the input. Duplicates merge into a single entry.
- Do not mutate the input list.

## What the test suite checks

There are 15 cases in each language's test file. They cover:

1. empty input
2. single interval
3. two non-overlapping
4. two overlapping
5. two touching (shared endpoint)
6. fully nested intervals
7. unsorted input
8. duplicates
9. all identical
10. negative values
11. mix of negative and positive
12. long chain (5+ intervals that all merge)
13. island in the middle (three groups: merge, gap, merge)
14. one interval where start == end (a point)
15. input must not be mutated

Each case is numbered in every language's test file so the rows line up across runtimes.
