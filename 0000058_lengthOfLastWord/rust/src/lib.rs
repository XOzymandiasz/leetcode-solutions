pub struct Solution;

impl Solution {
    pub fn length_of_last_word(s: String) -> i32 {
        let trimmed = s.trim();
        for (i, sign) in trimmed.chars().rev().enumerate() {
            if sign == ' ' {
                return i as i32;
            }
        }
        trimmed.len() as i32
    }
}
