//! C interface to the nozzle, compression and pipeline functions;
//! `ricemath_fluid_compressible_nozzle_pipeline.h` gives the order of the results.
use super::{RmCompErrorDetail, finish, invoke};
use ricemath_fluid_compressible::{
    Error, Float, compression as c,
    nozzle::{self as n, NozzleRegime},
    pipeline::{self as p, PIPELINE_FORMULAS, PipelineInput},
};

/// The pipeline input of `f64` values; the fields are those of the Rust struct.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCompPipelineInput {
    /// Gas density relative to air.
    pub sg: f64,
    /// Mean gas temperature in K.
    pub t_avg: f64,
    /// Length in m.
    pub length: f64,
    /// Inner diameter in m.
    pub diameter: f64,
    /// Inlet absolute pressure in Pa.
    pub p1: f64,
    /// Outlet absolute pressure in Pa.
    pub p2: f64,
    /// Mean compressibility factor.
    pub z_avg: f64,
    /// Pipeline efficiency factor.
    pub efficiency: f64,
    /// Viscosity in Pa s.
    pub viscosity: f64,
    /// Standard temperature in K.
    pub t_std: f64,
    /// Standard pressure in Pa.
    pub p_std: f64,
}
/// The pipeline input of `f32` values; the fields are those of the Rust struct.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCompPipelineInputF32 {
    /// Gas density relative to air.
    pub sg: f32,
    /// Mean gas temperature in K.
    pub t_avg: f32,
    /// Length in m.
    pub length: f32,
    /// Inner diameter in m.
    pub diameter: f32,
    /// Inlet absolute pressure in Pa.
    pub p1: f32,
    /// Outlet absolute pressure in Pa.
    pub p2: f32,
    /// Mean compressibility factor.
    pub z_avg: f32,
    /// Pipeline efficiency factor.
    pub efficiency: f32,
    /// Viscosity in Pa s.
    pub viscosity: f32,
    /// Standard temperature in K.
    pub t_std: f32,
    /// Standard pressure in Pa.
    pub p_std: f32,
}
macro_rules! to_input {
    ($s:expr) => {
        PipelineInput {
            sg: $s.sg,
            t_avg: $s.t_avg,
            length: $s.length,
            diameter: $s.diameter,
            p1: $s.p1,
            p2: $s.p2,
            z_avg: $s.z_avg,
            efficiency: $s.efficiency,
            viscosity: $s.viscosity,
            t_std: $s.t_std,
            p_std: $s.p_std,
        }
    };
}
/// Regime code of the C interface: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.
#[must_use]
pub fn regime_code(r: NozzleRegime) -> i32 {
    match r {
        NozzleRegime::Subsonic => 0,
        NozzleRegime::ShockInside => 1,
        NozzleRegime::Overexpanded => 2,
        NozzleRegime::Design => 3,
        _ => 4,
    }
}
/// # Safety
/// `input` is null or valid for one read.
unsafe fn read_input<S: Copy>(input: *const S) -> Result<S, Error> {
    // SAFETY: the caller guarantees that a non-null input is valid for one read.
    unsafe { input.as_ref() }
        .copied()
        .ok_or(Error::InvalidInput {
            name: "input",
            reason: "the pointer is null",
        })
}
fn formula(code: i32) -> Result<p::PipelineFormula, Error> {
    usize::try_from(code)
        .ok()
        .and_then(|i| PIPELINE_FORMULAS.get(i).copied())
        .ok_or(Error::InvalidInput {
            name: "formula",
            reason: "must be 0 to 7",
        })
}

/// # Safety
/// `out` is null or valid for `N` values; `detail` is null or valid for one struct.
unsafe fn run<O: Copy, const N: usize>(
    names: &[&str],
    out: *mut O,
    detail: *mut RmCompErrorDetail,
    call: impl FnOnce() -> Result<[O; N], Error>,
) -> i32 {
    let write = |values: [O; N]| {
        for (index, value) in values.iter().enumerate() {
            // SAFETY: invoke checked non-null; the caller guarantees room for all results.
            let slot = unsafe { out.add(index) };
            // SAFETY: `slot` is one of those results.
            unsafe { slot.write(*value) };
        }
    };
    finish(
        invoke(out.is_null(), names, || Ok(()), |()| call(), write),
        detail,
    )
}

macro_rules! plain {
    ($double:ident, $single:ident, $inner:ident, $n:literal, ($($arg:ident),+), $body:expr) => {
        plain!(@one $double, f64, f64, $n, ($($arg),+), $body);
        plain!(@one $single, f32, f32, $n, ($($arg),+), $body);
    };
    (@one $name:ident, $t:ty, $o:ty, $n:literal, ($($arg:ident),+), $body:expr) => {
        /// The Rust function of this name; returns the status code.
        /// # Safety
        /// `out` and `detail` are null or valid for the results and one struct, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $o, detail: *mut RmCompErrorDetail) -> i32 {
            let body = |$($arg: $t),+| -> Result<[$o; $n], Error> { $body };
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe { run::<$o, $n>(&[$(stringify!($arg),)+ "out"], out, detail, || body($($arg),+)) }
        }
    };
}
macro_rules! one {
    ($double:ident, $single:ident, ($($arg:ident),+), $f:path) => {
        plain!($double, $single, x, 1, ($($arg),+), Ok([$f($($arg),+)?]));
    };
}

