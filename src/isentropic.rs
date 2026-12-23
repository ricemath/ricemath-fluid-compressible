//! Isentropic flow of a perfect gas: the stagnation ratios and the area ratio at a Mach number.
//!
//! Row: seed. Spec: `spec/isentropic.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `isentropic_*`.
//!
//! With `q = (gamma - 1) M^2 / 2` (computed as `((gamma - 1) * M) * M * 1/2`):
//!
//! ```text
//! T0/T     = 1 + q
//! p0/p     = (1 + q)^(gamma / (gamma - 1))          = exp(gamma / (gamma - 1) * ln_1p(q))
//! rho0/rho = (1 + q)^(1 / (gamma - 1))              = exp(ln_1p(q) / (gamma - 1))
//! A/A*     = (1/M) ((2 + (gamma - 1) M^2) / (gamma + 1))^((gamma + 1) / (2 (gamma - 1)))
//!          = exp(e * ln_1p(d) - ln(M)),  d = (gamma - 1) (M - 1) (M + 1) / (gamma + 1),
//!                                        e = (gamma + 1) / ((gamma - 1) * 2)
//! ```
//!
//! The forms with `ln_1p` keep their accuracy when `gamma` is near 1: the power form loses
//! about `1 / (gamma - 1)` units in the last place (design point C7 of `PLAN.md`). A result
//! above the largest value of the type is [`Error::NoValue`].

use crate::error::{Error, check_gamma, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, finish};

/// `(gamma - 1) M^2 / 2`, computed as `((gamma - 1) * M) * M * 1/2`.
pub(crate) fn half_gamma_minus_one_mach_squared<T: Float>(gamma: T, mach: T) -> T {
    (gamma - T::ONE) * mach * mach * T::HALF
}

/// Use this to find how much colder the moving gas is than the same gas at rest. You need it to
/// find the gas temperature from the temperature in the tank.
///
/// The stagnation temperature ratio `T0/T = 1 + (gamma - 1) M^2 / 2`.
///
/// `gamma` is the ratio of specific heats of a perfect gas (finite, greater than 1) and
/// `mach` the Mach number (finite, at least 0).
///
/// # Usage
///
/// Use for `T0/T` at a Mach number in isentropic (loss-free) flow.
/// From a ratio to the Mach number, use [`isentropic_mach_from_temperature_ratio`](crate::isentropic_mach_from_temperature_ratio).
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and >= 0.
/// Prefer `f64` for large Mach: `f32` results overflow sooner.
/// Mistake: the result is `T0/T`, not `T/T0`; apply it to absolute temperatures (K).
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not >= 0.
/// - [`Error::NoValue`]: the result is above the largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::isentropic_temperature_ratio;
/// // Air at Mach 2: T0/T = 1.8.
/// let r = isentropic_temperature_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 1.8).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`isentropic_mach_from_temperature_ratio`](crate::isentropic_mach_from_temperature_ratio): the inverse.
/// - [`isentropic_pressure_ratio`]: `p0/p` at the same state.
/// - [`isentropic_density_ratio`]: `rho0/rho` at the same state.
///
/// # How it fits
///
/// Use [`crate::isentropic_inverse::isentropic_mach_from_temperature_ratio`] to recover the Mach
/// number from this ratio.
///
/// The result compares the temperature at rest with the temperature in the moving gas. The formula
/// adds the heating due to stopping the flow to a ratio of one. The [isentropic-flow
/// relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. It accepts
/// Mach 0 and above, and reports a result too large for the number type.
pub fn isentropic_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    value(T::ONE + half_gamma_minus_one_mach_squared(gamma, mach))
}

/// Use this to find how much lower the pressure is in the moving gas than in the same gas at rest.
/// You need it to find the pressure along a nozzle from the pressure in the tank.
///
/// The stagnation pressure ratio `p0/p = (1 + (gamma - 1) M^2 / 2)^(gamma / (gamma - 1))`.
///
/// Computed as `exp(gamma / (gamma - 1) * ln_1p(q))`. Inputs as
/// [`isentropic_temperature_ratio`].
///
/// # Usage
///
/// Use for `p0/p` at a Mach number in isentropic (loss-free) flow.
/// For the total pressure loss of a shock, use [`normal_shock_total_pressure_ratio`](crate::normal_shock_total_pressure_ratio).
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and >= 0.
/// Prefer `f64` for large Mach: `f32` results overflow sooner.
/// Mistake: the result is `p0/p`, not `p/p0`; apply it to absolute, not gauge, pressures.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not >= 0.
/// - [`Error::NoValue`]: the result is above the largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::isentropic_pressure_ratio;
/// // Air at Mach 2: p0/p = 1.8^3.5.
/// let r = isentropic_pressure_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 1.8_f64.powf(3.5)).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`isentropic_mach_from_pressure_ratio`](crate::isentropic_mach_from_pressure_ratio): the inverse.
/// - [`isentropic_density_ratio`]: `rho0/rho` at the same state.
/// - [`normal_shock_total_pressure_ratio`](crate::normal_shock_total_pressure_ratio): the total pressure ratio across a shock.
///
/// # How it fits
///
/// Use [`crate::isentropic_inverse::isentropic_mach_from_pressure_ratio`] when the pressure ratio
/// is known instead of the Mach number.
///
/// The result compares pressure at rest with pressure in the moving gas. The calculation raises the
/// temperature ratio to a power using a logarithm, which undoes an exponential. The
/// [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the
/// method. A logarithm evaluated near one reduces rounding loss when gamma is close to one.
pub fn isentropic_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value((gamma / (gamma - T::ONE) * q.ln_1p()).exp())
}

