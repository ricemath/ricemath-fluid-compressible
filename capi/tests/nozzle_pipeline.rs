//! The nozzle, compression and pipeline C exports replay the reference files of `tests/`
//! with the tolerance of the Rust tests, and report invalid input.
use core::ptr::null_mut;
use ricemath_fluid_compressible_capi::nozzle_pipeline::*;
use ricemath_fluid_compressible_capi::{
    RM_COMP_INVALID_INPUT, RM_COMP_NULL_POINTER, RmCompErrorDetail,
};
mod refs {
    include!("../../tests/pipeline/refs.rs");
}
const DATA: &str = include_str!("../../tests/data/nozzle_reference.tsv");

fn close(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1e-300),
        "{what}: got {got}, want {want}"
    );
}
fn rows(name: &str) -> Vec<Vec<f64>> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            (f.next() == Some(name)).then(|| f.map(|x| x.parse().unwrap_or(f64::NAN)).collect())
        })
        .collect()
}
macro_rules! call {
    ($f:ident($($a:expr),*) -> $n:literal) => {{
        let mut out = [0.0_f64; $n];
        // SAFETY: `out` has room for all results; a null detail is allowed.
        let code = unsafe { $f($($a,)* out.as_mut_ptr(), null_mut()) };
        assert_eq!(code, 0, stringify!($f));
        out
    }};
}

#[test]
fn nozzle_basic_rows_replay() {
    for r in rows("critical") {
        close(
            call!(rm_comp_nozzle_critical_pressure_ratio(r[0]) -> 1)[0],
            r[1],
            1e-11,
            "critical",
        );
    }
    for r in rows("choked_param") {
        close(
            call!(rm_comp_nozzle_choked_flow_parameter(r[0]) -> 1)[0],
            r[1],
            1e-11,
            "choked",
        );
    }
    for r in rows("param") {
        close(
            call!(rm_comp_nozzle_mass_flow_parameter(r[1], r[0]) -> 1)[0],
            r[2],
            1e-11,
            "param",
        );
    }
    for r in rows("ratios") {
        let tol = if r[1] < 1.01 { 1e-8 } else { 1e-11 };
        let o = call!(rm_comp_nozzle_pressure_ratios(r[1], r[0]) -> 3);
        for i in 0..3 {
            close(o[i], r[2 + i], tol, "ratios");
        }
    }
    for r in rows("cf") {
        let tol = if r[1] < 1.01 { 1e-8 } else { 1e-11 };
        close(
            call!(rm_comp_nozzle_thrust_coefficient(r[1], r[2], r[0]) -> 1)[0],
            r[3],
            tol,
            "cf",
        );
    }
}

#[test]
fn nozzle_regime_shock_rows_replay() {
    for r in rows("regime") {
        let mut code = -1_i32;
        // SAFETY: `code` is one value; a null detail is allowed.
        let status = unsafe {
            rm_comp_nozzle_regime(r[1], r[2], r[0], core::ptr::from_mut(&mut code), null_mut())
        };
        assert_eq!((status, f64::from(code)), (0, r[3]));
    }
    for r in rows("shock") {
        let tol = if r[1] < 1.01 { 1e-7 } else { 1e-10 };
        let o = call!(rm_comp_nozzle_shock_location(r[1], r[2], r[0]) -> 4);
        for i in 0..4 {
            close(o[i], r[3 + i], tol, "shock");
        }
    }
}

#[test]
fn nozzle_flow_rows_replay() {
    for r in rows("choked_mdot") {
        close(
            call!(rm_comp_nozzle_choked_mass_flow(r[0], r[1], r[2], r[3], r[4]) -> 1)[0],
            r[5],
            1e-11,
            "mdot",
        );
        close(
            call!(rm_comp_nozzle_throat_area_for_mass_flow(r[5], r[1], r[2], r[3], r[4]) -> 1)[0],
            r[0],
            1e-11,
            "area",
        );
    }
    for r in rows("discharge") {
        let o = call!(rm_comp_nozzle_discharge_mass_flow(r[0], r[1], r[2], r[3], r[4], r[5], r[6]) -> 2);
        close(o[0], r[7], 1e-11, "discharge");
        assert_eq!(o[1], r[8]);
    }
    for r in rows("cstar") {
        close(
            call!(rm_comp_nozzle_characteristic_velocity(r[0], r[1], r[2]) -> 1)[0],
            r[3],
            1e-11,
            "c*",
        );
    }
}

#[test]
fn nozzle_performance_rows_replay() {
    for r in rows("isp") {
        close(
            call!(rm_comp_nozzle_specific_impulse(r[0], r[1]) -> 1)[0],
            r[2],
            1e-11,
            "isp",
        );
    }
    close(
        call!(rm_comp_nozzle_thrust(0.001, 1e6, 1.5) -> 1)[0],
        1500.0,
        1e-15,
        "thrust",
    );
    close(
        call!(rm_comp_nozzle_mass_flow(0.001, 1.0, 1e6, 300.0, 1.4, 287.05) -> 1)[0],
        call!(rm_comp_nozzle_choked_mass_flow(0.001, 1e6, 300.0, 1.4, 287.05) -> 1)[0],
        1e-11,
        "mass_flow at Mach 1",
    );
}

