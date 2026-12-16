//! C interface to the conical, shock-polar, reflection and vibrational functions.
//! `ricemath_fluid_compressible_x28.h` gives the order of the results.
use super::{RmCompErrorDetail, branch_from_code, finish, invoke};
use ricemath_fluid_compressible::{
    Error, Float, ShockBranch, conical as c, reflection as r, shock_polar as p, vibrational as v,
};

/// Results of one call and how many of them are valid; the rest is zero.
pub type Values<T> = ([T; 6], usize);

fn values<T: Float, const N: usize>(results: [T; N]) -> Values<T> {
    let mut out = [T::from_f64(0.0); 6];
    for (slot, value) in out.iter_mut().zip(results) {
        *slot = value;
    }
    (out, N)
}

/// Calls function number `n` (the order of the exports below). `args` are in the order of the
/// Rust function. `branch` is read only by functions 2 and 5.
///
/// # Errors
/// The error of the core function; `InvalidInput` named `call` for a wrong number or count.
#[rustfmt::skip]
pub fn call_by_number<T: Float>(n: u32, branch: ShockBranch, args: &[T]) -> Result<Values<T>, Error> {
    Ok(match (n, args) {
        (0, &[g, m, b]) => {
            let s = c::conical_shock_flow_taylor_maccoll(g, m, b)?;
            values([s.cone_angle, s.surface_mach, s.surface_pressure_ratio])
        }
        (1, &[g, m]) => values([c::conical_shock_max_cone_angle_taylor_maccoll(g, m)?]),
        (2, &[g, m, t]) => values([c::conical_shock_wave_angle_taylor_maccoll(g, m, t, branch)?]),
        (3, &[g, m, b]) => values(<[T; 2]>::from(p::shock_polar_velocity(g, m, b)?)),
        (4, &[g, m, b]) => values(<[T; 2]>::from(p::shock_polar_pressure(g, m, b)?)),
        (5, &[g, m, b]) => {
            let s = r::oblique_shock_regular_reflection(g, m, b, branch)?;
            values([s.deflection, s.intermediate_mach, s.reflected_wave_angle, s.wall_angle, s.downstream_mach, s.pressure_ratio])
        }
        (6, &[g, m]) => values([r::end_wall_reflected_shock_pressure_ratio(g, m)?]),
        (7, &[g, h, t]) => values([v::vibrational_gamma(g, h, t)?]),
        (8, &[g, h, t0, t]) => values([v::vibrational_isentropic_mach(g, h, t0, t)?]),
        (9, &[g, h, t0, t]) => values([v::vibrational_isentropic_pressure_ratio(g, h, t0, t)?]),
        (10, &[g, h, m, t]) => {
            let s = v::vibrational_normal_shock(g, h, m, t)?;
            values([s.pressure_ratio, s.density_ratio, s.temperature_ratio])
        }
        _ => return Err(Error::InvalidInput { name: "call", reason: "bad function number or argument count" }),
    })
}

/// Shared body of the exports.
///
/// # Safety
/// `out` is null or valid for all results of `n`; `detail` is null or valid for one struct.
unsafe fn run<T: Float>(
    n: u32,
    code: Option<i32>,
    args: &[T],
    names: &[&str],
    out: *mut T,
    detail: *mut RmCompErrorDetail,
) -> i32 {
    let branch = || {
        code.map_or(Some(ShockBranch::Weak), branch_from_code)
            .ok_or(Error::InvalidInput {
                name: "branch",
                reason: "must be 0 (weak) or 1 (strong)",
            })
    };
    let write = |(results, count): Values<T>| {
        for (index, value) in results.iter().take(count).enumerate() {
            // SAFETY: invoke checked non-null; the caller guarantees room for all results.
            unsafe { out.add(index).write(*value) };
        }
    };
    let call = |branch| call_by_number(n, branch, args);
    finish(invoke(out.is_null(), names, branch, call, write), detail)
}

macro_rules! export {
    ($n:literal, $double:ident, $single:ident, $args:tt $(, $code:ident)?) => {
        export!(@one $double, f64, $n, $args $(, $code)?);
        export!(@one $single, f32, $n, $args $(, $code)?);
    };
    (@one $name:ident, $t:ty, $n:literal, ($($arg:ident),+) $(, $code:ident)?) => {
        /// The Rust function of this name; returns the status code.
        /// # Safety
        /// `out` is null or valid for all results in the header. `detail` is null or valid for
        /// one struct, and it does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ $($code: i32,)? out: *mut $t, detail: *mut RmCompErrorDetail) -> i32 {
            let code: Option<i32> = None $(.or(Some($code)))?;
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe { run($n, code, &[$($arg),+], &[$(stringify!($arg),)+ $(stringify!($code),)? "out"], out, detail) }
        }
    };
}

export! { 0, rm_comp_conical_shock_flow_taylor_maccoll, rm_comp_conical_shock_flow_taylor_maccoll_f32, (gamma, mach, beta) }
export! { 1, rm_comp_conical_shock_max_cone_angle_taylor_maccoll, rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32, (gamma, mach) }
export! { 2, rm_comp_conical_shock_wave_angle_taylor_maccoll, rm_comp_conical_shock_wave_angle_taylor_maccoll_f32, (gamma, mach, theta), branch }
export! { 3, rm_comp_shock_polar_velocity, rm_comp_shock_polar_velocity_f32, (gamma, mach, beta) }
export! { 4, rm_comp_shock_polar_pressure, rm_comp_shock_polar_pressure_f32, (gamma, mach, beta) }
export! { 5, rm_comp_oblique_shock_regular_reflection, rm_comp_oblique_shock_regular_reflection_f32, (gamma, mach, beta), branch }
export! { 6, rm_comp_end_wall_reflected_shock_pressure_ratio, rm_comp_end_wall_reflected_shock_pressure_ratio_f32, (gamma, mach) }
export! { 7, rm_comp_vibrational_gamma, rm_comp_vibrational_gamma_f32, (gamma, theta_v, temperature) }
export! { 8, rm_comp_vibrational_isentropic_mach, rm_comp_vibrational_isentropic_mach_f32, (gamma, theta_v, total_temperature, temperature) }
export! { 9, rm_comp_vibrational_isentropic_pressure_ratio, rm_comp_vibrational_isentropic_pressure_ratio_f32, (gamma, theta_v, total_temperature, temperature) }
export! { 10, rm_comp_vibrational_normal_shock, rm_comp_vibrational_normal_shock_f32, (gamma, theta_v, mach, temperature) }
