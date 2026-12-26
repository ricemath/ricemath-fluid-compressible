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
    /// # Usage
    ///
    /// Give one measured number for each real input of a `_u` function.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_compressible::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.5).is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`]: an input with no uncertainty.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (`std_dev` 0).
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_compressible::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`]: an input with a standard deviation.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Read the number back.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_compressible::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).value(), 3.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`].
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the standard deviation back.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_compressible::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`].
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
            Self::BadStdDev { input: "" } => {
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

/// Exact equality of two floats (NaN is never equal), without `==`.
fn same(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(core::cmp::Ordering::Equal)
}

/// Element `(i, j)` of a square matrix; NaN for an index out of range, which no caller reaches.
fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// Sets element `(i, j)` of a square matrix; an index out of range is ignored (no caller reaches it).
fn put<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(x) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *x = v;
    }
}

/// `s - sum_{k<j} l[i][k] l[j][k]`, subtracting the products one by one in order of `k`.
fn reduce<const N: usize>(mut s: f64, l: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    if let (Some(li), Some(lj)) = (l.get(i), l.get(j)) {
        for (a, b) in li.iter().zip(lj.iter()).take(j) {
            s -= a * b;
        }
    }
    s
}

/// Checks the correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if !same(at(r, i, i), 1.0) {
            return bad("must have 1 on the diagonal");
        }
        for j in 0..i {
            let v = at(r, i, j);
            if !v.is_finite() || !same(v, at(r, j, i)) {
                return bad("must be symmetric and finite");
            }
        }
    }
    // Cholesky with a tolerance: a pivot below -tol fails, a pivot near 0 needs a zero column.
    let tol = 1e-12;
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let sq = l
            .get(j)
            .map_or(0.0, |row| row.iter().take(j).map(|x| x * x).sum::<f64>());
        let d = at(r, j, j) - sq;
        if d < -tol {
            return bad("must be positive semidefinite");
        }
        if d <= tol {
            for i in j + 1..N {
                let s = reduce(at(r, i, j), &l, i, j);
                if Float::abs(s) > 1e-9 {
                    return bad("must be positive semidefinite");
                }
            }
        } else {
            let p = Float::sqrt(d);
            put(&mut l, j, j, p);
            for i in j + 1..N {
                let s = reduce(at(r, i, j), &l, i, j);
                put(&mut l, i, j, s / p);
            }
        }
    }
    Ok(())
}

/// The shared tail of every `_propagate` function: validates the standard deviations and the matrix,
/// forms `sqrt(g' C g)` and the warning, and rounds once to `T`.
///
/// `limits[i]` is `(lower, lower_is_open)` of input `i`, or `None` for no lower limit.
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
    for ((ui, s), name) in u.iter_mut().zip(std_devs).zip(names) {
        if !(s.is_finite() && s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *ui = s.to_f64();
    }
    let mut r = [[0.0_f64; N]; N];
    match corr {
        Some(c) => {
            for (r_row, c_row) in r.iter_mut().zip(c.iter()) {
                for (x, y) in r_row.iter_mut().zip(c_row.iter()) {
                    *x = y.to_f64();
                }
            }
            check_correlation(&r)?;
        }
        None => {
            for (i, row) in r.iter_mut().enumerate() {
                if let Some(x) = row.get_mut(i) {
                    *x = 1.0;
                }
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
    for ((gi, ui), r_row) in grad.iter().zip(u.iter()).zip(r.iter()) {
        for ((gj, uj), rij) in grad.iter().zip(u.iter()).zip(r_row.iter()) {
            var += gi * gj * ui * uj * rij;
        }
    }
    let sd = Float::sqrt(if var < 0.0 { 0.0 } else { var });
    if !sd.is_finite() {
        return Err(unavailable("the standard deviation is not finite"));
    }
    let mut warning = None;
    for (((limit, value_i), ui), name) in limits.iter().zip(values).zip(u.iter()).zip(names) {
        if let Some((lo, open)) = *limit {
            let low = value_i.to_f64() - 2.0 * ui;
            if *ui > 0.0 && (low < lo || (open && same(low, lo))) {
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: name,
                });
                break;
            }
        }
    }
    let gradient = grad.map(T::from_f64);
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(sd),
            warning,
        },
        gradient,
    })
}

