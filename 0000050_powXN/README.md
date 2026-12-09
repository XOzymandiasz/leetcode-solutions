# 50. Pow(x, n)

[All Solutions](../) · [LeetCode problem](https://leetcode.com/problems/powx-n/)

**Difficulty** Medium

## Problem

Compute `x` raised to the signed integer power `n`. For example, `2^10` is `1024` and `2^-2` is `0.25`.

## Approach

Use exponentiation by squaring. Start with a result of `1.0` and get the magnitude of `n` with `unsigned_abs()`, which also handles `i32::MIN`. While the exponent is positive, multiply the result by the current base if the exponent is odd. Then square the base and halve the exponent using integer division.

For a negative exponent and `abs(x) < 1`, take the reciprocal after the loop. This avoids rounding `1.0 / x` before repeated squaring, which can amplify the error when the magnitude of `x` is close to one. For a negative exponent and `abs(x) >= 1`, start with the reciprocal so the intermediate power stays bounded.

## Complexity

- **Time** `O(log(1 + abs(n)))` for nonzero `n` because each iteration halves the exponent. The zero case takes constant time.
- **Auxiliary space** `O(1)`.

## LeetCode Performance

| Language | Runtime | Memory |
|----------|---------|--------|
| Rust | 0 ms (beats 100.00%) | 2.38 MB (beats 30.77%) |

## Rust

[Source](./rust/src/lib.rs) · [Tests](./rust/tests/solution_test.rs)

```bash
cargo test --manifest-path rust/Cargo.toml
```
