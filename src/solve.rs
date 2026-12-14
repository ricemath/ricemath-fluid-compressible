//! The private bracketing solver of the inverse functions.
//!
//! Design point C6 (`PLAN.md`). [`solve_monotone`] finds `x` with `f(x) = target` for a
//! function `f` that is monotonic (rising or falling) between the ends of a bracket. Its
//! rule, in this order:
//!
//! 1. `f(lo)` and `f(hi)`. An error of `f` passes through unchanged (also in the later steps).
//! 2. The target is "inside" when it is between `f(lo)` and `f(hi)`, the ends included. When
//!    it is not inside, the bracket grows by [`Grow`]: `Up` sets `lo = hi` and `hi = 2 * hi`;
//!    `Down` sets `hi = lo` and `lo = lo / 2`; `No` does not grow. The growth stops with
//!    [`Error::NoValue`] when `hi` is not finite, when `lo` is 0, after 2200 growth steps, or
//!    at once for `No`.
//! 3. When `f(lo)` or `f(hi)` is equal to the target, that end is the result.
//! 4. Refinement, at most 200 steps; then [`Error::NoConvergence`]. A step takes the Illinois
//!    point (false position with the weight of an end halved when the same end moved two
//!    times in a row). It takes the middle of the bracket when the Illinois point is not
//!    strictly inside the bracket, or when the bracket is wider than half of its width two
//!    steps before (so the first step is a bisection). The new point replaces the end whose value has the same side of the target.
//!    The refinement stops when `f(x)` is equal to the target (result `x`), when the new point
//!    is equal to an end, or when `hi - lo <= 2 * EPSILON * max(|lo|, |hi|)`; the result is
//!    then the end whose value is nearer to the target.
//!
//! The solver uses no allocation and no other crate. The result is the root of the computed
//! `f` to the rounding of the bracket; the error that the rounding of `f` adds is the
//! condition of the problem (the fixture scale of an inverse function, `PLAN.md` design
//! point C9).

use crate::error::Error;
use crate::float::Float;

/// How the bracket of [`solve_monotone`] may grow when the target is not inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grow {
    /// The bracket does not grow: a target outside it gives `Error::NoValue`.
    No,
    /// `lo = hi`, `hi = 2 * hi` until the target is inside (a branch that ends at infinity).
    Up,
    /// `hi = lo`, `lo = lo / 2` until the target is inside (a branch that ends at 0).
    Down,
}

const GROWTH_STEPS: usize = 2200;
const REFINE_STEPS: usize = 200;

fn inside<T: Float>(a: T, b: T, target: T) -> bool {
    (a <= target && target <= b) || (b <= target && target <= a)
}

/// Evaluates the ends and grows the bracket until it contains the target.
fn grow_bracket<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: &F,
    lo: T,
    hi: T,
    grow: Grow,
    target: T,
) -> Result<(T, T, T, T), Error> {
    let (mut lo, mut hi) = (lo, hi);
    let mut f_lo = f(lo)?;
    let mut f_hi = f(hi)?;
    let mut steps = 0;
    while !inside(f_lo, f_hi, target) {
        steps += 1;
        if grow == Grow::No || steps > GROWTH_STEPS {
            return Err(no_value());
        }
        if grow == Grow::Up {
            lo = hi;
            f_lo = f_hi;
            hi = hi * T::TWO;
            if !hi.is_finite() {
                return Err(no_value());
            }
            f_hi = f(hi)?;
        } else {
            hi = lo;
            f_hi = f_lo;
            lo = lo * T::HALF;
            if lo == T::ZERO {
                return Err(no_value());
            }
            f_lo = f(lo)?;
        }
    }
    Ok((lo, hi, f_lo, f_hi))
}

