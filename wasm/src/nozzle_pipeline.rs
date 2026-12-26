//! Nozzle, compression and pipeline export. `rm_comp_wasm_np_call` runs one numbered function of the
//! nozzle module (0 to 13) or of the compression module (14 to 22); `rm_comp_wasm_pipeline_call` runs one
//! pipeline function. Results are read with `rm_comp_wasm_x28_result`: the values in the order of the
//! JavaScript result keys; a flag is 0 or 1.
use super::{RM_COMP_WASM_BAD_CALL, core_part::store, error_record};
use ricemath_fluid_compressible::{
    Error, Float, compression as c,
    nozzle::{self as n, NozzleRegime},
    pipeline::{self as p, PIPELINE_FORMULAS, PipelineInput},
};

type Out = Result<([f64; 6], usize), Error>;

/// Argument count of each function number.
const ARITY: [usize; 23] = [
    2, 1, 6, 5, 5, 1, 7, 2, 3, 3, 3, 3, 3, 2, 4, 6, 5, 2, 2, 3, 3, 2, 3,
];

fn row<T: Float, const N: usize>(values: [T; N]) -> ([f64; 6], usize) {
    let mut out = [f64::NAN; 6];
    for (slot, v) in out.iter_mut().zip(values) {
        *slot = v.to_f64();
    }
    (out, N)
}

fn one<T: Float>(r: Result<T, Error>) -> Out {
    Ok(row([r?]))
}

fn regime_code(r: NozzleRegime) -> f64 {
    match r {
        NozzleRegime::Subsonic => 0.0,
        NozzleRegime::ShockInside => 1.0,
        NozzleRegime::Overexpanded => 2.0,
        NozzleRegime::Design => 3.0,
        _ => 4.0,
    }
}

fn bad(reason: &'static str) -> Error {
    Error::InvalidInput {
        name: "call",
        reason,
    }
}

fn np<T: Float>(number: u32, a: &[f64]) -> Out {
    let want = usize::try_from(number)
        .ok()
        .and_then(|i| ARITY.get(i))
        .ok_or(bad("unknown function number"))?;
    if a.len() != *want {
        return Err(bad("wrong argument count"));
    }
    let v: [T; 7] = core::array::from_fn(|i| T::from_f64(a.get(i).copied().unwrap_or(0.0)));
    let [a0, a1, a2, a3, a4, a5, a6] = v;
    match number {
        0 => one(n::mass_flow_parameter(a0, a1)),
        1 => one(n::choked_flow_parameter(a0)),
        2 => one(n::mass_flow(a0, a1, a2, a3, a4, a5)),
        3 => one(n::choked_mass_flow(a0, a1, a2, a3, a4)),
        4 => one(n::throat_area_for_mass_flow(a0, a1, a2, a3, a4)),
        5 => one(n::critical_pressure_ratio(a0)),
        6 => {
            let (mdot, choked) = n::discharge_mass_flow(a0, a1, a2, a3, a4, a5, a6)?;
            Ok(row([mdot.to_f64(), if choked { 1.0 } else { 0.0 }]))
        }
        7 => {
            let (r1, r2, r3) = n::nozzle_pressure_ratios(a0, a1)?;
            Ok(row([r1, r2, r3]))
        }
        8 => Ok(row([regime_code(n::nozzle_regime(a0, a1, a2)?)])),
        9 => {
            let (ms, a_s, me, pt) = n::nozzle_shock_location(a0, a1, a2)?;
            Ok(row([ms, a_s, me, pt]))
        }
        10 => one(n::thrust_coefficient(a0, a1, a2)),
        11 => one(n::thrust(a0, a1, a2)),
        12 => one(n::characteristic_velocity(a0, a1, a2)),
        13 => one(n::specific_impulse(a0, a1)),
        14 => one(c::isothermal_work_compression(a0, a1, a2, a3)),
        15 => one(c::isentropic_work_compression(a0, a1, a2, a3, a4, a5)),
        16 => one(c::isentropic_t_rise_compression(a0, a1, a2, a3, a4)),
        17 => one(c::polytropic_exponent(a0, a1)),
        18 => one(c::polytropic_efficiency_from_exponent(a0, a1)),
        19 => one(c::isentropic_efficiency_from_polytropic(a0, a1, a2)),
        20 => one(c::polytropic_efficiency_from_isentropic(a0, a1, a2)),
        21 => one(c::compression_power(a0, a1)),
        _ => one(c::compression_power_mass(a0, a1, a2)),
    }
}

