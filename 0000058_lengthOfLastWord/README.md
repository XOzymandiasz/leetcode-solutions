# 58. Length of Last Word

[All Solutions](../) · [LeetCode problem](https://leetcode.com/problems/length-of-last-word/)

**Difficulty** Easy

## Problem

Given a string of English letters and spaces, return the length of its last word. For example, `"  fly me   to   the moon  "` returns `4`.

## Approach

Iterate over the characters from right to left with `s.chars().rev()`. Skip trailing spaces, count the characters in the last word, and stop at the first space after counting starts.

## Complexity

- **Time** `O(n)` in the worst case, where `n` is the input length.
- **Auxiliary space** `O(1)` for the counter and flag.

## LeetCode Performance

| Language | Runtime | Memory |
|----------|---------|--------|
| Rust | 0 ms (beats 100.00%) | 2.15 MB (beats 63.57%) |

## Rust

[Source](./rust/src/lib.rs) · [Tests](./rust/tests/solution_test.rs)

Run the four parameterized cases from this directory.

```bash
cargo test --manifest-path rust/Cargo.toml
```
