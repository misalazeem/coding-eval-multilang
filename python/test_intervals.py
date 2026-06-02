import copy

from reference import merge_intervals


def test_case_01_empty():
    assert merge_intervals([]) == []


def test_case_02_single():
    assert merge_intervals([[1, 3]]) == [[1, 3]]


def test_case_03_two_non_overlapping():
    assert merge_intervals([[1, 2], [4, 5]]) == [[1, 2], [4, 5]]


def test_case_04_two_overlapping():
    assert merge_intervals([[1, 3], [2, 6]]) == [[1, 6]]


def test_case_05_two_touching():
    assert merge_intervals([[1, 4], [4, 8]]) == [[1, 8]]


def test_case_06_fully_nested():
    assert merge_intervals([[1, 10], [3, 5]]) == [[1, 10]]


def test_case_07_unsorted_input():
    assert merge_intervals([[5, 8], [1, 3]]) == [[1, 3], [5, 8]]


def test_case_08_duplicates():
    assert merge_intervals([[1, 3], [1, 3]]) == [[1, 3]]


def test_case_09_all_identical():
    assert merge_intervals([[2, 4], [2, 4], [2, 4]]) == [[2, 4]]


def test_case_10_negative_values():
    assert merge_intervals([[-5, -2], [-3, 0]]) == [[-5, 0]]


def test_case_11_mixed_signs():
    assert merge_intervals([[-3, 1], [0, 4], [10, 12]]) == [[-3, 4], [10, 12]]


def test_case_12_long_chain():
    assert merge_intervals([[1, 3], [2, 5], [4, 7], [6, 9], [8, 11]]) == [[1, 11]]


def test_case_13_island_in_middle():
    assert merge_intervals(
        [[1, 3], [2, 4], [10, 12], [20, 22], [21, 25]]
    ) == [[1, 4], [10, 12], [20, 25]]


def test_case_14_point_interval():
    assert merge_intervals([[5, 5], [5, 7]]) == [[5, 7]]


def test_case_15_does_not_mutate_input():
    original = [[3, 5], [1, 2], [4, 6]]
    snapshot = copy.deepcopy(original)
    merge_intervals(original)
    assert original == snapshot
