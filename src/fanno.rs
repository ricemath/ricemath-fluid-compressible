//! Fanno flow (adiabatic flow with friction in a duct of constant area): the ratios to the
//! sonic state and the friction parameter `4 f L* / D`.
//!
//! The specification is in `spec/fanno.yaml`. and property tests:
//! `tests/fanno.rs`.
//!
//! Public functions (the spec file holds the formula, the
//! input rules, the citations and the routes). A star is the sonic state of the same flow:
//!
//! ```text
//! pub fn fanno_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>     // T/T*
//! pub fn fanno_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // p/p*
//! pub fn fanno_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>         // rho/rho*
//! pub fn fanno_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>        // V/V*
//! pub fn fanno_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error>  // p0/p0*
//! pub fn fanno_friction_parameter<T: Float>(gamma: T, mach: T) -> Result<T, Error>    // 4 f L* / D
//! ```
//!
//! `f` is the Fanning friction factor (the Darcy factor is `4 f`), `L*` the duct length to
//! the sonic point, `D` the hydraulic diameter.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `gamma` (`crate::error::check_gamma`), then `mach`: finite and at least 0 for
//! `T/T*` and `V/V*` (`crate::error::check_non_negative`), finite and greater than 0 for the
//! others (`crate::error::check_positive`: they are infinite at Mach 0).
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`). With `g = gamma`,
//! `c = (g + 1) * 1/2`, `h = (g - 1) * 1/2`,
//! `q = crate::isentropic::half_gamma_minus_one_mach_squared(g, M)`, `w = (M - 1) * (M + 1)`,
//! `r = 1 / (M * M)`:
//!
//! ```text
//! T/T*     = c / (1 + q)
//! p/p*     = sqrt(c / (1 + q)) / M
//! rho/rho* = sqrt((r + h) / c)
//! V/V*     = sqrt(c / (r + h))                     (0 at Mach 0: r is infinite)
//! p0/p0*   = crate::isentropic::isentropic_area_ratio(g, M)
//! 4fL*/D:  u = w / (1 + q) and wr = w / (M * M) for M <= 1e4, else u = (1 - r) / (r + h), wr = 1 - r
//!          |u| <= 1/4:  (g + 1) / (2 * g) * L(u) + u * wr / g,
//!                       L(u) = ln(1 + u) - u by its series -u^2/2 + u^3/3 - ... until
//!                       |term| <= EPSILON * |sum| (at most 80 terms)
//!          |u| >  1/4:  ((g + 1) * (ln(c) - ln(r + h)) - u * ((g - 1) + 2 * r)) / (2 * g)
//! ```
//!
//! `u = (M^2 - 1) / (1 + q)` and `ln(1 + u) = ln(c) - ln(r + h)`. The textbook form
//! `(1 - M^2) / (g M^2) + (g + 1) / (2 g) ln(...)` cancels near Mach 1 and fails the fixture
//! rows of `M = 1 +- 2^-20`. Each result goes through `crate::error::value`.

use crate::error::{Error, check_gamma, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::isentropic::{half_gamma_minus_one_mach_squared, isentropic_area_ratio};
use crate::uncertain::{Propagated, UncertainError, finish, two_input_forms};

/// Use this to find how the gas temperature compares with its value at Mach 1 in a duct with friction.
///
/// The static temperature ratio `T/T* = (gamma + 1) / (2 + (gamma - 1) M^2)`.
/// Inputs: finite `gamma > 1` and finite `mach >= 0`.
///
/// # Usage
///
/// Use for the static temperature ratio `T/T*` in adiabatic duct flow with friction (Fanno flow).
/// For loss-free flow with area change, use [`isentropic_temperature_ratio`](crate::isentropic_temperature_ratio).
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and >= 0.
/// `f32` and `f64` work; prefer `f64` for very large Mach or more precision.
/// Mistake: `mach` is a Mach number, not a velocity in m/s.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not >= 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_temperature_ratio;
/// // Air at Mach 2.
/// let r = fanno_temperature_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 2.0 / 3.0).abs() < 1e-14);
/// assert_eq!(fanno_temperature_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_mach_from_temperature_ratio`](crate::fanno_mach_from_temperature_ratio): the inverse.
/// - [`fanno_pressure_ratio`]: `p/p*` of the same flow.
/// - [`rayleigh_temperature_ratio`](crate::rayleigh_temperature_ratio): `T/T*` with heat addition instead of friction.
///
/// # How it fits
///
/// Use [`crate::fanno_inverse::fanno_mach_from_temperature_ratio`] to recover the Mach number from this result.
///
/// The result compares the local temperature with the temperature at the sonic reference state.
/// Energy conservation relates the temperature drop to the increase in squared Mach number. The
/// [Fanno-flow relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must
/// be positive, and the ratio is one at Mach 1.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_temperature_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.
pub fn fanno_temperature_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value(c / (T::ONE + q))
}

