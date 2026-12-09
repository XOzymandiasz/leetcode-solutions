pub struct Solution;

impl Solution {
    pub fn my_pow(x: f64, n: i32) -> f64 {
        let mut result = 1.0;
        let invert_at_end = n < 0 && x.abs() < 1.0;
        let mut base = if n < 0 && !invert_at_end { 1.0 / x } else { x };
        let mut exponent = n.unsigned_abs();
        while exponent > 0 {
            if exponent % 2 == 1 {
                result *= base;
            }
            base *= base;
            exponent /= 2;
        }

        if invert_at_end { 1.0 / result } else { result }
    }
}