macro_rules! two_input_forms {
    ($kind:expr, $u:ident, $prop:ident, $plain:ident, $what:expr, $imp:ident, $note:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, " with a standard deviation.")]
        ///
        /// The value has the same bits as the plain result. A warning `near_limit` names an
        /// input whose value plus or minus 2 standard deviations leaves its range.
        #[doc = $note]
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`]
        /// for a standard deviation that is negative, infinite or NaN.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::{", stringify!($u), ", uncertain::Measured};")]
        /// let g = Measured::new(1.4_f64, 0.01).unwrap();
        /// let m = Measured::new(2.0_f64, 0.05).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(g, m).unwrap();")]
        /// assert!(r.std_dev > 0.0 && r.warning.is_none());
        /// ```
        pub fn $u<T: Float>(
            gamma: $crate::uncertain::Measured<T>,
            mach: $crate::uncertain::Measured<T>,
        ) -> Result<$crate::uncertain::Uncertain<T>, $crate::uncertain::UncertainError> {
            Ok($prop(
                [gamma.value(), mach.value()],
                [gamma.std_dev(), mach.std_dev()],
                None,
            )?
            .output)
        }

        #[doc = concat!("The lower-level form of [`", stringify!($u), "`]: arrays `[gamma, mach]` of values and standard deviations, an optional correlation matrix, and the full gradient `[d/dgamma, d/dmach]`.")]
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1, or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::", stringify!($prop), ";")]
        #[doc = concat!("let p = ", stringify!($prop), "([1.4_f64, 2.0], [0.0, 0.0], None).unwrap();")]
        /// assert_eq!(p.output.std_dev, 0.0);
        /// ```
        pub fn $prop<T: Float>(
            values: [T; 2],
            std_devs: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<$crate::uncertain::Propagated<T, 2>, $crate::uncertain::UncertainError> {
            $imp($kind, values, std_devs, correlation)
        }
    };
}
pub(crate) use two_input_forms;

/// The `_u` and `_propagate` forms of an inverse function `(gamma, ratio) -> mach` without a branch.
macro_rules! ratio_inverse_forms {
    ($kind:expr, $u:ident, $prop:ident, $plain:ident, $what:expr, $imp:ident, $ex:expr) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, " with a standard deviation.")]
        ///
        /// The value has the same bits as the plain result. The derivative of the Mach number is
        /// exact. A warning `near_limit` names an input whose value plus or minus 2 standard
        /// deviations leaves its range. At the edge of the range the slope is not finite and the
        /// call gives an error.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] for an error of the plain call, [`UncertainError::BadStdDev`]
        /// for a standard deviation that is negative, infinite or NaN, and
        /// [`UncertainError::Unavailable`] where the slope is not finite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::{", stringify!($u), ", uncertain::Measured};")]
        /// let g = Measured::new(1.4_f64, 0.01).unwrap();
        #[doc = concat!("let r = Measured::new(", $ex, "_f64, 0.001).unwrap();")]
        #[doc = concat!("let m = ", stringify!($u), "(g, r).unwrap();")]
        /// assert!(m.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            gamma: $crate::uncertain::Measured<T>,
            ratio: $crate::uncertain::Measured<T>,
        ) -> Result<$crate::uncertain::Uncertain<T>, $crate::uncertain::UncertainError> {
            let exact = gamma.std_dev() <= T::ZERO && ratio.std_dev() <= T::ZERO;
            $crate::uncertain::exact_fallback(
                $prop(
                    [gamma.value(), ratio.value()],
                    [gamma.std_dev(), ratio.std_dev()],
                    None,
                ),
                exact,
                || $plain(gamma.value(), ratio.value()),
            )
        }

        #[doc = concat!("The lower-level form of [`", stringify!($u), "`]: arrays `[gamma, ratio]` of values and standard deviations, an optional correlation matrix, and the full gradient `[d/dgamma, d/dratio]`.")]
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`UncertainError::BadCorrelation`] for a bad matrix.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::", stringify!($prop), ";")]
        #[doc = concat!("let p = ", stringify!($prop), "([1.4_f64, ", $ex, "], [0.0, 0.0], None).unwrap();")]
        /// assert_eq!(p.output.std_dev, 0.0);
        /// ```
        pub fn $prop<T: Float>(
            values: [T; 2],
            std_devs: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<$crate::uncertain::Propagated<T, 2>, $crate::uncertain::UncertainError> {
            $imp($kind, values, std_devs, correlation)
        }
    };
}
pub(crate) use ratio_inverse_forms;

/// Adds the `near_limit` warning for an input whose value plus 2 standard deviations passes `hi`.
pub(crate) fn upper_warning<T: Float>(
    p: &mut Propagated<T, 2>,
    input: &'static str,
    value: f64,
    std_dev: f64,
    hi: f64,
    open: bool,
) {
    let top = value + 2.0 * std_dev;
    if p.output.warning.is_none() && std_dev > 0.0 && (top > hi || (open && same(top, hi))) {
        p.output.warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        });
    }
}

/// The `_u` rule for exact inputs: where the slope is not finite and no input has a standard
/// deviation, the plain value with standard deviation 0 comes back.
pub(crate) fn exact_fallback<T: Float>(
    result: Result<Propagated<T, 2>, UncertainError>,
    exact: bool,
    plain: impl FnOnce() -> Result<T, Error>,
) -> Result<Uncertain<T>, UncertainError> {
    match result {
        Ok(p) => Ok(p.output),
        Err(UncertainError::Unavailable(_)) if exact => Ok(Uncertain {
            value: plain()?,
            std_dev: T::ZERO,
            warning: None,
        }),
        Err(e) => Err(e),
    }
}
