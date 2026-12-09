use rstest::rstest;
use rust::Solution;

#[rstest]
#[case(2.00, 10, 1024.00)]
#[case(2.10000, 3, 9.26100)]
#[case(2.00, -2, 0.25)]
#[case(0.00001, 2147483647, 0.0)]
fn pow(#[case] x: f64, #[case] n: i32, #[case] expected: f64) {
    let actual = Solution::my_pow(x, n);
    let scale = 100_000.0;

    assert_eq!((actual * scale).round(), (expected * scale).round());
}