/// Returns `x` in the bracket (after growth) with `f(x) = target`, for `f` monotonic in it.
/// The rule is in the module doc.
pub(crate) fn solve_monotone<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: F,
    lo: T,
    hi: T,
    grow: Grow,
    target: T,
) -> Result<T, Error> {
    let (mut lo, mut hi, f_lo, f_hi) = grow_bracket(&f, lo, hi, grow, target)?;
    if f_lo == target {
        return Ok(lo);
    }
    if f_hi == target {
        return Ok(hi);
    }
    // Residuals; the sign of `g_lo` is the side of `lo`.
    let (mut g_lo, mut g_hi) = (f_lo - target, f_hi - target);
    let (mut w_lo, mut w_hi) = (g_lo, g_hi);
    let lo_side_negative = g_lo < T::ZERO;
    let mut last_end = 0_i8; // -1: lo moved, 1: hi moved
    let mut widths = [hi - lo, hi - lo];
    for _ in 0..REFINE_STEPS {
        let width = hi - lo;
        if width <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) {
            break;
        }
        let mut x = hi - w_hi * (width / (w_hi - w_lo));
        let strictly_inside = x > lo && x < hi;
        if !strictly_inside || width > T::HALF * widths[0] {
            x = lo + width * T::HALF;
        }
        widths = [widths[1], width];
        if x <= lo || x >= hi {
            break;
        }
        let fx = f(x)?;
        if fx == target {
            return Ok(x);
        }
        let gx = fx - target;
        if (gx < T::ZERO) == lo_side_negative {
            lo = x;
            g_lo = gx;
            w_lo = gx;
            if last_end == -1 {
                w_hi = w_hi * T::HALF;
            }
            last_end = -1;
        } else {
            hi = x;
            g_hi = gx;
            w_hi = gx;
            if last_end == 1 {
                w_lo = w_lo * T::HALF;
            }
            last_end = 1;
        }
        if hi - lo <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) {
            return Ok(if g_lo.abs() <= g_hi.abs() { lo } else { hi });
        }
    }
    if hi - lo <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) || lo + (hi - lo) * T::HALF <= lo {
        return Ok(if g_lo.abs() <= g_hi.abs() { lo } else { hi });
    }
    Err(Error::NoConvergence {
        reason: "the bracketing solver reached its step limit",
    })
}

fn no_value() -> Error {
    Error::NoValue {
        reason: "no value of the branch gives the target",
    }
}