/// Use this to find how the pressure compares with its value at Mach 1 in a duct with friction.
///
/// The static pressure ratio `p/p* = sqrt((gamma + 1) / (2 + (gamma - 1) M^2)) / M`.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Usage
///
/// Use for the static pressure ratio `p/p*` in adiabatic duct flow with friction (Fanno flow).
/// For the stagnation pressure loss, use [`fanno_total_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and > 0.
/// `f32` and `f64` work; prefer `f64` for very large Mach or more precision.
/// Mistake: Mach 0 is rejected (`p/p*` is infinite there).
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not > 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_pressure_ratio;
/// // Air at Mach 2.
/// let r = fanno_pressure_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - (2.0_f64 / 3.0).sqrt() / 2.0).abs() < 1e-14);
/// assert_eq!(fanno_pressure_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_mach_from_pressure_ratio`](crate::fanno_mach_from_pressure_ratio): the inverse.
/// - [`fanno_total_pressure_ratio`]: total instead of static pressure.
/// - [`rayleigh_pressure_ratio`](crate::rayleigh_pressure_ratio): `p/p*` with heat addition.
///
/// # How it fits
///
/// Use [`crate::fanno_inverse::fanno_mach_from_pressure_ratio`] to recover the Mach number from this result.
///
/// The result compares local pressure with pressure at the sonic reference state. The formula
/// combines the temperature change with the speed change in the constant-area duct. The [Fanno-flow
/// relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must be positive,
/// and the ratio is one at Mach 1.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_pressure_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.
pub fn fanno_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let q = half_gamma_minus_one_mach_squared(gamma, mach);
    value((c / (T::ONE + q)).sqrt() / mach)
}

/// Use this to find how the density compares with its value at Mach 1 in a duct with friction.
///
/// The density ratio `rho/rho* = sqrt((1/M^2 + (gamma - 1)/2) / ((gamma + 1)/2))`.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Usage
///
/// Use for the density ratio `rho/rho*` in adiabatic duct flow with friction (Fanno flow).
/// For the velocity ratio (its reciprocal), use [`fanno_velocity_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and > 0.
/// `f32` and `f64` work; prefer `f64` for very large Mach or more precision.
/// Mistake: Mach 0 is rejected (`rho/rho*` is infinite there).
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not > 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_density_ratio;
/// // Air at Mach 2.
/// let r = fanno_density_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 0.375_f64.sqrt()).abs() < 1e-14);
/// assert_eq!(fanno_density_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_velocity_ratio`]: the reciprocal, `V/V*`.
/// - [`fanno_pressure_ratio`]: `p/p*` of the same flow.
/// - [`rayleigh_density_ratio`](crate::rayleigh_density_ratio): `rho/rho*` with heat addition.
///
/// # How it fits
///
/// Use [`fanno_velocity_ratio`] to check the matching mass-conservation relation.
///
/// The result compares local density with density at the sonic reference state. Mass conservation
/// makes this ratio the reciprocal of the velocity ratio. The [Fanno-flow
/// relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must be positive,
/// and the ratio is one at Mach 1.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_density_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.
pub fn fanno_density_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let h = (gamma - T::ONE) * T::HALF;
    let r = T::ONE / (mach * mach);
    value(((r + h) / c).sqrt())
}

