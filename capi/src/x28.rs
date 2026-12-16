//! C interface to the conical, shock-polar, reflection and vibrational functions.
//!
//! Every function writes `out` only on success. Functions with more than one result write an
//! array; the order is given on each function and in `ricemath_fluid_compressible_x28.h`.
use super::{RmCompErrorDetail, branch_from_code, finish, invoke};
use ricemath_fluid_compressible::{
    Error, Float, ShockBranch, conical, reflection, shock_polar, vibrational,
};

/// The function names; the index is the function number of [`call_by_number`].
pub const NAMES: [&str; 11] = [
    "conical_shock_flow_taylor_maccoll",
    "conical_shock_max_cone_angle_taylor_maccoll",
    "conical_shock_wave_angle_taylor_maccoll",
    "shock_polar_velocity",
    "shock_polar_pressure",
    "oblique_shock_regular_reflection",
    "end_wall_reflected_shock_pressure_ratio",
    "vibrational_gamma",
    "vibrational_isentropic_mach",
    "vibrational_isentropic_pressure_ratio",
    "vibrational_normal_shock",
];

/// Results of one call: the first `count` entries of `values` are valid.
#[derive(Clone, Copy, Debug)]
pub struct Values<T> {
    /// The results in the order of the header; the rest is zero.
    pub values: [T; 6],
    /// The number of results.
    pub count: usize,
}

fn values<T: Float, const N: usize>(results: [T; N]) -> Values<T> {
    let mut out = Values {
        values: [T::from_f64(0.0); 6],
        count: N,
    };
    for (slot, value) in out.values.iter_mut().zip(results) {
        *slot = value;
    }
    out
}

/// Calls function number `function` (see [`NAMES`]). `args` are in the order of the Rust
/// function. `branch` is read only by functions 2 and 5.
///
/// # Errors
/// The error of the core function; `InvalidInput` named `function` for an unknown number or a
/// wrong argument count.
pub fn call_by_number<T: Float>(
    function: u32,
    branch: ShockBranch,
    args: &[T],
) -> Result<Values<T>, Error> {
    Ok(match (function, args) {
        (0, &[g, m, b]) => {
            let flow = conical::conical_shock_flow_taylor_maccoll(g, m, b)?;
            values([
                flow.cone_angle,
                flow.surface_mach,
                flow.surface_pressure_ratio,
            ])
        }
        (1, &[g, m]) => values([conical::conical_shock_max_cone_angle_taylor_maccoll(g, m)?]),
        (2, &[g, m, t]) => values([conical::conical_shock_wave_angle_taylor_maccoll(
            g, m, t, branch,
        )?]),
        (3, &[g, m, b]) => {
            let (u, v) = shock_polar::shock_polar_velocity(g, m, b)?;
            values([u, v])
        }
        (4, &[g, m, b]) => {
            let (deflection, pressure) = shock_polar::shock_polar_pressure(g, m, b)?;
            values([deflection, pressure])
        }
        (5, &[g, m, b]) => {
            let r = reflection::oblique_shock_regular_reflection(g, m, b, branch)?;
            values([
                r.deflection,
                r.intermediate_mach,
                r.reflected_wave_angle,
                r.wall_angle,
                r.downstream_mach,
                r.pressure_ratio,
            ])
        }
        (6, &[g, m]) => values([reflection::end_wall_reflected_shock_pressure_ratio(g, m)?]),
        (7, &[g, v, t]) => values([vibrational::vibrational_gamma(g, v, t)?]),
        (8, &[g, v, t0, t]) => values([vibrational::vibrational_isentropic_mach(g, v, t0, t)?]),
        (9, &[g, v, t0, t]) => values([vibrational::vibrational_isentropic_pressure_ratio(
            g, v, t0, t,
        )?]),
        (10, &[g, v, m, t]) => {
            let s = vibrational::vibrational_normal_shock(g, v, m, t)?;
            values([s.pressure_ratio, s.density_ratio, s.temperature_ratio])
        }
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown function number or wrong argument count",
            });
        }
    })
}

