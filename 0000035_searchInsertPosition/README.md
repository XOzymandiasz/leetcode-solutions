# 35. Search Insert Position

[All Solutions](../) · [LeetCode problem](https://leetcode.com/problems/search-insert-position/)

**Difficulty** Easy

## Problem

Given a sorted array of distinct integers, return the zero-based index of the target or the index where it belongs. For example, with `[2, 6, 9, 14, 21, 30]` and target `8`, return `2` because `8` belongs before `9`.

## Approach

Use binary search with decreasing jump sizes. The variable `index` counts how many elements have been confirmed to be smaller than the target. Start at `0` with `jump` set to the smallest power of two greater than or equal to the array length.

Try to advance to `index + jump`. If that position is within the array length and the element immediately before it is smaller than the target, every element before that position is also smaller, so advance `index`. Halve `jump` after each attempt.

When `jump` reaches zero, `index` is the first position whose value is at least the target. If every value is smaller, `index` equals the array length.

## Complexity

- **Time** `O(log n)` because each iteration halves the jump size.
- **Auxiliary space** `O(1)`.

## LeetCode Performance

| Language | Runtime | Memory |
|----------|---------|--------|
| Rust | 0 ms (beats 100.00%) | 2.38 MB (beats 2.75%) |

## Rust

[Source](./rust/src/lib.rs) · [Tests](./rust/tests/solution_test.rs)

```bash
cargo test --manifest-path rust/Cargo.toml
```