/// Use this to find how the gas speed compares with its value at Mach 1 in a duct with friction.
///
/// The velocity ratio `V/V* = sqrt(((gamma + 1)/2) / (1/M^2 + (gamma - 1)/2))`.
/// Inputs: finite `gamma > 1` and finite `mach >= 0`; the ratio is zero at Mach zero.
///
/// # Usage
///
/// Use for the velocity ratio `V/V*` in adiabatic duct flow with friction (Fanno flow).
/// For the density ratio (its reciprocal), use [`fanno_density_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and >= 0.
/// `f32` and `f64` work; prefer `f64` for very large Mach or more precision.
/// Mistake: the result is `V/V*`, not a velocity in m/s.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not >= 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_velocity_ratio;
/// // Air at Mach 2.
/// let r = fanno_velocity_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 1.0 / 0.375_f64.sqrt()).abs() < 1e-14);
/// assert_eq!(fanno_velocity_ratio(1.4_f64, 0.0), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`fanno_density_ratio`]: the reciprocal, `rho/rho*`.
/// - [`fanno_temperature_ratio`]: `T/T*` of the same flow.
/// - [`rayleigh_velocity_ratio`](crate::rayleigh_velocity_ratio): `V/V*` with heat addition.
///
/// # How it fits
///
/// Use [`fanno_density_ratio`] to check the matching mass-conservation relation.
///
/// The result compares local speed with speed at the sonic reference state. The formula combines
/// the Mach number with the square root of the temperature ratio. The [Fanno-flow
/// relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. Mach must be positive,
/// and the ratio is one at Mach 1.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_velocity_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.
pub fn fanno_velocity_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_non_negative("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let h = (gamma - T::ONE) * T::HALF;
    let r = T::ONE / (mach * mach);
    value((c / (r + h)).sqrt())
}

/// Use this to find how the stagnation pressure compares with its value at Mach 1 in a duct with
/// friction. It shows how much pressure friction has taken.
///
/// The total pressure ratio `p0/p0* = ((2 + (gamma - 1) M^2)/(gamma + 1))^e / M`,
/// with `e = (gamma + 1)/(2 (gamma - 1))`, evaluated through the isentropic area ratio.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Usage
///
/// Use for the total pressure ratio `p0/p0*` in adiabatic duct flow with friction (Fanno flow).
/// For the static pressure, use [`fanno_pressure_ratio`].
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and > 0.
/// `f32` and `f64` work; prefer `f64` for very large Mach or more precision.
/// Mistake: Mach 0 is rejected (`p0/p0*` is infinite there).
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not > 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_total_pressure_ratio;
/// // Air at Mach 2.
/// let r = fanno_total_pressure_ratio(1.4_f64, 2.0).unwrap();
/// assert!((r - 1.6875).abs() < 1e-14);
/// assert_eq!(fanno_total_pressure_ratio(1.4_f64, 1.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fanno_mach_from_total_pressure_ratio`](crate::fanno_mach_from_total_pressure_ratio): the inverse.
/// - [`fanno_pressure_ratio`]: static instead of total pressure.
/// - [`isentropic_area_ratio`]: the same expression, read as `A/A*`.
/// - [`rayleigh_total_pressure_ratio`](crate::rayleigh_total_pressure_ratio): `p0/p0*` with heat addition.
///
/// # How it fits
///
/// Use [`crate::fanno_inverse::fanno_mach_from_total_pressure_ratio`] to recover the Mach number from this result.
///
/// The result compares local pressure at rest with its value at the sonic reference state. The same
/// algebra as the isentropic area ratio gives this Fanno ratio. The [Fanno-flow
/// relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. The minimum is one at
/// Mach 1, and two branches can give the same larger ratio.
///
/// # References
///
/// - Kind: derived. Derivation or definition: `docs/methods/fanno.md#fanno_total_pressure_ratio`.
/// - see-also: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.
pub fn fanno_total_pressure_ratio<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    value(isentropic_area_ratio(gamma, mach)?)
}

/// `ln(1 + u) - u`, without cancellation for `|u| <= 1/4`.
fn log_remainder<T: Float>(u: T) -> T {
    let mut power = -u * u;
    let mut sum = power * T::HALF;
    for n in 3..=80 {
        power = -power * u;
        let term = power / T::from_f64(f64::from(n));
        sum = sum + term;
        if term.abs() <= T::EPSILON * sum.abs() {
            break;
        }
    }
    sum
}