one! { rm_comp_nozzle_mass_flow_parameter, rm_comp_nozzle_mass_flow_parameter_f32, (mach, k), n::mass_flow_parameter }
one! { rm_comp_nozzle_choked_flow_parameter, rm_comp_nozzle_choked_flow_parameter_f32, (k), n::choked_flow_parameter }
one! { rm_comp_nozzle_mass_flow, rm_comp_nozzle_mass_flow_f32, (area, mach, p0, t0, k, r), n::mass_flow }
one! { rm_comp_nozzle_choked_mass_flow, rm_comp_nozzle_choked_mass_flow_f32, (throat_area, p0, t0, k, r), n::choked_mass_flow }
one! { rm_comp_nozzle_throat_area_for_mass_flow, rm_comp_nozzle_throat_area_for_mass_flow_f32, (mdot, p0, t0, k, r), n::throat_area_for_mass_flow }
one! { rm_comp_nozzle_critical_pressure_ratio, rm_comp_nozzle_critical_pressure_ratio_f32, (k), n::critical_pressure_ratio }
one! { rm_comp_nozzle_thrust_coefficient, rm_comp_nozzle_thrust_coefficient_f32, (area_ratio, ambient_pressure_ratio, k), n::thrust_coefficient }
one! { rm_comp_nozzle_thrust, rm_comp_nozzle_thrust_f32, (throat_area, p0, coefficient), n::thrust }
one! { rm_comp_nozzle_characteristic_velocity, rm_comp_nozzle_characteristic_velocity_f32, (t0, k, r), n::characteristic_velocity }
one! { rm_comp_nozzle_specific_impulse, rm_comp_nozzle_specific_impulse_f32, (thrust_coefficient, characteristic_velocity), n::specific_impulse }
plain!(
    rm_comp_nozzle_discharge_mass_flow,
    rm_comp_nozzle_discharge_mass_flow_f32,
    x,
    2,
    (area, p0, t0, back_pressure, k, r, discharge_coefficient),
    {
        let (mdot, choked) =
            n::discharge_mass_flow(area, p0, t0, back_pressure, k, r, discharge_coefficient)?;
        Ok([mdot, if choked { 1.0 } else { 0.0 }])
    }
);
plain!(
    rm_comp_nozzle_pressure_ratios,
    rm_comp_nozzle_pressure_ratios_f32,
    x,
    3,
    (area_ratio, k),
    {
        let (a, b, c3) = n::nozzle_pressure_ratios(area_ratio, k)?;
        Ok([a, b, c3])
    }
);
plain!(
    rm_comp_nozzle_shock_location,
    rm_comp_nozzle_shock_location_f32,
    x,
    4,
    (area_ratio, back_pressure_ratio, k),
    {
        let (a, b, c3, d) = n::nozzle_shock_location(area_ratio, back_pressure_ratio, k)?;
        Ok([a, b, c3, d])
    }
);

macro_rules! regime {
    ($name:ident, $t:ty) => {
        /// Writes the regime code (0 to 4); returns the status code.
        /// # Safety
        /// `out` and `detail` are null or valid for one value and one struct, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            area_ratio: $t,
            back_pressure_ratio: $t,
            k: $t,
            out: *mut i32,
            detail: *mut RmCompErrorDetail,
        ) -> i32 {
            let body = || {
                Ok([regime_code(n::nozzle_regime(
                    area_ratio,
                    back_pressure_ratio,
                    k,
                )?)])
            };
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe {
                run::<i32, 1>(
                    &["area_ratio", "back_pressure_ratio", "k", "out"],
                    out,
                    detail,
                    body,
                )
            }
        }
    };
}
regime!(rm_comp_nozzle_regime, f64);
regime!(rm_comp_nozzle_regime_f32, f32);