/// Shared body of the exports.
///
/// # Safety
/// `out` is null or valid for the writes of all results of `function`; `detail` is null or valid
/// for a write of one struct.
unsafe fn run<T: Float>(
    function: u32,
    code: Option<i32>,
    args: &[T],
    names: &[&str],
    out: *mut T,
    detail: *mut RmCompErrorDetail,
) -> i32 {
    finish(
        invoke(
            out.is_null(),
            names,
            || match code {
                None => Ok(ShockBranch::Weak),
                Some(code) => branch_from_code(code).ok_or(Error::InvalidInput {
                    name: "branch",
                    reason: "must be 0 (weak) or 1 (strong)",
                }),
            },
            |branch| call_by_number(function, branch, args),
            |result| {
                for (index, value) in result.values.iter().take(result.count).enumerate() {
                    // SAFETY: invoke checked non-null; the caller guarantees room for all results.
                    let slot = unsafe { out.add(index) };
                    // SAFETY: `slot` is one of those results.
                    unsafe { slot.write(*value) };
                }
            },
        ),
        detail,
    )
}

macro_rules! export {
    ($double:ident, $single:ident, $number:literal, ($($arg:ident),+) $(, $code:ident)?, $doc:literal) => {
        export!(@one $double, f64, $number, ($($arg),+) $(, $code)?, $doc);
        export!(@one $single, f32, $number, ($($arg),+) $(, $code)?, $doc);
    };
    (@one $name:ident, $float:ty, $number:literal, ($($arg:ident),+) $(, $code:ident)?, $doc:literal) => {
        #[doc = $doc]
        ///
        /// Writes `out` only on success and returns the status code.
        /// # Safety
        /// `out` is null, or aligned and valid for the writes of all results named above.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument (the library does not check this).
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $float,)+ $($code: i32,)? out: *mut $float, detail: *mut RmCompErrorDetail) -> i32 {
            let code: Option<i32> = None $(.or(Some($code)))?;
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe { run($number, code, &[$($arg),+], &[$(stringify!($arg),)+ $(stringify!($code),)? "out"], out, detail) }
        }
    };
}

export! { rm_comp_conical_shock_flow_taylor_maccoll, rm_comp_conical_shock_flow_taylor_maccoll_f32, 0, (gamma, mach, beta), "Cone flow of a wave angle. `out[3]`: cone angle, surface Mach number, `p_cone/p1`." }
export! { rm_comp_conical_shock_max_cone_angle_taylor_maccoll, rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32, 1, (gamma, mach), "Largest cone angle with an attached shock, in radians. `out`: one value." }
export! { rm_comp_conical_shock_wave_angle_taylor_maccoll, rm_comp_conical_shock_wave_angle_taylor_maccoll_f32, 2, (gamma, mach, theta), branch, "Wave angle of a cone of half angle `theta`, in radians. `out`: one value." }
export! { rm_comp_shock_polar_velocity, rm_comp_shock_polar_velocity_f32, 3, (gamma, mach, beta), "Shock polar in the velocity plane. `out[2]`: `u/V1`, `v/V1`." }
export! { rm_comp_shock_polar_pressure, rm_comp_shock_polar_pressure_f32, 4, (gamma, mach, beta), "Shock polar in the pressure-deflection plane. `out[2]`: deflection, `p2/p1`." }
export! { rm_comp_oblique_shock_regular_reflection, rm_comp_oblique_shock_regular_reflection_f32, 5, (gamma, mach, beta), branch, "Regular reflection from a wall. `out[6]`: deflection, intermediate Mach number, reflected wave angle, wall angle, downstream Mach number, `p3/p1`." }
export! { rm_comp_end_wall_reflected_shock_pressure_ratio, rm_comp_end_wall_reflected_shock_pressure_ratio_f32, 6, (gamma, mach), "Pressure ratio `p5/p2` of the shock reflected from an end wall. `out`: one value." }
export! { rm_comp_vibrational_gamma, rm_comp_vibrational_gamma_f32, 7, (gamma, theta_v, temperature), "Ratio of specific heats of a thermally perfect gas. `out`: one value." }
export! { rm_comp_vibrational_isentropic_mach, rm_comp_vibrational_isentropic_mach_f32, 8, (gamma, theta_v, total_temperature, temperature), "Isentropic Mach number of a thermally perfect gas. `out`: one value." }
export! { rm_comp_vibrational_isentropic_pressure_ratio, rm_comp_vibrational_isentropic_pressure_ratio_f32, 9, (gamma, theta_v, total_temperature, temperature), "Isentropic `p/p0` of a thermally perfect gas. `out`: one value." }
export! { rm_comp_vibrational_normal_shock, rm_comp_vibrational_normal_shock_f32, 10, (gamma, theta_v, mach, temperature), "Normal shock of a thermally perfect gas. `out[3]`: pressure ratio, density ratio, temperature ratio." }