/// Use this to find how much duct (friction length over diameter) the flow needs to reach Mach 1
/// from a given Mach number. You need it to find the longest duct that does not choke the flow.
///
/// The friction parameter `4 f L* / D`, with the Fanning factor `f`:
/// `(1 - M^2)/(gamma M^2) + (gamma + 1)/(2 gamma) ln((gamma + 1) M^2/(2 + (gamma - 1) M^2))`.
/// The series of `ln(1 + u) - u` avoids cancellation near Mach one.
/// Inputs: finite `gamma > 1` and finite `mach > 0`.
///
/// # Usage
///
/// Use for the friction parameter `4 f L* / D` (length to the sonic point) in adiabatic duct flow with friction (Fanno flow).
/// For state ratios at a Mach number, use the other `fanno_*_ratio` functions.
/// Inputs (no unit): `gamma` finite and > 1; `mach` finite and > 0.
/// `f32` and `f64` work; prefer `f64` for very large Mach or more precision.
/// Mistake: `f` is the Fanning factor; the Darcy factor is `4 f`.
///
/// Precision: computes in the caller precision `T` (`f32` or `f64`), with no `f64` step inside; an `f32` result is rounded at each step, not once from `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"gamma"`: `gamma` is not finite or not greater than 1.
/// - [`Error::InvalidInput`] `"mach"`: `mach` is not finite or not > 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_compressible::fanno_friction_parameter;
/// // Air at Mach 2.
/// let r = fanno_friction_parameter(1.4_f64, 2.0).unwrap();
/// assert!((r - (-3.0 / 5.6 + 2.4 / 2.8 * (8.0_f64 / 3.0).ln())).abs() < 1e-14);
/// assert_eq!(fanno_friction_parameter(1.4_f64, 1.0), Ok(0.0));
/// ```
///
/// # See also
///
/// - [`fanno_mach_from_friction_parameter`](crate::fanno_mach_from_friction_parameter): the inverse.
/// - [`fanno_total_pressure_ratio`]: `p0/p0*` at the same Mach number.
/// - [`fanno_pressure_ratio`]: `p/p*` at the same Mach number.
///
/// # How it fits
///
/// Use [`crate::fanno_inverse::fanno_mach_from_friction_parameter`] to recover the Mach number from this result.
///
/// The result measures the friction length left before the duct flow reaches Mach 1. The formula
/// combines a speed term with a logarithm of the temperature and speed terms. The [Fanno-flow
/// relations](https://en.wikipedia.org/wiki/Fanno_flow) supplies the method. It evaluates the small
/// terms near Mach 1 with a series to reduce rounding loss.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/fanno.md#fanno_friction_parameter`.
/// - formula: NACA, Equations, Tables, and Charts for Compressible Flow (NACA Report 1135) (1953); locator missing; read: nobody read it; the work is named only.
/// - Gap: no source read for the method; numeric solution or derivation not written.
pub fn fanno_friction_parameter<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_gamma(gamma)?;
    check_positive("mach", mach)?;
    let c = (gamma + T::ONE) * T::HALF;
    let h = (gamma - T::ONE) * T::HALF;
    let r = T::ONE / (mach * mach);
    let (u, wr) = if mach <= T::from_f64(1e4) {
        let q = half_gamma_minus_one_mach_squared(gamma, mach);
        let w = (mach - T::ONE) * (mach + T::ONE);
        (w / (T::ONE + q), w / (mach * mach))
    } else {
        ((T::ONE - r) / (r + h), T::ONE - r)
    };
    let result = if u.abs() <= T::from_f64(0.25) {
        (gamma + T::ONE) / (T::TWO * gamma) * log_remainder(u) + u * wr / gamma
    } else {
        ((gamma + T::ONE) * (c.ln() - (r + h).ln()) - u * ((gamma - T::ONE) + T::TWO * r))
            / (T::TWO * gamma)
    };
    value(result)
}

