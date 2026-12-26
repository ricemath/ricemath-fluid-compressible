# Methods: uncertain

## Measured::new

Builds a value with its standard deviation (`Measured<T>`). The standard deviation must be finite and at least 0; else the result is `UncertainError::BadStdDev`. The value is stored as given (no check). This is a definition of the type, not a calculation.

## Measured::exact

Builds a value whose standard deviation is 0. This is a definition.

## Measured accessors

`Measured::value` returns the stored value and `Measured::std_dev` the stored standard deviation. They are plain accessors, covered by the entry `Measured::*`.

## finish (private, used by every `_u` and `_propagate` function)

The standard deviation of the output is `sqrt(sum_ij g_i g_j u_i u_j r_ij)` where `g` are the partial derivatives, `u` the standard deviations and `r` the correlation matrix (the identity when none is given). This is the first-order propagation of the law of propagation of uncertainty. The code works in `f64` and rounds once at the end. A negative variance (rounding) is 0; a derivative or a result that is not finite is `Unavailable`.