/// Use this to find how much less dense the moving gas is than the same gas at rest. You need it to
/// find the gas density along a flow.
///
/// The stagnation density ratio `rho0/rho = (1 + (gamma - 1) M^2 / 2)^(1 / (gamma - 1))`.
///
/// Computed as `exp(ln_1p(q) / (gamma - 1))`. Inputs as [`isentropic_temperature_ratio`].
///
/// # Usage
///
/// Use for `rho0/rho` at a Mach number in isentropic (loss-free) flow.
/// For the pressure, use [`isentropic_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and >= 0.
/// Prefer `f64` for large Mach: `f32` results overflow sooner.
/// Mistake: the result is `rho0/rho`, not `rho/rho0`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not >= 0.
/// - [`Error::NoValue`]: the result is above the largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::isentropic_density_ratio;
/// // Air at Mach 2: rho0/rho = 1.8^2.5.
/// let r = isentropic_density_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 1.8_f64.powf(2.5)).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`isentropic_mach_from_density_ratio`](crate::isentropic_mach_from_density_ratio): the inverse.
/// - [`isentropic_pressure_ratio`]: `p0/p` at the same state.
/// - [`isentropic_temperature_ratio`]: `T0/T` at the same state.
///
/// # How it fits
///
/// Combine this with [`isentropic_temperature_ratio`] to relate density, temperature and pressure.
///
/// The result compares density at rest with density in the moving gas. The calculation raises the
/// temperature ratio to a power set by gamma. The [isentropic-flow
/// relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the method. The logarithm
/// form keeps small temperature changes when gamma is near one.
pub fn isentropic_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value((q.ln_1p() / (gamma - T::ONE)).exp())
}

/// Use this to find how large the flow area must be at a given Mach number, compared with the
/// narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.
///
/// The area ratio `A/A*` of isentropic flow: the flow area at Mach `M` over the area where
/// the flow is sonic.
///
/// `A/A* = (1/M) ((2 + (gamma - 1) M^2) / (gamma + 1))^((gamma + 1) / (2 (gamma - 1)))`,
/// computed as `exp(e * ln_1p(d) - ln(M))` with `d = (gamma - 1) (M - 1) (M + 1) / (gamma + 1)`
/// and `e = (gamma + 1) / ((gamma - 1) * 2)`. It is 1 at Mach 1 and greater than 1 at every
/// other Mach number. `mach` must be greater than 0 (`A/A*` is infinite at Mach 0).
///
/// # Usage
///
/// Use for the area ratio `A/A*` at a Mach number in isentropic (loss-free) flow.
/// For stagnation ratios, use [`isentropic_pressure_ratio`] and its siblings.
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and > 0.
/// Prefer `f64` for large Mach: `f32` results overflow sooner.
/// Mistake: Mach 0 is rejected (`A/A*` is infinite there).
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not > 0.
/// - [`Error::NoValue`]: the result is above the largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::isentropic_area_ratio;
/// // Air at Mach 2: A/A* = 1.6875.
/// let r = isentropic_area_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 1.6875).abs() < 1e-14);
/// assert_eq!(isentropic_area_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`isentropic_mach_from_area_ratio`](crate::isentropic_mach_from_area_ratio): the inverse, with a branch choice.
/// - [`isentropic_pressure_ratio`]: `p0/p` at the same state.
/// - [`fanno_total_pressure_ratio`](crate::fanno_total_pressure_ratio): the same expression, read as Fanno `p0/p0*`.
///
/// # How it fits
///
/// Use [`crate::isentropic_inverse::isentropic_mach_from_area_ratio`] with a chosen branch to turn
/// a nozzle area ratio into a Mach number.
///
/// The result compares the local flow area with the area where the same flow would reach Mach 1.
/// The formula balances the amount of gas crossing each area with the change in density and speed.
/// The [isentropic-flow relations](https://en.wikipedia.org/wiki/Isentropic_process) supplies the
/// method. Mach must be positive, and both sides of Mach 1 can give the same area ratio.
pub fn isentropic_area_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let gm1 = gamma - T::ONE;
    let gp1 = gamma + T::ONE;
    let d = gm1 * ((mach - T::ONE) * (mach + T::ONE)) / gp1;
    let e = gp1 / (gm1 * T::TWO);
    value((e * d.ln_1p() - mach.ln()).exp())
}

