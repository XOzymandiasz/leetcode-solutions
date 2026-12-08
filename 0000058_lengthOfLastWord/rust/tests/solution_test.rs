use rstest::rstest;
use rust::Solution;

#[rstest]
#[case("First example", 7)]
#[case("    a   lot    of    spaces    ", 6)]
#[case("1", 1)]
#[case(" ", 0)]
fn length_of_last_word(#[case] input: &str, #[case] expected: i32) {
    assert_eq!(Solution::length_of_last_word(input.into()), expected);
}
