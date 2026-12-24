//! Private helpers of the uncertain forms: forward-mode derivatives, range warnings, corners.

#![expect(
    clippy::indexing_slicing,
    clippy::float_cmp,
    clippy::neg_cmp_op_on_partial_ord,
    reason = "fixed-size arrays indexed by loops of their own length; exact tests of a range edge; a NaN std_dev must fail the test u > 0"
)]

use crate::float::Float;
use crate::uncertain::{Propagated, Unavailable, UncertainError, Warning, WarningKind};

/// A private value with partial derivatives (forward mode), in `f64`.
#[derive(Clone, Copy)]
pub(crate) struct D<const N: usize> {
    pub(crate) v: f64,
    pub(crate) d: [f64; N],
}

impl<const N: usize> D<N> {
    /// Input number `i` with value `v`.
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        d[i] = 1.0;
        Self { v, d }
    }
    /// A constant.
    pub(crate) fn c(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    fn chain(self, v: f64, f: f64) -> Self {
        let mut d = self.d;
        for x in &mut d {
            *x *= f;
        }
        Self { v, d }
    }
    pub(crate) fn sqrt(self) -> Self {
        let r = Float::sqrt(self.v);
        self.chain(r, 0.5 / r)
    }
    pub(crate) fn exp(self) -> Self {
        let r = Float::exp(self.v);
        self.chain(r, r)
    }
    pub(crate) fn exp_m1(self) -> Self {
        self.chain(Float::exp_m1(self.v), Float::exp(self.v))
    }
    pub(crate) fn ln(self) -> Self {
        self.chain(Float::ln(self.v), 1.0 / self.v)
    }
    pub(crate) fn ln_1p(self) -> Self {
        self.chain(Float::ln_1p(self.v), 1.0 / (1.0 + self.v))
    }
    pub(crate) fn sin(self) -> Self {
        self.chain(Float::sin(self.v), Float::cos(self.v))
    }
    pub(crate) fn cos(self) -> Self {
        self.chain(Float::cos(self.v), -Float::sin(self.v))
    }
    /// `atan2(self, x)`.
    pub(crate) fn atan2(self, x: Self) -> Self {
        let den = self.v * self.v + x.v * x.v;
        let mut d = [0.0; N];
        for (i, di) in d.iter_mut().enumerate() {
            *di = (x.v * self.d[i] - self.v * x.d[i]) / den;
        }
        Self {
            v: Float::atan2(self.v, x.v),
            d,
        }
    }
}

impl<const N: usize> core::ops::Add for D<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d) {
            *x += y;
        }
        Self { v: self.v + o.v, d }
    }
}
impl<const N: usize> core::ops::Sub for D<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d) {
            *x -= y;
        }
        Self { v: self.v - o.v, d }
    }
}
impl<const N: usize> core::ops::Mul for D<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for (i, x) in d.iter_mut().enumerate() {
            *x = self.d[i] * o.v + self.v * o.d[i];
        }
        Self { v: self.v * o.v, d }
    }
}
impl<const N: usize> core::ops::Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for (i, x) in d.iter_mut().enumerate() {
            *x = (self.d[i] * o.v - self.v * o.d[i]) / (o.v * o.v);
        }
        Self { v: self.v / o.v, d }
    }
}
impl<const N: usize> core::ops::Add<f64> for D<N> {
    type Output = Self;
    fn add(self, o: f64) -> Self {
        Self {
            v: self.v + o,
            d: self.d,
        }
    }
}
impl<const N: usize> core::ops::Sub<f64> for D<N> {
    type Output = Self;
    fn sub(self, o: f64) -> Self {
        Self {
            v: self.v - o,
            d: self.d,
        }
    }
}
impl<const N: usize> core::ops::Mul<f64> for D<N> {
    type Output = Self;
    fn mul(self, o: f64) -> Self {
        self.chain(self.v * o, o)
    }
}
impl<const N: usize> core::ops::Mul<D<N>> for f64 {
    type Output = D<N>;
    fn mul(self, o: D<N>) -> D<N> {
        o * self
    }
}
impl<const N: usize> core::ops::Div<D<N>> for f64 {
    type Output = D<N>;
    fn div(self, o: D<N>) -> D<N> {
        D::c(self) / o
    }
}
impl<const N: usize> core::ops::Sub<D<N>> for f64 {
    type Output = D<N>;
    fn sub(self, o: D<N>) -> D<N> {
        D::c(self) - o
    }
}
impl<const N: usize> core::ops::Add<D<N>> for f64 {
    type Output = D<N>;
    fn add(self, o: D<N>) -> D<N> {
        o + self
    }
}

