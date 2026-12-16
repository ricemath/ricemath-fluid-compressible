//! The X28 C exports give the same bits as the Rust crate, in `f64` and `f32`.
use core::ptr::null_mut;
use ricemath_fluid_compressible::{
    ShockBranch::{Strong, Weak},
    conical as c, reflection as r, shock_polar as p, vibrational as v,
};
use ricemath_fluid_compressible_capi::x28;

macro_rules! same {
    ($out:ident, $f:ident($($a:expr),+), $want:expr) => {{
        let want = $want;
        // SAFETY: `$out` holds six values, the largest result count; a null detail is allowed.
        let status = unsafe { x28::$f($($a,)+ $out.as_mut_ptr(), null_mut()) };
        assert_eq!(status, 0);
        assert_eq!($out.map(|x| x.to_bits())[..want.len()], want.map(|x| x.to_bits()));
    }};
}

macro_rules! agreement {
    ($test:ident, $t:ty, $flow:ident, $max:ident, $wave:ident, $velocity:ident, $pressure:ident,
     $reflect:ident, $wall:ident, $gamma:ident, $mach:ident, $ratio:ident, $shock:ident) => {
        #[test]
        #[rustfmt::skip]
        fn $test() {
            let (g, h): ($t, $t) = (1.4, 3056.0);
            let mut o: [$t; 6] = [0.0; 6];
            let s = c::conical_shock_flow_taylor_maccoll(g, 3.0, 0.6).unwrap();
            same!(o, $flow(g, 3.0, 0.6), [s.cone_angle, s.surface_mach, s.surface_pressure_ratio]);
            same!(o, $max(g, 3.0), [c::conical_shock_max_cone_angle_taylor_maccoll(g, 3.0).unwrap()]);
            for (code, b) in [(0, Weak), (1, Strong)] {
                same!(o, $wave(g, 3.0, 0.3, code), [c::conical_shock_wave_angle_taylor_maccoll(g, 3.0, 0.3, b).unwrap()]);
                let s = r::oblique_shock_regular_reflection(g, 3.0, 0.5, b).unwrap();
                same!(o, $reflect(g, 3.0, 0.5, code),
                    [s.deflection, s.intermediate_mach, s.reflected_wave_angle, s.wall_angle, s.downstream_mach, s.pressure_ratio]);
            }
            same!(o, $velocity(g, 2.0, 0.9), <[$t; 2]>::from(p::shock_polar_velocity(g, 2.0, 0.9).unwrap()));
            same!(o, $pressure(g, 2.0, 0.9), <[$t; 2]>::from(p::shock_polar_pressure(g, 2.0, 0.9).unwrap()));
            same!(o, $wall(g, 2.0), [r::end_wall_reflected_shock_pressure_ratio(g, 2.0).unwrap()]);
            same!(o, $gamma(g, h, 1000.0), [v::vibrational_gamma(g, h, 1000.0).unwrap()]);
            same!(o, $mach(g, h, 2000.0, 1000.0), [v::vibrational_isentropic_mach(g, h, 2000.0, 1000.0).unwrap()]);
            same!(o, $ratio(g, h, 2000.0, 1000.0), [v::vibrational_isentropic_pressure_ratio(g, h, 2000.0, 1000.0).unwrap()]);
            let s = v::vibrational_normal_shock(g, h, 3.0, 300.0).unwrap();
            same!(o, $shock(g, h, 3.0, 300.0), [s.pressure_ratio, s.density_ratio, s.temperature_ratio]);
        }
    };
}

agreement! { f64_bits, f64,
    rm_comp_conical_shock_flow_taylor_maccoll, rm_comp_conical_shock_max_cone_angle_taylor_maccoll,
    rm_comp_conical_shock_wave_angle_taylor_maccoll, rm_comp_shock_polar_velocity,
    rm_comp_shock_polar_pressure, rm_comp_oblique_shock_regular_reflection,
    rm_comp_end_wall_reflected_shock_pressure_ratio, rm_comp_vibrational_gamma,
    rm_comp_vibrational_isentropic_mach, rm_comp_vibrational_isentropic_pressure_ratio,
    rm_comp_vibrational_normal_shock
}
agreement! { f32_bits, f32,
    rm_comp_conical_shock_flow_taylor_maccoll_f32, rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32,
    rm_comp_conical_shock_wave_angle_taylor_maccoll_f32, rm_comp_shock_polar_velocity_f32,
    rm_comp_shock_polar_pressure_f32, rm_comp_oblique_shock_regular_reflection_f32,
    rm_comp_end_wall_reflected_shock_pressure_ratio_f32, rm_comp_vibrational_gamma_f32,
    rm_comp_vibrational_isentropic_mach_f32, rm_comp_vibrational_isentropic_pressure_ratio_f32,
    rm_comp_vibrational_normal_shock_f32
}

#[test]
fn errors_leave_out_and_give_codes() {
    let mut out = [-1.0_f64; 6];
    let (o, d) = (out.as_mut_ptr(), null_mut());
    // SAFETY: `o` holds six values or is null; a null detail is allowed.
    let codes = unsafe {
        [
            // gamma is argument 0: kind 1 + 256. branch is argument 3: kind 1 + 4 * 256.
            x28::rm_comp_shock_polar_velocity(1.0, 2.0, 0.9, o, d),
            x28::rm_comp_oblique_shock_regular_reflection(1.4, 3.0, 0.5, 9, o, d),
            // A null out is argument 2 of this call: kind 4 + 3 * 256.
            x28::rm_comp_end_wall_reflected_shock_pressure_ratio(1.4, 2.0, null_mut(), d),
        ]
    };
    assert_eq!(codes, [257, 1025, 772]);
    assert_eq!(out.map(f64::to_bits), [(-1.0_f64).to_bits(); 6]);
}
