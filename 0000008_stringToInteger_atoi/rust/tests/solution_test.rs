use rust::Solution;

#[test]
fn default() {
    let actual = Solution::my_atoi(String::from("1029"));

    assert_eq!(actual, 1029);
}

#[test]
fn zero() {
    let actual = Solution::my_atoi(String::from("0"));

    assert_eq!(actual, 0);
}

#[test]
fn negative() {
    let actual = Solution::my_atoi(String::from("-1029"));

    assert_eq!(actual, -1029);
}

#[test]
fn positive() {
    let actual = Solution::my_atoi(String::from("+1"));

    assert_eq!(actual, 1);
}

#[test]
fn corrupted() {
    let actual = Solution::my_atoi(String::from("1337c0d3"));

    assert_eq!(actual, 1337);
}

#[test]
fn minus_in_the_middle() {
    let actual = Solution::my_atoi(String::from("0-1"));

    assert_eq!(actual, 0);
}

#[test]
fn start_with_incorrect_letter() {
    let actual = Solution::my_atoi(String::from("text -1"));

    assert_eq!(actual, 0);
}

#[test]
fn overflow() {
    let actual = Solution::my_atoi(String::from("-91283472332"));

    assert_eq!(actual, -2147483648);
}

#[test]
fn space_between() {
    let actual = Solution::my_atoi(String::from("10 10"));

    assert_eq!(actual, 10);
}
