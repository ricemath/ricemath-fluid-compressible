//! C interface to the pipe-flow functions; `ricemath_fluid_compressible_pipe_flow.h` gives the order of the results.
use super::{RmCompErrorDetail, finish, invoke};
use ricemath_fluid_compressible::{Error, Float, pipe_flow as p};

/// Results of one call and how many of them are valid; the rest is zero.
pub type Values<T> = ([T; 6], usize);
fn values<T: Float, const N: usize>(results: [T; N]) -> Values<T> {
    let mut out = [T::from_f64(0.0); 6];
    for (slot, value) in out.iter_mut().zip(results) {
        *slot = value;
    }
    (out, N)
}
fn flag<T: Float>(choked: bool) -> T {
    T::from_f64(if choked { 1.0 } else { 0.0 })
}

/// Calls function `n` (export order) on `args` (Rust order).
///
/// # Errors
/// The error of the core function; `InvalidInput` named `call` for a wrong number or count.
pub fn call_by_number<T: Float>(n: u32, args: &[T]) -> Result<Values<T>, Error> {
    Ok(match (n, args) {
        (0, &[l]) => values([p::isothermal_choke_pressure_ratio(l)?]),
        (1, &[a, b, t, r, f, l, d]) => {
            let s = p::isothermal_mass_flux(a, b, t, r, f, l, d)?;
            values([s.mass_flux, s.outlet_pressure, flag(s.choked)])
        }
        (2, &[a, b, t, r, f, l, d]) => {
            values([p::isothermal_outlet_pressure(a, b, t, r, f, l, d)?])
        }
        (3, &[a, b, t, r, f, l, d]) => values([p::isothermal_inlet_pressure(a, b, t, r, f, l, d)?]),
        (4, &[g, p1, t1, p2, r, l]) => {
            let s = p::adiabatic_mass_flux(g, p1, t1, p2, r, l)?;
            values([
                s.mass_flux,
                s.mach1,
                s.mach2,
                s.temperature2,
                s.outlet_pressure,
                flag(s.choked),
            ])
        }
        (5, &[m, r, pr, tr]) => values([p::volumetric_flow_at_reference(m, r, pr, tr)?]),
        _ => {
            return Err(Error::InvalidInput {
                name: "call",
                reason: "bad function number or argument count",
            });
        }
    })
}

/// # Safety
/// `out` is null or valid for all results of `n`; `detail` is null or valid for one struct.
unsafe fn run<T: Float>(
    n: u32,
    args: &[T],
    names: &[&str],
    out: *mut T,
    detail: *mut RmCompErrorDetail,
) -> i32 {
    let write = |(results, count): Values<T>| {
        for (index, value) in results.iter().take(count).enumerate() {
            // SAFETY: invoke checked non-null; the caller guarantees room for all results.
            let slot = unsafe { out.add(index) };
            // SAFETY: `slot` is one of those results.
            unsafe { slot.write(*value) };
        }
    };
    let call = |()| call_by_number(n, args);
    finish(invoke(out.is_null(), names, || Ok(()), call, write), detail)
}

macro_rules! export {
    ($n:literal, $double:ident, $single:ident, $args:tt) => {
        export!(@one $double, f64, $n, $args);
        export!(@one $single, f32, $n, $args);
    };
    (@one $name:ident, $t:ty, $n:literal, ($($arg:ident),+)) => {
        /// The Rust function of this name; returns the status code.
        /// # Safety
        /// `out` and `detail` are null or valid for the results and one struct, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t, detail: *mut RmCompErrorDetail) -> i32 {
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe { run($n, &[$($arg),+], &[$(stringify!($arg),)+ "out"], out, detail) }
        }
    };
}

export! { 0, rm_comp_isothermal_choke_pressure_ratio, rm_comp_isothermal_choke_pressure_ratio_f32, (loss) }
export! { 1, rm_comp_isothermal_mass_flux, rm_comp_isothermal_mass_flux_f32, (p1, p2, temperature, gas_constant, friction_factor, length, diameter) }
export! { 2, rm_comp_isothermal_outlet_pressure, rm_comp_isothermal_outlet_pressure_f32, (p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter) }
export! { 3, rm_comp_isothermal_inlet_pressure, rm_comp_isothermal_inlet_pressure_f32, (p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter) }
export! { 4, rm_comp_adiabatic_mass_flux, rm_comp_adiabatic_mass_flux_f32, (gamma, p1, t1, p2, gas_constant, loss) }
export! { 5, rm_comp_volumetric_flow_at_reference, rm_comp_volumetric_flow_at_reference_f32, (mass_flow, gas_constant, reference_pressure, reference_temperature) }