fn input(row: &[f64; 11]) -> RmCompPipelineInput {
    RmCompPipelineInput {
        sg: row[1],
        t_avg: row[2],
        length: row[3],
        diameter: row[4],
        p1: row[5],
        p2: row[6],
        z_avg: row[7],
        efficiency: row[8],
        viscosity: row[9],
        t_std: 288.7,
        p_std: 101_325.0,
    }
}
#[test]
fn pipeline_cases_replay() {
    assert_eq!(refs::CASES.len(), 60);
    assert_eq!(refs::PAGE.first().map(|r| r.len()), Some(4));
    for row in refs::CASES {
        let f = (0..8_i32)
            .find(|&k| (f64::from(k) - row[0]).abs() < 0.5)
            .unwrap();
        let (i, q) = (input(row), row[10]);
        close(
            call!(rm_comp_pipeline_flow(f, core::ptr::from_ref(&i)) -> 1)[0],
            q,
            1e-12,
            "flow",
        );
        close(
            call!(rm_comp_pipeline_inlet_pressure(f, core::ptr::from_ref(&i), q) -> 1)[0],
            i.p1,
            1e-10,
            "p1",
        );
        close(
            call!(rm_comp_pipeline_outlet_pressure(f, core::ptr::from_ref(&i), q) -> 1)[0],
            i.p2,
            1e-10,
            "p2",
        );
        close(
            call!(rm_comp_pipeline_length(f, core::ptr::from_ref(&i), q) -> 1)[0],
            i.length,
            1e-10,
            "length",
        );
        close(
            call!(rm_comp_pipeline_diameter(f, core::ptr::from_ref(&i), q) -> 1)[0],
            i.diameter,
            1e-10,
            "diameter",
        );
        let all = call!(rm_comp_pipeline_flow_all(core::ptr::from_ref(&i)) -> 8);
        close(all[usize::try_from(f).unwrap()], q, 1e-12, "flow_all");
    }
}

#[test]
fn compression_roundtrips() {
    let eta_s = call!(rm_comp_isentropic_efficiency_from_polytropic(3.0, 1.4, 0.8) -> 1)[0];
    close(
        call!(rm_comp_polytropic_efficiency_from_isentropic(3.0, 1.4, eta_s) -> 1)[0],
        0.8,
        1e-12,
        "eta_p",
    );
    let n = call!(rm_comp_polytropic_exponent(1.4, 0.8) -> 1)[0];
    close(
        call!(rm_comp_polytropic_efficiency_from_exponent(1.4, n) -> 1)[0],
        0.8,
        1e-12,
        "from n",
    );
    assert!(call!(rm_comp_isothermal_work_compression(1e5, 3e5, 300.0, 1.0) -> 1)[0] > 0.0);
    assert!(
        call!(rm_comp_isentropic_work_compression(300.0, 1.4, 1e5, 3e5, 1.0, 0.8) -> 1)[0] > 0.0
    );
    assert!(call!(rm_comp_isentropic_t_rise_compression(300.0, 1e5, 3e5, 1.4, 0.8) -> 1)[0] > 0.0);
    close(
        call!(rm_comp_compression_power(1000.0, 2.0) -> 1)[0],
        2000.0,
        1e-12,
        "power",
    );
    close(
        call!(rm_comp_compression_power_mass(1000.0, 0.5, 1.0) -> 1)[0],
        2000.0,
        1e-12,
        "power mass",
    );
}

#[test]
fn invalid_input_reports_detail_and_f32_agrees() {
    let mut detail = core::mem::MaybeUninit::<RmCompErrorDetail>::zeroed();
    let mut out = 0.0_f64;
    // SAFETY: valid out and detail pointers.
    let code = unsafe {
        rm_comp_nozzle_choked_flow_parameter(
            -1.0,
            core::ptr::from_mut(&mut out),
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code & 0xff, RM_COMP_INVALID_INPUT);
    // SAFETY: the call wrote the detail.
    assert_eq!(unsafe { detail.assume_init() }.code, code);
    let i = input(&refs::CASES[0]);
    // SAFETY: valid input and out; formula code 99 is the tested case.
    let c1 = unsafe {
        rm_comp_pipeline_flow(
            99,
            core::ptr::from_ref(&i),
            core::ptr::from_mut(&mut out),
            null_mut(),
        )
    };
    assert_eq!(c1 & 0xff, RM_COMP_INVALID_INPUT);
    // SAFETY: null input and null out are the tested cases.
    let c2 = unsafe {
        rm_comp_pipeline_flow(
            0,
            core::ptr::null(),
            core::ptr::from_mut(&mut out),
            null_mut(),
        )
    };
    assert_eq!(c2 & 0xff, RM_COMP_INVALID_INPUT);
    // SAFETY: null out is the tested case.
    let c3 = unsafe { rm_comp_nozzle_thrust(1.0, 1.0, 1.0, null_mut(), null_mut()) };
    assert_eq!(c3 & 0xff, RM_COMP_NULL_POINTER);
    let mut o32 = 0.0_f32;
    // SAFETY: valid pointers.
    let c4 = unsafe {
        rm_comp_nozzle_critical_pressure_ratio_f32(1.4, core::ptr::from_mut(&mut o32), null_mut())
    };
    assert_eq!(c4, 0);
    close(
        f64::from(o32),
        call!(rm_comp_nozzle_critical_pressure_ratio(1.4) -> 1)[0],
        1e-6,
        "f32",
    );
}
