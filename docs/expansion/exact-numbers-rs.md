# Exact numbers in the Rust source

An exact number has no measurement in it: an integer, a fraction of two integers in a formula,
a number that a standard defines, a mathematical constant. It is rounded to the float type one time only.

## Rule, parts a to g

- a. A fraction is two integers and one division (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with one constant.
- e. A mathematical constant comes from `core::f64::consts`, or is one constant with 17 significant digits and its formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is written as the source prints it, with the mark `cited`.

## Marks

- `// cited: <source>` on the line, or `// cited-begin: <source>` ... `// cited-end`.
- `// exact-ok: <reason>`: only a tolerance or a limit of an algorithm.
- `// exact-ok-begin: <reason>` ... `// exact-ok-end`: only a table of constants of rule e.

A mark with no text after the colon stops the check. The check reads each file up to `#[cfg(test)]`.

## Scope

`tools/exact_scope.txt` names 23 files. These 12 files are not in the scope (98 refused literals); a later task corrects them:

| File | Refused literals |
|---|---|
| src/pipeline.rs | 34 |
| src/uncertain_shock.rs | 21 |
| src/uncertain_part4.rs | 16 |
| src/uncertain_flow.rs | 15 |
| src/nozzle.rs | 2 |
| src/uncertain.rs | 2 |
| src/uncertain_conical.rs | 2 |
| src/uncertain_wave.rs | 2 |
| src/compression.rs | 1 |
| src/conical.rs | 1 |
| src/normal_shock.rs | 1 |
| src/uncertain_ops.rs | 1 |

`src/number.rs` is made by a tool and stays out.