/// Adds a `near_limit` warning for the first input whose value plus or minus 2 standard
/// deviations leaves `[lo, hi]` (`(limit, open)`); keeps a warning that is already there.
pub(crate) fn add_range_warnings<T: Float, const N: usize>(
    p: &mut Propagated<T, N>,
    names: [&'static str; N],
    values: [T; N],
    std_devs: [T; N],
    lo: [Option<(f64, bool)>; N],
    hi: [Option<(f64, bool)>; N],
) {
    if p.output.warning.is_some() {
        return;
    }
    for i in 0..N {
        let (v, u) = (values[i].to_f64(), std_devs[i].to_f64());
        if !(u > 0.0) {
            continue;
        }
        let below = lo[i].is_some_and(|(l, open)| v - 2.0 * u < l || (open && v - 2.0 * u == l));
        let above = hi[i].is_some_and(|(h, open)| v + 2.0 * u > h || (open && v + 2.0 * u == h));
        if below || above {
            p.output.warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: names[i],
            });
            return;
        }
    }
}

/// A corner: the step `s` of the value across a seam is small, so the result stays, with the
/// warning, `std_dev = u + s` and the gradient scaled to agree. A jump gives an error.
pub(crate) fn apply_corner<T: Float, const N: usize>(
    p: &mut Propagated<T, N>,
    s: f64,
    input: &'static str,
) -> Result<(), UncertainError> {
    let u = p.output.std_dev.to_f64();
    if s > 0.01 * u {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the formula changes within 2 standard deviations and the value jumps",
        }));
    }
    p.output.warning.get_or_insert(Warning {
        kind: WarningKind::NearLimit,
        input,
    });
    if s > 0.0 {
        p.output.std_dev = T::from_f64(u + s);
        if u > 0.0 {
            for g in &mut p.gradient {
                *g = T::from_f64(g.to_f64() * (u + s) / u);
            }
        }
    }
    Ok(())
}

/// The `_u` and `_propagate` pair for a function of `N` real inputs. `$imp(kind, values,
/// std_devs, correlation, strict)`: `strict` is true for `_propagate`.
macro_rules! forms {
    ($n:literal, $u:ident, $prop:ident, $plain:ident, $what:expr, $imp:ident, $kind:expr,
     ($($arg:ident),+), ($($ex:expr),+), $exarr:expr, $zarr:expr, $note:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, " with a standard deviation.")]
        ///
        /// One [`Measured`](crate::uncertain::Measured) for each real input, in the order of the
        /// plain function. The value has the same bits as the plain result. A warning
        /// `near_limit` names an input whose value plus or minus 2 standard deviations leaves its
        /// range.
        #[doc = $note]
        ///
        /// # Errors
        ///
        /// [`crate::uncertain::UncertainError::Plain`] for an error of the plain call, [`crate::uncertain::UncertainError::BadStdDev`]
        /// for a standard deviation that is negative, infinite or NaN, and
        /// [`crate::uncertain::UncertainError::Unavailable`] when the output has no correct standard deviation.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::{", stringify!($u), ", uncertain::Measured};")]
        $( #[doc = concat!("let ", stringify!($arg), " = Measured::new(", stringify!($ex), "_f64, 0.01).unwrap();")] )+
        #[doc = concat!("let r = ", stringify!($u), "(", stringify!($($arg),+), ").unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            $($arg: $crate::uncertain::Measured<T>),+
        ) -> Result<$crate::uncertain::Uncertain<T>, $crate::uncertain::UncertainError> {
            Ok($imp(
                $kind,
                [$($arg.value()),+],
                [$($arg.std_dev()),+],
                None,
                false,
            )?
            .output)
        }

        #[doc = concat!("The lower-level form of [`", stringify!($u), "`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient, also of an exact input.")]
        ///
        /// At a point where an output has no finite single slope this form gives
        /// [`crate::uncertain::UncertainError::Unavailable`] also when all inputs are exact.
        ///
        /// # Errors
        ///
        /// As the `_u` form, and [`crate::uncertain::UncertainError::BadCorrelation`] for a matrix that is not
        /// symmetric, has a diagonal other than 1, or is not positive semidefinite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_compressible::", stringify!($prop), ";")]
        #[doc = concat!("let p = ", stringify!($prop), "(", stringify!($exarr), ", ", stringify!($zarr), ", None).unwrap();")]
        /// assert_eq!(p.output.std_dev, 0.0);
        /// ```
        pub fn $prop<T: Float>(
            values: [T; $n],
            std_devs: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
        ) -> Result<$crate::uncertain::Propagated<T, $n>, $crate::uncertain::UncertainError> {
            $imp($kind, values, std_devs, correlation, true)
        }
    };
}
pub(crate) use forms;
