//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions do not use this module. A caller who wants no uncertainty never sees it.
//! The output variance is `sum_ij g_i g_j u_i u_j r_ij` with `g` the partial derivatives, `u` the
//! standard deviations and `r` the correlation matrix (identity when none is given). The
//! calculation runs in `f64` and rounds once at the end.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// One measured number: a value and its standard deviation.
///
/// ```
/// use ricemath_fluid_compressible::uncertain::Measured;
/// let m = Measured::new(2.0_f64, 0.1).unwrap();
/// assert_eq!((m.value(), m.std_dev()), (2.0, 0.1));
/// assert!(Measured::new(2.0_f64, -1.0).is_err());
/// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The value is not checked here: the function that receives it checks its range.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (`std_dev` 0).
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning on a result that is still complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value: the same bits as the plain result.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// A warning, if any.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` empty when not known).
    BadStdDev {
        /// The input.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave this error.
    Plain(Error),
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input } if input.is_empty() => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The full partial derivatives, also of an exact input.
    pub gradient: [T; N],
}

/// Checks the correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if r[i][i] != 1.0 {
            return bad("must have 1 on the diagonal");
        }
        for j in 0..i {
            let v = r[i][j];
            if !v.is_finite() || v != r[j][i] {
                return bad("must be symmetric and finite");
            }
        }
    }
    // Cholesky with a tolerance: a pivot below -tol fails, a pivot near 0 needs a zero column.
    let tol = 1e-12;
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = r[j][j];
        for k in 0..j {
            d -= l[j][k] * l[j][k];
        }
        if d < -tol {
            return bad("must be positive semidefinite");
        }
        if d <= tol {
            for i in j + 1..N {
                let mut s = r[i][j];
                for k in 0..j {
                    s -= l[i][k] * l[j][k];
                }
                if Float::abs(s) > 1e-9 {
                    return bad("must be positive semidefinite");
                }
            }
        } else {
            let p = Float::sqrt(d);
            l[j][j] = p;
            for i in j + 1..N {
                let mut s = r[i][j];
                for k in 0..j {
                    s -= l[i][k] * l[j][k];
                }
                l[i][j] = s / p;
            }
        }
    }
    Ok(())
}

/// The shared tail of every `_propagate` function: validates the standard deviations and the matrix,
/// forms `sqrt(g' C g)` and the warning, and rounds once to `T`.
///
/// `limits[i]` is `(lower, lower_is_open)` of input `i`, or `None` for no lower limit.
#[allow(clippy::too_many_arguments)]
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    grad: [f64; N],
    values: [T; N],
    std_devs: [T; N],
    corr: Option<&[[T; N]; N]>,
    names: [&'static str; N],
    limits: [Option<(f64, bool)>; N],
) -> Result<Propagated<T, N>, UncertainError> {
    let mut u = [0.0_f64; N];
    for i in 0..N {
        let s = std_devs[i];
        if !(s.is_finite() && s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: names[i] });
        }
        u[i] = s.to_f64();
    }
    let mut r = [[0.0_f64; N]; N];
    match corr {
        Some(c) => {
            for i in 0..N {
                for j in 0..N {
                    r[i][j] = c[i][j].to_f64();
                }
            }
            check_correlation(&r)?;
        }
        None => {
            for (i, row) in r.iter_mut().enumerate() {
                row[i] = 1.0;
            }
        }
    }
    let unavailable = |reason| UncertainError::Unavailable(Unavailable { reason });
    for g in grad {
        if !g.is_finite() {
            return Err(unavailable("the derivative is not finite"));
        }
    }
    let mut var = 0.0_f64;
    for i in 0..N {
        for j in 0..N {
            var += grad[i] * grad[j] * u[i] * u[j] * r[i][j];
        }
    }
    let sd = Float::sqrt(if var < 0.0 { 0.0 } else { var });
    if !sd.is_finite() {
        return Err(unavailable("the standard deviation is not finite"));
    }
    let mut warning = None;
    for i in 0..N {
        if let Some((lo, open)) = limits[i] {
            let low = values[i].to_f64() - 2.0 * u[i];
            if u[i] > 0.0 && (low < lo || (open && low == lo)) {
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: names[i],
                });
                break;
            }
        }
    }
    let mut gradient = [T::ZERO; N];
    for i in 0..N {
        gradient[i] = T::from_f64(grad[i]);
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(sd),
            warning,
        },
        gradient,
    })
}
