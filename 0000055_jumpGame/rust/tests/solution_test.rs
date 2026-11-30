use rust::Solution;

#[test]
fn can_jump() {
    let actual = Solution::can_jump(vec![1, 2, 3]);

    assert_eq!(actual, true);
}

#[test]
fn first_jump_zero() {
    let actual = Solution::can_jump(vec![0, 2, 3]);

    assert_eq!(actual, false);
}

#[test]
fn zero_that_cannot_be_jumped_over() {
    let actual = Solution::can_jump(vec![1, 0, 3]);

    assert_eq!(actual, false);
}

#[test]
fn can_jump_over_zero() {
    let actual = Solution::can_jump(vec![2, 0, 3]);

    assert_eq!(actual, true);
}

#[test]
fn only_zero() {
    let actual = Solution::can_jump(vec![0]);

    assert_eq!(actual, true);
}

#[test]
fn can_jump_over_multiple_zeros() {
    let actual = Solution::can_jump(vec![3, 0, 0, 0]);

    assert_eq!(actual, true);
}
