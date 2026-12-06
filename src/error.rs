//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments (`gamma` first), and computes nothing before they
//! pass. The first input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example
    /// `gamma <= 1`, a negative Mach number, or a Mach number below 1 for a normal shock).
    InvalidInput {
        /// The name of the argument (`"gamma"`, `"mach"`, `"beta"`, `"theta"`, `"ratio"`,
        /// `"value"`, `"nu"`, `"turn"`, `"mach2"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a
    /// ratio that no Mach number of the asked branch gives, a deflection above the maximum
    /// deflection, or a result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// The solver of an inverse function did not meet its stop rule within its step limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks the ratio of specific heats: finite and greater than 1 (name `"gamma"`).
pub(crate) fn check_gamma<T: Float>(gamma: T) -> Result<(), Error> {
    if gamma.is_finite() && gamma > T::ONE {
        Ok(())
    } else {
        Err(invalid("gamma", "must be finite and greater than 1"))
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and at least 1 (a Mach number of supersonic flow: normal and
/// oblique shocks, Prandtl-Meyer flow).
pub(crate) fn check_at_least_one<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 1"))
    }
}

/// Checks a wave angle `beta` in radians: finite, greater than 0 and at most `T::FRAC_PI_2`
/// (pi / 2 rounded to the type) (name `"beta"`).
pub(crate) fn check_wave_angle<T: Float>(beta: T) -> Result<(), Error> {
    if beta.is_finite() && beta > T::ZERO && beta <= T::FRAC_PI_2 {
        Ok(())
    } else {
        Err(invalid(
            "beta",
            "must be finite, greater than 0 and at most pi / 2",
        ))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_at_least_one, check_gamma, check_non_negative, check_positive,
        check_wave_angle, value,
    };

    #[test]
    fn checks_gamma() {
        assert_eq!(check_gamma(1.4_f64), Ok(()));
        assert_eq!(check_gamma(1.0_f32 + f32::EPSILON), Ok(()));
        for bad in [1.0, 0.5, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_gamma(bad),
                Err(Error::InvalidInput { name: "gamma", .. })
            ));
        }
    }

    #[test]
    fn checks_non_negative() {
        assert_eq!(check_non_negative("mach", 0.0_f64), Ok(()));
        assert_eq!(check_non_negative("mach", -0.0_f64), Ok(()));
        assert!(check_non_negative("mach", -1e-300_f64).is_err());
        assert!(check_non_negative("mach", f32::INFINITY).is_err());
    }

    #[test]
    fn checks_positive() {
        assert_eq!(check_positive("mach", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("ratio", 0.0_f64),
            Err(Error::InvalidInput { name: "ratio", .. })
        ));
    }

    #[test]
    fn checks_at_least_one() {
        assert_eq!(check_at_least_one("mach", 1.0_f64), Ok(()));
        assert!(check_at_least_one("mach", 1.0_f64 - f64::EPSILON).is_err());
        assert!(check_at_least_one("mach", f64::NAN).is_err());
    }

    #[test]
    fn checks_wave_angle() {
        assert_eq!(check_wave_angle(core::f64::consts::FRAC_PI_2), Ok(()));
        assert_eq!(check_wave_angle(core::f32::consts::FRAC_PI_2), Ok(()));
        assert!(check_wave_angle(0.0_f64).is_err());
        assert!(check_wave_angle(1.6_f64).is_err());
    }

    #[test]
    fn checks_value() {
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "mach",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input mach: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
