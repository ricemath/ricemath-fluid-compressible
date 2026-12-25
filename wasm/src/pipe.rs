//! Pipe-flow export: one numbered call for the six functions of `pipe_flow`, in `f64` or `f32`.
//! Numbers: 0 `isothermal_choke_pressure_ratio` (1 argument), 1 `isothermal_mass_flux` (7),
//! 2 `isothermal_outlet_pressure` (7), 3 `isothermal_inlet_pressure` (7), 4 `adiabatic_mass_flux` (6),
//! 5 `volumetric_flow_at_reference` (4). Arguments are in the order of the Rust signature. Results
//! are read with `rm_comp_wasm_x28_result`: 1 value, or for number 1 the mass flux, the outlet
//! pressure and `choked` (0 or 1), for number 4 the mass flux, Mach 1, Mach 2, temperature 2, the
//! outlet pressure and `choked`.
use super::{RM_COMP_WASM_BAD_CALL, core_part::store, error_record};
use ricemath_fluid_compressible::{Error, Float, pipe_flow as p};

fn flag(choked: bool) -> f64 {
    if choked { 1.0 } else { 0.0 }
}

fn call<T: Float>(n: u32, a: &[f64]) -> Result<([f64; 6], usize), Error> {
    let want = match n {
        0 => 1,
        1..=3 => 7,
        4 => 6,
        5 => 4,
        _ => {
            return Err(Error::InvalidInput {
                name: "call",
                reason: "unknown function number",
            });
        }
    };
    if a.len() != want {
        return Err(Error::InvalidInput {
            name: "call",
            reason: "wrong argument count",
        });
    }
    let v: [T; 7] = core::array::from_fn(|i| T::from_f64(a.get(i).copied().unwrap_or(0.0)));
    let [v0, v1, v2, v3, v4, v5, v6] = v;
    let mut out = [f64::NAN; 6];
    let size = match n {
        0 => {
            out[0] = p::isothermal_choke_pressure_ratio(v0)?.to_f64();
            1
        }
        1 => {
            let f = p::isothermal_mass_flux(v0, v1, v2, v3, v4, v5, v6)?;
            out[..3].copy_from_slice(&[
                f.mass_flux.to_f64(),
                f.outlet_pressure.to_f64(),
                flag(f.choked),
            ]);
            3
        }
        2 => {
            out[0] = p::isothermal_outlet_pressure(v0, v1, v2, v3, v4, v5, v6)?.to_f64();
            1
        }
        3 => {
            out[0] = p::isothermal_inlet_pressure(v0, v1, v2, v3, v4, v5, v6)?.to_f64();
            1
        }
        4 => {
            let f = p::adiabatic_mass_flux(v0, v1, v2, v3, v4, v5)?;
            out = [
                f.mass_flux.to_f64(),
                f.mach1.to_f64(),
                f.mach2.to_f64(),
                f.temperature2.to_f64(),
                f.outlet_pressure.to_f64(),
                flag(f.choked),
            ];
            6
        }
        _ => {
            out[0] = p::volumetric_flow_at_reference(v0, v1, v2, v3)?.to_f64();
            1
        }
    };
    Ok((out, size))
}

fn run<T: Float>(n: u32, count: u32, args: [f64; 7]) -> i32 {
    let used = usize::try_from(count).ok().and_then(|c| args.get(..c));
    let out = used
        .ok_or(Error::InvalidInput {
            name: "call",
            reason: "bad argument count",
        })
        .and_then(|used| call::<T>(n, used));
    let mut record = error_record(&Error::NoValue { reason: "" });
    record.status = 0;
    let mut results = [f64::NAN; 6];
    match out {
        Ok((values, _)) => results = values,
        Err(error) => {
            record = error_record(&error);
            if matches!(error, Error::InvalidInput { name: "call", .. }) {
                record.status = RM_COMP_WASM_BAD_CALL;
            }
        }
    }
    store(record, results)
}

/// Calls pipe-flow function `n` on the first `count` of `a0` to `a6`, in `f32` if `single` is not 0.
/// Returns the status; results are read with `rm_comp_wasm_x28_result`.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_comp_wasm_pipe_call(single: i32, n: u32, count: u32, a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: f64) -> i32 {
    let call = if single == 0 { run::<f64> } else { run::<f32> };
    call(n, count, [a0, a1, a2, a3, a4, a5, a6])
}