/// The exact partial derivatives `[d/dgamma, d/dMach]` of the four ratios, in `f64`.
/// `kind`: 0 temperature, 1 pressure, 2 density, 3 area.
fn ratio_gradient(kind: u8, v: f64, g: f64, m: f64) -> [f64; 2] {
    let t = 1.0 + (g - 1.0) * m * m * 0.5;
    let (t_g, t_m) = (m * m * 0.5, (g - 1.0) * m);
    match kind {
        0 => [t_g, t_m],
        1 | 2 => {
            let (a, da) = if kind == 1 {
                (g / (g - 1.0), -1.0 / ((g - 1.0) * (g - 1.0)))
            } else {
                (1.0 / (g - 1.0), -1.0 / ((g - 1.0) * (g - 1.0)))
            };
            [v * (da * Float::ln(t) + a * t_g / t), v * a * t_m / t]
        }
        _ => {
            let gp1 = g + 1.0;
            let d = (g - 1.0) * (m * m - 1.0) / gp1;
            let e = gp1 / ((g - 1.0) * 2.0);
            let de = -1.0 / ((g - 1.0) * (g - 1.0));
            let l = Float::ln_1p(d);
            let d_g = (m * m - 1.0) * 2.0 / (gp1 * gp1);
            let d_m = 2.0 * (g - 1.0) * m / gp1;
            [
                v * (de * l + e * d_g / (1.0 + d)),
                v * (e * d_m / (1.0 + d) - 1.0 / m),
            ]
        }
    }
}

fn ratio_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = match kind {
        0 => isentropic_temperature_ratio(values[0], values[1]),
        1 => isentropic_pressure_ratio(values[0], values[1]),
        2 => isentropic_density_ratio(values[0], values[1]),
        _ => isentropic_area_ratio(values[0], values[1]),
    }?;
    let grad = ratio_gradient(kind, plain.to_f64(), values[0].to_f64(), values[1].to_f64());
    finish(
        plain,
        grad,
        values,
        std_devs,
        correlation,
        ["gamma", "mach"],
        [Some((1.0, true)), Some((0.0, kind == 3))],
    )
}

macro_rules! ratio_uncertain {
    ($kind:expr, $u:ident, $prop:ident, $plain:ident, $what:expr) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, " with a standard deviation.")]
        ///
        /// The value has the same bits as the plain result. A warning `near_limit` names an
        /// input whose value plus or minus 2 standard deviations leaves its range. The area ratio
        /// has slope 0 at Mach 1 and no other seam.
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
            gamma: Measured<T>,
            mach: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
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
        ) -> Result<Propagated<T, 2>, UncertainError> {
            ratio_propagate($kind, values, std_devs, correlation)
        }
    };
}

ratio_uncertain!(
    0,
    isentropic_temperature_ratio_u,
    isentropic_temperature_ratio_propagate,
    isentropic_temperature_ratio,
    "the temperature ratio"
);
ratio_uncertain!(
    1,
    isentropic_pressure_ratio_u,
    isentropic_pressure_ratio_propagate,
    isentropic_pressure_ratio,
    "the pressure ratio"
);
ratio_uncertain!(
    2,
    isentropic_density_ratio_u,
    isentropic_density_ratio_propagate,
    isentropic_density_ratio,
    "the density ratio"
);
ratio_uncertain!(
    3,
    isentropic_area_ratio_u,
    isentropic_area_ratio_propagate,
    isentropic_area_ratio,
    "the area ratio"
);

#[cfg(test)]
mod tests {
    use super::{
        isentropic_area_ratio, isentropic_density_ratio, isentropic_pressure_ratio,
        isentropic_temperature_ratio,
    };
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn mach_zero_and_one() {
        for g in [1.4_f64, 1.1, 5.0 / 3.0] {
            assert_eq!(isentropic_temperature_ratio(g, 0.0), Ok(1.0));
            assert_eq!(isentropic_pressure_ratio(g, 0.0), Ok(1.0));
            assert_eq!(isentropic_density_ratio(g, 0.0), Ok(1.0));
            assert_eq!(isentropic_area_ratio(g, 1.0), Ok(1.0));
        }
        assert_eq!(isentropic_area_ratio(1.4_f32, 1.0), Ok(1.0));
    }

    #[test]
    fn errors() {
        assert!(matches!(
            isentropic_area_ratio(1.4_f64, 0.0),
            Err(Error::InvalidInput { name: "mach", .. })
        ));
        assert!(matches!(
            isentropic_pressure_ratio(1.0_f32, 1.0),
            Err(Error::InvalidInput { name: "gamma", .. })
        ));
        assert!(matches!(
            isentropic_pressure_ratio(1.4_f32, 1e20),
            Err(Error::NoValue { .. })
        ));
        let r = isentropic_temperature_ratio(1.4_f64, 1e10).unwrap();
        assert!(Float::abs(r / 2e19 - 1.0) < 4.0 * f64::EPSILON);
    }
}
