use intervals::merge_intervals;

#[test]
fn case_01_empty() {
    let input: Vec<(i64, i64)> = vec![];
    assert_eq!(merge_intervals(&input), Vec::<(i64, i64)>::new());
}

#[test]
fn case_02_single() {
    assert_eq!(merge_intervals(&[(1, 3)]), vec![(1, 3)]);
}

#[test]
fn case_03_two_non_overlapping() {
    assert_eq!(merge_intervals(&[(1, 2), (4, 5)]), vec![(1, 2), (4, 5)]);
}

#[test]
fn case_04_two_overlapping() {
    assert_eq!(merge_intervals(&[(1, 3), (2, 6)]), vec![(1, 6)]);
}

#[test]
fn case_05_two_touching() {
    assert_eq!(merge_intervals(&[(1, 4), (4, 8)]), vec![(1, 8)]);
}

#[test]
fn case_06_fully_nested() {
    assert_eq!(merge_intervals(&[(1, 10), (3, 5)]), vec![(1, 10)]);
}

#[test]
fn case_07_unsorted_input() {
    assert_eq!(merge_intervals(&[(5, 8), (1, 3)]), vec![(1, 3), (5, 8)]);
}

#[test]
fn case_08_duplicates() {
    assert_eq!(merge_intervals(&[(1, 3), (1, 3)]), vec![(1, 3)]);
}

#[test]
fn case_09_all_identical() {
    assert_eq!(merge_intervals(&[(2, 4), (2, 4), (2, 4)]), vec![(2, 4)]);
}

#[test]
fn case_10_negative_values() {
    assert_eq!(merge_intervals(&[(-5, -2), (-3, 0)]), vec![(-5, 0)]);
}

#[test]
fn case_11_mixed_signs() {
    assert_eq!(
        merge_intervals(&[(-3, 1), (0, 4), (10, 12)]),
        vec![(-3, 4), (10, 12)]
    );
}

#[test]
fn case_12_long_chain() {
    assert_eq!(
        merge_intervals(&[(1, 3), (2, 5), (4, 7), (6, 9), (8, 11)]),
        vec![(1, 11)]
    );
}

#[test]
fn case_13_island_in_middle() {
    assert_eq!(
        merge_intervals(&[(1, 3), (2, 4), (10, 12), (20, 22), (21, 25)]),
        vec![(1, 4), (10, 12), (20, 25)]
    );
}

#[test]
fn case_14_point_interval() {
    assert_eq!(merge_intervals(&[(5, 5), (5, 7)]), vec![(5, 7)]);
}

#[test]
fn case_15_does_not_mutate_input() {
    let input = vec![(3, 5), (1, 2), (4, 6)];
    let snapshot = input.clone();
    let _ = merge_intervals(&input);
    assert_eq!(input, snapshot);
}