one! { rm_comp_isothermal_work_compression, rm_comp_isothermal_work_compression_f32, (p1, p2, t, z), c::isothermal_work_compression }
one! { rm_comp_isentropic_work_compression, rm_comp_isentropic_work_compression_f32, (t1, k, p1, p2, z, eta), c::isentropic_work_compression }
one! { rm_comp_isentropic_t_rise_compression, rm_comp_isentropic_t_rise_compression_f32, (t1, p1, p2, k, eta), c::isentropic_t_rise_compression }
one! { rm_comp_polytropic_exponent, rm_comp_polytropic_exponent_f32, (k, eta_p), c::polytropic_exponent }
one! { rm_comp_polytropic_efficiency_from_exponent, rm_comp_polytropic_efficiency_from_exponent_f32, (k, n), c::polytropic_efficiency_from_exponent }
one! { rm_comp_isentropic_efficiency_from_polytropic, rm_comp_isentropic_efficiency_from_polytropic_f32, (pressure_ratio, k, eta_p), c::isentropic_efficiency_from_polytropic }
one! { rm_comp_polytropic_efficiency_from_isentropic, rm_comp_polytropic_efficiency_from_isentropic_f32, (pressure_ratio, k, eta_s), c::polytropic_efficiency_from_isentropic }
one! { rm_comp_compression_power, rm_comp_compression_power_f32, (work_per_mol, molar_flow), c::compression_power }
one! { rm_comp_compression_power_mass, rm_comp_compression_power_mass_f32, (work_per_mol, molar_mass, mass_flow), c::compression_power_mass }

macro_rules! pipeline {
    ($flow:ident, $all:ident, $unknown:ident, $t:ty, $s:ty) => {
        /// Flow of the formula `formula` (0 to 7) for `input`; returns the status code.
        /// # Safety
        /// `input` is null or valid for one struct; `out` and `detail` as in the other exports.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $flow(
            formula_code: i32,
            input: *const $s,
            out: *mut $t,
            detail: *mut RmCompErrorDetail,
        ) -> i32 {
            let body = || {
                // SAFETY: the caller guarantees a non-null input is valid for one read.
                let i: PipelineInput<$t> =
                    to_input!(unsafe { input.as_ref() }.ok_or(Error::InvalidInput {
                        name: "input",
                        reason: "the pointer is null"
                    })?);
                Ok([p::pipeline_flow(formula(formula_code)?, &i)?])
            };
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe { run::<$t, 1>(&["formula", "input", "out"], out, detail, body) }
        }
        /// Flow of all eight formulas, in the order of the formula codes; returns the status code.
        /// # Safety
        /// `out` is null or valid for 8 values; the rest as above.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $all(
            input: *const $s,
            out: *mut $t,
            detail: *mut RmCompErrorDetail,
        ) -> i32 {
            let body = || {
                // SAFETY: the caller guarantees a non-null input is valid for one read.
                let i: PipelineInput<$t> =
                    to_input!(unsafe { input.as_ref() }.ok_or(Error::InvalidInput {
                        name: "input",
                        reason: "the pointer is null"
                    })?);
                let mut all = [0.0; 8];
                p::pipeline_flow_all(&i, &mut all)?;
                Ok(all)
            };
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe { run::<$t, 8>(&["input", "out"], out, detail, body) }
        }
    };
}
pipeline!(
    rm_comp_pipeline_flow,
    rm_comp_pipeline_flow_all,
    u,
    f64,
    RmCompPipelineInput
);
pipeline!(
    rm_comp_pipeline_flow_f32,
    rm_comp_pipeline_flow_all_f32,
    u,
    f32,
    RmCompPipelineInputF32
);

macro_rules! pipeline_solve {
    ($name:ident, $name32:ident, $f:path) => {
        pipeline_solve!(@one $name, f64, RmCompPipelineInput, $f);
        pipeline_solve!(@one $name32, f32, RmCompPipelineInputF32, $f);
    };
    (@one $name:ident, $t:ty, $s:ty, $f:path) => {
        /// Solves the unknown of the formula for the flow `q`; returns the status code.
        /// # Safety
        /// `input` is null or valid for one struct; `out` and `detail` as in the other exports.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(formula_code: i32, input: *const $s, q: $t, out: *mut $t, detail: *mut RmCompErrorDetail) -> i32 {
            let body = || {
                // SAFETY: the caller keeps the contract of this function.
                let s = unsafe { read_input(input) }?;
                let i: PipelineInput<$t> = to_input!(s);
                Ok([$f(formula(formula_code)?, &i, q)?])
            };
            // SAFETY: the caller keeps the contract of this function, which is that of `run`.
            unsafe { run::<$t, 1>(&["formula", "input", "q", "out"], out, detail, body) }
        }
    };
}
pipeline_solve!(
    rm_comp_pipeline_inlet_pressure,
    rm_comp_pipeline_inlet_pressure_f32,
    p::pipeline_inlet_pressure
);
pipeline_solve!(
    rm_comp_pipeline_outlet_pressure,
    rm_comp_pipeline_outlet_pressure_f32,
    p::pipeline_outlet_pressure
);
pipeline_solve!(
    rm_comp_pipeline_length,
    rm_comp_pipeline_length_f32,
    p::pipeline_length
);
pipeline_solve!(
    rm_comp_pipeline_diameter,
    rm_comp_pipeline_diameter_f32,
    p::pipeline_diameter
);
