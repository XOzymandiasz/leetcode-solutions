# 55. Jump Game
[All Solutions](../)

🟡 Difficulty: Medium

[Problem on LeetCode](https://leetcode.com/problems/jump-game/)

---

## 🧩 Problem

Start at index `0` in `nums`. At each index `i`, you can jump forward by up to `nums[i]` positions. Return whether you can reach the last index.

- `[2, 3, 1, 1, 4]` returns `true` because you can jump from index `0` to `1`, then to `4`.
- `[3, 2, 1, 0, 4]` returns `false` because the farthest reachable index is `3`.

**Constraints**

- `1 <= nums.length <= 10^4`
- `0 <= nums[i] <= 10^5`

---

## 🔍 Approach

Scan the array from left to right and track the farthest reachable index, starting at `0`. Since a jump can use any distance up to its maximum, every in-bounds index from `0` through `farthest` is reachable.

If the current index `i` is greater than `farthest`, return `false`. Otherwise, update `farthest` to `max(farthest, i + nums[i])`. Return `true` once `farthest` reaches or passes the last index.

---

## ⏱ Complexity

- **Time** `O(n)` in the worst case because each index is visited at most once.
- **Space** `O(1)` auxiliary space because the scan tracks a single reach limit.

---

## ⚡ Performance

| Language | Runtime | Memory |
|----------|---------|--------|
| Rust | 0 ms (beats 100.00%) | 2.13 MB (beats 88.08%) |

---

## 💻 Implementations

### 🦀 Rust

[Source](./rust/src/lib.rs) · [Tests](./rust/tests/solution_test.rs)

```rust
pub struct Solution;

impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
        let mut farthest = 0;

        for i in 0..nums.len() {
            if i > farthest {
                return false;
            }

            farthest = farthest.max(i + nums[i] as usize);

            if farthest >= nums.len() - 1 {
                return true;
            }
        }

        true
    }
}
```
