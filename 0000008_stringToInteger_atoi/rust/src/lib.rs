pub struct Solution;

impl Solution {
    pub fn my_atoi(s: String) -> i32 {
        let mut negative: bool = false;
        let mut answer: i32 = 0;
        let mut can_read_sign = true;
        for letter in s.chars() {
            if letter >= '0' && letter <= '9' {
                let digit = letter.to_digit(10).map(|d| d as i32);
                if let Some(d) = digit {
                    can_read_sign = false;
                    let signed_digit = if negative { -d } else { d };
                    answer = answer.saturating_mul(10).saturating_add(signed_digit);
                }
            } else if letter == '-' && can_read_sign {
                negative = true;
                can_read_sign = false;
            } else if letter == '+' && can_read_sign {
                negative = false;
                can_read_sign = false;
            } else if letter == ' ' && can_read_sign {
                continue;
            } else {
                break;
            }
        }
        answer
    }
}