#[cfg(test)]
mod tests {
    use super::{Grow, solve_monotone};
    use crate::error::Error;
    use crate::float::Float;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        Float::abs(a - b) <= rel * Float::abs(b)
    }

    #[test]
    fn rising_and_falling() {
        let x = solve_monotone(|x: f64| Ok(x * x + x), 0.0, 10.0, Grow::No, 6.0).unwrap();
        assert!(close(x, 2.0, 4.0 * f64::EPSILON), "{x}");
        let x = solve_monotone(|x: f64| Ok(1.0 / x), 0.25, 4.0, Grow::No, 3.0).unwrap();
        assert!(close(x, 1.0 / 3.0, 4.0 * f64::EPSILON), "{x}");
        let x = solve_monotone(|x: f32| Ok(x * x * x), 0.0, 2.0, Grow::No, 0.125).unwrap();
        assert!(
            close(f64::from(x), 0.5, 4.0 * f64::from(f32::EPSILON)),
            "{x}"
        );
    }

    #[test]
    fn ends_and_no_value() {
        assert_eq!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.0, 1.0, Grow::No, 1.0),
            Ok(0.0)
        );
        assert_eq!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.0, 1.0, Grow::No, 2.0),
            Ok(1.0)
        );
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x), 0.0, 1.0, Grow::No, 2.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn growth() {
        let x = solve_monotone(|x: f64| Ok(x), 1.0, 2.0, Grow::Up, 1e300).unwrap();
        assert!(close(x, 1e300, 4.0 * f64::EPSILON), "{x}");
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x / (1.0 + x)), 1.0, 2.0, Grow::Up, 1.5),
            Err(Error::NoValue { .. })
        ));
        let x = solve_monotone(|x: f64| Ok(1.0 / x), 0.5, 1.0, Grow::Down, 1e30).unwrap();
        assert!(close(x, 1e-30, 4.0 * f64::EPSILON), "{x}");
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.5, 1.0, Grow::Down, 0.5),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn errors_pass_through() {
        let f = |x: f64| {
            if x > 0.5 {
                Err(Error::NoConvergence { reason: "test" })
            } else {
                Ok(x)
            }
        };
        assert_eq!(
            solve_monotone(f, 0.0, 1.0, Grow::No, 0.25),
            Err(Error::NoConvergence { reason: "test" })
        );
    }

    #[test]
    fn a_step_function_stops_at_the_jump() {
        let f = |x: f64| Ok(if x < 1.0 / 3.0 { 0.0 } else { 1.0 });
        let x = solve_monotone(f, 0.0, 1.0, Grow::No, 0.5).unwrap();
        assert!(close(x, 1.0 / 3.0, 4.0 * f64::EPSILON), "{x}");
    }

    #[test]
    fn mutation_growth_limit_and_no_growth_counts() {
        use core::cell::Cell;
        for (grow, expected) in [(Grow::Up, 2202), (Grow::No, 2)] {
            let calls = Cell::new(0);
            let result = solve_monotone(
                |_: f64| {
                    calls.set(calls.get() + 1);
                    assert!(calls.get() <= 2202);
                    Ok(0.0)
                },
                -1.0,
                0.0,
                grow,
                1.0,
            );
            assert!(matches!(result, Err(Error::NoValue { .. })));
            assert_eq!(calls.get(), expected);
        }
    }

    #[test]
    fn mutation_interpolation_and_safeguard_trace() {
        use core::cell::Cell;
        // A jump at 2: the first bisection is followed by two secants,
        // then bisection when the width has not halved in two steps.
        for shift in [-4.0, 0.0, 4.0] {
            let points: [f64; 7] = [0.0, 8.0, 4.0, 1.0, 1.75, 2.875, 2.03125];
            let calls = Cell::new(0);
            let stop = Error::NoConvergence {
                reason: "trace complete",
            };
            let result = solve_monotone(
                |x: f64| {
                    let index = calls.get();
                    assert_eq!(x.to_bits(), (points[index] + shift).to_bits());
                    calls.set(index + 1);
                    if index == points.len() - 1 {
                        return Err(stop);
                    }
                    Ok(if x < 2.0 + shift { 0.0 } else { 4.0 })
                },
                shift,
                8.0 + shift,
                Grow::No,
                1.0,
            );
            assert_eq!(result, Err(stop));
            assert_eq!(calls.get(), points.len());
        }
    }

    #[test]
    fn mutation_illinois_repeated_endpoint_weights() {
        use core::cell::Cell;
        // The plateau has residuals -1 and 3. Two high-end moves halve
        // the low weight: the next secants intersect at 1/7 and 1/91.
        for reflect in [false, true] {
            let points = [0.0, 8.0, 4.0, 1.0, 1.0 / 7.0, 1.0 / 91.0];
            let calls = Cell::new(0);
            let stop = Error::NoConvergence {
                reason: "weights checked",
            };
            let result = solve_monotone(
                |x: f64| {
                    let index = calls.get();
                    let expected = if reflect && index >= 2 {
                        8.0 - points[index]
                    } else {
                        points[index]
                    };
                    assert!(Float::abs(x - expected) <= 2.0 * f64::EPSILON);
                    calls.set(index + 1);
                    if index == points.len() - 1 {
                        return Err(stop);
                    }
                    let coordinate = if reflect { 8.0 - x } else { x };
                    Ok(if coordinate < 0.1 { 0.0 } else { 4.0 })
                },
                0.0,
                8.0,
                Grow::No,
                1.0,
            );
            assert_eq!(result, Err(stop));
            assert_eq!(calls.get(), points.len());
        }
    }

    #[test]
    fn mutation_tolerance_and_residual_ties() {
        use core::cell::Cell;
        for lo in [-1.0_f64, 1.0] {
            let hi = lo + 2.0 * f64::EPSILON;
            for (target, expected) in [(0.25, lo), (0.5, lo), (0.75, hi)] {
                let calls = Cell::new(0);
                let result = solve_monotone(
                    |x: f64| {
                        calls.set(calls.get() + 1);
                        Ok(if x.to_bits() == lo.to_bits() {
                            0.0
                        } else {
                            1.0
                        })
                    },
                    lo,
                    hi,
                    Grow::No,
                    target,
                )
                .unwrap();
                assert_eq!(result.to_bits(), expected.to_bits());
                assert_eq!(calls.get(), 2);
            }
        }
    }

    #[test]
    fn mutation_subnormal_midpoint_cannot_advance() {
        use core::cell::Cell;
        for lo in [f64::from_bits(1), -f64::from_bits(2)] {
            let hi = lo + f64::from_bits(1);
            for (target, expected) in [(0.25, lo), (0.5, lo), (0.75, hi)] {
                let calls = Cell::new(0);
                let result = solve_monotone(
                    |x: f64| {
                        calls.set(calls.get() + 1);
                        Ok(if x.to_bits() == lo.to_bits() {
                            0.0
                        } else {
                            1.0
                        })
                    },
                    lo,
                    hi,
                    Grow::No,
                    target,
                )
                .unwrap();
                assert_eq!(result.to_bits(), expected.to_bits());
                assert_eq!(calls.get(), 2);
            }
        }
    }

    #[test]
    fn mutation_refinement_selects_closer_endpoint_and_breaks_ties_low() {
        use core::cell::Cell;
        let lo = 1.0;
        let mid = lo + 2.0 * f64::EPSILON;
        let hi = lo + 4.0 * f64::EPSILON;
        for jump in [mid, hi] {
            for target in [0.25, 0.5, 0.75] {
                let calls = Cell::new(0);
                let result = solve_monotone(
                    |x: f64| {
                        calls.set(calls.get() + 1);
                        Ok(if x < jump { 0.0 } else { 1.0 })
                    },
                    lo,
                    hi,
                    Grow::No,
                    target,
                )
                .unwrap();
                let expected: f64 = match (jump.to_bits() == mid.to_bits(), target <= 0.5) {
                    (true, true) => lo,
                    (false, false) => hi,
                    _ => mid,
                };
                assert_eq!(result.to_bits(), expected.to_bits());
                assert_eq!(calls.get(), 3);
            }
        }
    }

    #[test]
    fn mutation_refinement_limit_is_an_error() {
        use core::cell::Cell;
        for reflect in [false, true] {
            let calls = Cell::new(0);
            let result = solve_monotone(
                |x: f64| {
                    calls.set(calls.get() + 1);
                    let coordinate = if reflect { -x } else { x };
                    Ok(if coordinate < f64::MIN_POSITIVE {
                        -f64::MIN_POSITIVE
                    } else {
                        f64::MAX
                    })
                },
                if reflect { -1.0 } else { 0.0 },
                if reflect { 0.0 } else { 1.0 },
                Grow::No,
                0.0,
            );
            assert_eq!(
                result,
                Err(Error::NoConvergence {
                    reason: "the bracketing solver reached its step limit"
                })
            );
            assert_eq!(calls.get(), 202);
        }
    }

    #[test]
    fn mutation_rounded_secant_uses_midpoint_instead_of_stopping() {
        use core::cell::Cell;
        for reflect in [false, true] {
            let points = [0.0_f64, 1.0, 0.5, if reflect { 0.75 } else { 0.25 }];
            let calls = Cell::new(0);
            let stop = Error::NoConvergence {
                reason: "rounded secant checked",
            };
            let result = solve_monotone(
                |x: f64| {
                    let index = calls.get();
                    assert_eq!(x.to_bits(), points[index].to_bits());
                    calls.set(index + 1);
                    if index == points.len() - 1 {
                        return Err(stop);
                    }
                    Ok(if reflect { 1.0 - x } else { x })
                },
                0.0,
                1.0,
                Grow::No,
                f64::from_bits(1),
            );
            assert_eq!(result, Err(stop));
            assert_eq!(calls.get(), points.len());
        }
    }
}

#[cfg(test)]
mod mutants_9_tests {
    use super::{Grow, solve_monotone};
    use core::cell::Cell;

    #[test]
    fn exact_root_stops_before_testing_its_residual_sign() {
        for falling in [false, true] {
            for (target, evaluations) in [(0.0_f64, 2), (0.5, 3), (1.0, 2)] {
                let calls = Cell::new(0);
                let result = solve_monotone(
                    |x: f64| {
                        calls.set(calls.get() + 1);
                        Ok(if falling { 1.0 - x } else { x })
                    },
                    0.0,
                    1.0,
                    Grow::No,
                    target,
                );
                let root = if falling { 1.0 - target } else { target };
                assert_eq!(result, Ok(root));
                assert_eq!(calls.get(), evaluations);
            }
        }
    }
}
