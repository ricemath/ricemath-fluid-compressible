//! The X28 C exports give the same bits as the Rust crate, in `f64` and `f32`.
use core::ptr::null_mut;
use ricemath_fluid_compressible::{
    ShockBranch::{Strong, Weak},
    conical, reflection, shock_polar, vibrational,
};
use ricemath_fluid_compressible_capi::{RmCompErrorDetail, x28};

/// Calls one export. Every pointer given here is null or valid for all results.
macro_rules! call {
    ($e:expr) => {{
        // SAFETY: `out` is null or holds six values, the largest result count; `detail` is
        // null or one local struct.
        unsafe { $e }
    }};
}

macro_rules! agreement {
    ($test:ident, $t:ty, $flow:ident, $max:ident, $wave:ident, $velocity:ident, $pressure:ident,
     $reflect:ident, $wall:ident, $gamma:ident, $mach:ident, $ratio:ident, $shock:ident) => {
        #[test]
        fn $test() {
            let g: $t = 1.4;
            let d = null_mut::<RmCompErrorDetail>();
            let mut out: [$t; 6] = [0.0; 6];
            let o = out.as_mut_ptr();
            let same = |got: &[$t], want: &[$t]| {
                for (a, b) in got.iter().zip(want) {
                    assert_eq!(a.to_bits(), b.to_bits(), "{a} {b}");
                }
            };
            assert_eq!(call!(x28::$flow(g, 3.0, 0.6, o, d)), 0);
            let c = conical::conical_shock_flow_taylor_maccoll(g, 3.0, 0.6).unwrap();
            same(
                &out,
                &[c.cone_angle, c.surface_mach, c.surface_pressure_ratio],
            );
            assert_eq!(call!(x28::$max(g, 3.0, o, d)), 0);
            let max = conical::conical_shock_max_cone_angle_taylor_maccoll(g, 3.0).unwrap();
            same(&out, &[max]);
            for (code, branch) in [(0, Weak), (1, Strong)] {
                assert_eq!(call!(x28::$wave(g, 3.0, 0.3, code, o, d)), 0);
                let wave =
                    conical::conical_shock_wave_angle_taylor_maccoll(g, 3.0, 0.3, branch).unwrap();
                same(&out, &[wave]);
                assert_eq!(call!(x28::$reflect(g, 3.0, 0.5, code, o, d)), 0);
                let r = reflection::oblique_shock_regular_reflection(g, 3.0, 0.5, branch).unwrap();
                same(
                    &out,
                    &[
                        r.deflection,
                        r.intermediate_mach,
                        r.reflected_wave_angle,
                        r.wall_angle,
                        r.downstream_mach,
                        r.pressure_ratio,
                    ],
                );
            }
            assert_eq!(call!(x28::$velocity(g, 2.0, 0.9, o, d)), 0);
            let (u, v) = shock_polar::shock_polar_velocity(g, 2.0, 0.9).unwrap();
            same(&out, &[u, v]);
            assert_eq!(call!(x28::$pressure(g, 2.0, 0.9, o, d)), 0);
            let (a, p) = shock_polar::shock_polar_pressure(g, 2.0, 0.9).unwrap();
            same(&out, &[a, p]);
            assert_eq!(call!(x28::$wall(g, 2.0, o, d)), 0);
            let wall = reflection::end_wall_reflected_shock_pressure_ratio(g, 2.0).unwrap();
            same(&out, &[wall]);
            assert_eq!(call!(x28::$gamma(g, 3056.0, 1000.0, o, d)), 0);
            let gamma = vibrational::vibrational_gamma(g, 3056.0, 1000.0).unwrap();
            same(&out, &[gamma]);
            assert_eq!(call!(x28::$mach(g, 3056.0, 2000.0, 1000.0, o, d)), 0);
            let mach = vibrational::vibrational_isentropic_mach(g, 3056.0, 2000.0, 1000.0).unwrap();
            same(&out, &[mach]);
            assert_eq!(call!(x28::$ratio(g, 3056.0, 2000.0, 1000.0, o, d)), 0);
            let ratio =
                vibrational::vibrational_isentropic_pressure_ratio(g, 3056.0, 2000.0, 1000.0)
                    .unwrap();
            same(&out, &[ratio]);
            assert_eq!(call!(x28::$shock(g, 3056.0, 3.0, 300.0, o, d)), 0);
            let s = vibrational::vibrational_normal_shock(g, 3056.0, 3.0, 300.0).unwrap();
            same(
                &out,
                &[s.pressure_ratio, s.density_ratio, s.temperature_ratio],
            );
        }
    };
}

agreement!(
    f64_bits,
    f64,
    rm_comp_conical_shock_flow_taylor_maccoll,
    rm_comp_conical_shock_max_cone_angle_taylor_maccoll,
    rm_comp_conical_shock_wave_angle_taylor_maccoll,
    rm_comp_shock_polar_velocity,
    rm_comp_shock_polar_pressure,
    rm_comp_oblique_shock_regular_reflection,
    rm_comp_end_wall_reflected_shock_pressure_ratio,
    rm_comp_vibrational_gamma,
    rm_comp_vibrational_isentropic_mach,
    rm_comp_vibrational_isentropic_pressure_ratio,
    rm_comp_vibrational_normal_shock
);
agreement!(
    f32_bits,
    f32,
    rm_comp_conical_shock_flow_taylor_maccoll_f32,
    rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32,
    rm_comp_conical_shock_wave_angle_taylor_maccoll_f32,
    rm_comp_shock_polar_velocity_f32,
    rm_comp_shock_polar_pressure_f32,
    rm_comp_oblique_shock_regular_reflection_f32,
    rm_comp_end_wall_reflected_shock_pressure_ratio_f32,
    rm_comp_vibrational_gamma_f32,
    rm_comp_vibrational_isentropic_mach_f32,
    rm_comp_vibrational_isentropic_pressure_ratio_f32,
    rm_comp_vibrational_normal_shock_f32
);

#[test]
fn errors_leave_out_and_give_codes() {
    let mut out = [-1.0_f64; 6];
    let mut detail = RmCompErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    let o = out.as_mut_ptr();
    let d = &raw mut detail;
    // gamma is argument 0: kind 1 + 256.
    assert_eq!(
        call!(x28::rm_comp_shock_polar_velocity(1.0, 2.0, 0.9, o, d)),
        257
    );
    assert_eq!(detail.code, 257);
    // branch is argument 3: kind 1 + 4 * 256.
    let code = call!(x28::rm_comp_oblique_shock_regular_reflection(
        1.4, 3.0, 0.5, 9, o, d
    ));
    assert_eq!(code, 1025);
    // A null out is argument 2 of the end-wall call: kind 4 + 3 * 256.
    let null = null_mut();
    let code = call!(x28::rm_comp_end_wall_reflected_shock_pressure_ratio(
        1.4, 2.0, null, d
    ));
    assert_eq!(code, 772);
    assert!(out.iter().all(|v| v.to_bits() == (-1.0_f64).to_bits()));
}
