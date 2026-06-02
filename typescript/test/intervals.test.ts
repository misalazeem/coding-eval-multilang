import { describe, expect, it } from "vitest";
import { mergeIntervals, type Interval } from "../src/reference";

describe("mergeIntervals", () => {
  it("case 01 empty", () => {
    expect(mergeIntervals([])).toEqual([]);
  });

  it("case 02 single", () => {
    expect(mergeIntervals([[1, 3]])).toEqual([[1, 3]]);
  });

  it("case 03 two non-overlapping", () => {
    expect(mergeIntervals([[1, 2], [4, 5]])).toEqual([[1, 2], [4, 5]]);
  });

  it("case 04 two overlapping", () => {
    expect(mergeIntervals([[1, 3], [2, 6]])).toEqual([[1, 6]]);
  });

  it("case 05 two touching", () => {
    expect(mergeIntervals([[1, 4], [4, 8]])).toEqual([[1, 8]]);
  });

  it("case 06 fully nested", () => {
    expect(mergeIntervals([[1, 10], [3, 5]])).toEqual([[1, 10]]);
  });

  it("case 07 unsorted input", () => {
    expect(mergeIntervals([[5, 8], [1, 3]])).toEqual([[1, 3], [5, 8]]);
  });

  it("case 08 duplicates", () => {
    expect(mergeIntervals([[1, 3], [1, 3]])).toEqual([[1, 3]]);
  });

  it("case 09 all identical", () => {
    expect(mergeIntervals([[2, 4], [2, 4], [2, 4]])).toEqual([[2, 4]]);
  });

  it("case 10 negative values", () => {
    expect(mergeIntervals([[-5, -2], [-3, 0]])).toEqual([[-5, 0]]);
  });

  it("case 11 mixed signs", () => {
    expect(mergeIntervals([[-3, 1], [0, 4], [10, 12]])).toEqual([
      [-3, 4],
      [10, 12],
    ]);
  });

  it("case 12 long chain", () => {
    expect(
      mergeIntervals([[1, 3], [2, 5], [4, 7], [6, 9], [8, 11]])
    ).toEqual([[1, 11]]);
  });

  it("case 13 island in middle", () => {
    expect(
      mergeIntervals([[1, 3], [2, 4], [10, 12], [20, 22], [21, 25]])
    ).toEqual([[1, 4], [10, 12], [20, 25]]);
  });

  it("case 14 point interval", () => {
    expect(mergeIntervals([[5, 5], [5, 7]])).toEqual([[5, 7]]);
  });

  it("case 15 does not mutate input", () => {
    const original: Interval[] = [[3, 5], [1, 2], [4, 6]];
    const snapshot = JSON.parse(JSON.stringify(original));
    mergeIntervals(original);
    expect(original).toEqual(snapshot);
  });
});
