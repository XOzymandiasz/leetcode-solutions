use rstest::rstest;
use rust::Solution;

#[rstest]
#[case::existing_value(vec![-9, -4, 0, 7, 12], -4, 1)]
#[case::between_values(vec![2, 6, 9, 14, 21, 30], 8, 2)]
#[case::before_first(vec![-3, 4, 8], -10, 0)]
#[case::after_last(vec![4, 9, 15, 20, 25], 31, 5)]
#[case::single_element(vec![10], 10, 0)]
fn search_insert(#[case] nums: Vec<i32>, #[case] target: i32, #[case] expected: i32) {
    assert_eq!(Solution::search_insert(nums, target), expected)
}