/// The exact partial derivatives `[d/dgamma, d/dMach]` of the Fanno ratios, in `f64`.
/// `kind`: 0 T/T*, 1 p/p*, 2 rho/rho*, 3 V/V*, 4 p0/p0*, 5 friction parameter.
pub(crate) fn fanno_gradient(kind: u8, v: f64, g: f64, m: f64) -> [f64; 2] {
    let c = g * 0.5 + 0.5;
    let t = 1.0 + (g - 1.0) * m * m * 0.5;
    let t_m = (g - 1.0) * m;
    match kind {
        0 => [0.5 / t - c * (m * m * 0.5) / (t * t), -c * t_m / (t * t)],
        1 => [
            v * 0.5 * (0.5 / c - m * m * 0.5 / t),
            v * (-0.5 * t_m / t - 1.0 / m),
        ],
        2 => [
            v * (0.25 * m * m / t - 0.25 / c),
            v * (0.5 * t_m / t - 1.0 / m),
        ],
        3 => [
            v * (0.25 / c - 0.25 * m * m / t),
            Float::sqrt(c) / (t * Float::sqrt(t)),
        ],
        4 => crate::isentropic::ratio_gradient(3, v, g, m),
        _ => {
            let w = m * m - 1.0;
            let u = w / t;
            [
                w / (g * g * m * m) - Float::ln_1p(u) / (2.0 * g * g) - u / (2.0 * g),
                2.0 * w / (g * m * m * m * t),
            ]
        }
    }
}

fn fanno_propagate<T: Float>(
    kind: u8,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = match kind {
        0 => fanno_temperature_ratio(values[0], values[1]),
        1 => fanno_pressure_ratio(values[0], values[1]),
        2 => fanno_density_ratio(values[0], values[1]),
        3 => fanno_velocity_ratio(values[0], values[1]),
        4 => fanno_total_pressure_ratio(values[0], values[1]),
        _ => fanno_friction_parameter(values[0], values[1]),
    }?;
    let grad = fanno_gradient(kind, plain.to_f64(), values[0].to_f64(), values[1].to_f64());
    let mach_open = matches!(kind, 1 | 2 | 4 | 5);
    finish(
        plain,
        grad,
        values,
        std_devs,
        correlation,
        ["gamma", "mach"],
        [Some((1.0, true)), Some((0.0, mach_open))],
    )
}

two_input_forms!(
    0,
    fanno_temperature_ratio_u,
    fanno_temperature_ratio_propagate,
    fanno_temperature_ratio,
    "the temperature ratio T/T*",
    fanno_propagate,
    "There is no seam: every output is available."
);
two_input_forms!(
    1,
    fanno_pressure_ratio_u,
    fanno_pressure_ratio_propagate,
    fanno_pressure_ratio,
    "the pressure ratio p/p*",
    fanno_propagate,
    "There is no seam: every output is available."
);
two_input_forms!(
    2,
    fanno_density_ratio_u,
    fanno_density_ratio_propagate,
    fanno_density_ratio,
    "the density ratio",
    fanno_propagate,
    "There is no seam: every output is available."
);
two_input_forms!(
    3,
    fanno_velocity_ratio_u,
    fanno_velocity_ratio_propagate,
    fanno_velocity_ratio,
    "the velocity ratio",
    fanno_propagate,
    "There is no seam: every output is available."
);
two_input_forms!(
    4,
    fanno_total_pressure_ratio_u,
    fanno_total_pressure_ratio_propagate,
    fanno_total_pressure_ratio,
    "the total pressure ratio",
    fanno_propagate,
    "The slope is 0 at Mach 1, which is no seam."
);
two_input_forms!(
    5,
    fanno_friction_parameter_u,
    fanno_friction_parameter_propagate,
    fanno_friction_parameter,
    "the friction parameter",
    fanno_propagate,
    "The slope is 0 at Mach 1, which is no seam: the branches of the plain formula are one smooth function."
);

#[rustfmt::skip]
#[path = "generated/fanno.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::log_remainder;
    use crate::float::Float;

    #[test]
    fn series_matches_logarithm() {
        let u = 0.1_f64;
        assert!(Float::abs(log_remainder(u) - (Float::ln_1p(u) - u)) < 1e-15);
    }
}