/// Pipeline operation `op` (0 flow, 1 inlet pressure, 2 outlet pressure, 3 length, 4 diameter) of
/// formula `formula`; `a` is the eleven input fields and the flow `q` (used by 1 to 4).
fn pipe<T: Float>(formula: u32, op: u32, a: &[f64]) -> Out {
    if a.len() != 12 {
        return Err(bad("wrong argument count"));
    }
    let f = usize::try_from(formula)
        .ok()
        .and_then(|i| PIPELINE_FORMULAS.get(i).copied())
        .ok_or(Error::InvalidInput {
            name: "formula",
            reason: "must be 0 to 7",
        })?;
    let v: [T; 12] = core::array::from_fn(|i| T::from_f64(a.get(i).copied().unwrap_or(0.0)));
    let input = PipelineInput {
        sg: v[0],
        t_avg: v[1],
        length: v[2],
        diameter: v[3],
        p1: v[4],
        p2: v[5],
        z_avg: v[6],
        efficiency: v[7],
        viscosity: v[8],
        t_std: v[9],
        p_std: v[10],
    };
    let q = v[11];
    match op {
        0 => one(p::pipeline_flow(f, &input)),
        1 => one(p::pipeline_inlet_pressure(f, &input, q)),
        2 => one(p::pipeline_outlet_pressure(f, &input, q)),
        3 => one(p::pipeline_length(f, &input, q)),
        4 => one(p::pipeline_diameter(f, &input, q)),
        _ => Err(bad("unknown operation")),
    }
}

fn finish(out: Out) -> i32 {
    match out {
        Ok((values, _)) => {
            let mut record = error_record(&Error::NoValue { reason: "" });
            record.status = 0;
            store(record, values)
        }
        Err(error) => {
            let mut record = error_record(&error);
            if matches!(error, Error::InvalidInput { name: "call", .. }) {
                record.status = RM_COMP_WASM_BAD_CALL;
            }
            store(record, [f64::NAN; 6])
        }
    }
}

fn used(args: &[f64], count: u32) -> Result<&[f64], Error> {
    usize::try_from(count)
        .ok()
        .and_then(|c| args.get(..c))
        .ok_or(bad("bad argument count"))
}

/// Calls nozzle or compression function `n` on the first `count` of `a0` to `a6`, in `f32` if `single` is not 0.
/// Returns the status; results are read with `rm_comp_wasm_x28_result`.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_comp_wasm_np_call(single: i32, n: u32, count: u32, a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: f64) -> i32 {
    let args = [a0, a1, a2, a3, a4, a5, a6];
    finish(used(&args, count).and_then(|u| if single == 0 { np::<f64>(n, u) } else { np::<f32>(n, u) }))
}

/// Calls pipeline operation `op` for `formula` on the eleven input fields `a0` to `a10` and the flow `q`,
/// in `f32` if `single` is not 0. Returns the status; the result is read with `rm_comp_wasm_x28_result(0)`.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_comp_wasm_pipeline_call(single: i32, formula: u32, op: u32, a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: f64, a7: f64, a8: f64, a9: f64, a10: f64, q: f64) -> i32 {
    let args = [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, q];
    finish(if single == 0 { pipe::<f64>(formula, op, &args) } else { pipe::<f32>(formula, op, &args) })
}
