# 8. String to Integer (atoi)
[All Solutions](../)

🟡 Difficulty: Medium

[Problem on LeetCode](https://leetcode.com/problems/string-to-integer-atoi/)

---

## 🧩 Problem

Convert a string to a signed 32-bit integer. Skip leading spaces, accept one optional `+` or `-`, and read consecutive decimal digits. Return `0` if there are no digits. Clamp out-of-range values to the nearest `i32` bound.

| Input | Output |
|-------|--------|
| `"  -42"` | `-42` |
| `"1337c0d3"` | `1337` |
| `"+ 1"` | `0` |
| `"-91283472332"` | `-2147483648` |

**Constraints**

- `0 <= s.length <= 200`
- The input contains English letters, digits, spaces, `+`, `-`, and `.`.

---

## 🔍 Approach

Scan the string from left to right. While `can_read_sign` is true, skip spaces and accept an optional sign. Clear the flag when a sign or the first digit is read. Stop on any character that the current state cannot consume.

For each digit, multiply the accumulated value by ten and add the digit with its sign. Applying the sign during accumulation lets negative inputs reach `i32::MIN`. Rust's `saturating_mul` and `saturating_add` keep the result within the bounds of `i32`.

---

## ⏱ Complexity

- **Time** `O(n)` because the loop examines each character at most once.
- **Space** `O(1)` auxiliary space for the accumulator and flags.

---

## ⚡ Performance

| Language | Runtime | Memory |
|----------|---------|--------|
| Rust | 0 ms (beats 100.00%) | 2.16 MB (beats 57.21%) |

---

## 💻 Implementations

### 🦀 Rust

[Source](./rust/src/lib.rs) · [Tests](./rust/tests/solution_test.rs)

```rust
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
```
