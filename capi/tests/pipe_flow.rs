//! The pipe-flow C exports replay the reference file of `tests/pipe_flow/` with the tolerances of
//! `tests/pipe_flow.rs`, match the Rust crate bit for bit, and give codes for invalid input.
use core::ptr::null_mut;
use ricemath_fluid_compressible::pipe_flow as p;
use ricemath_fluid_compressible_capi::pipe_flow as c;

#[rustfmt::skip] // generated file, read in place
#[path = "../../tests/pipe_flow/refs.rs"]
mod refs;

macro_rules! call {
    ($f:ident($($a:expr),+)) => {{
        // SAFETY: every `out` here is null or six values; a null detail is allowed.
        unsafe { c::$f($($a),+) }
    }};
}

#[track_caller]
fn close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

#[test]
fn isothermal_replays_reference() {
    let mut o = [0.0_f64; 6];
    for &[p1, g, t, r, f, l, d, p2] in refs::ISO {
        {
            assert_eq!(
                call!(rm_comp_isothermal_mass_flux(
                    p1,
                    p2,
                    t,
                    r,
                    f,
                    l,
                    d,
                    o.as_mut_ptr(),
                    null_mut()
                )),
                0
            );
            close(o[0], g, 1e-9);
            assert_eq!(o[2], 0.0);
            assert_eq!(
                call!(rm_comp_isothermal_outlet_pressure(
                    p1,
                    g,
                    t,
                    r,
                    f,
                    l,
                    d,
                    o.as_mut_ptr(),
                    null_mut()
                )),
                0
            );
            close(o[0], p2, 1e-9);
            assert_eq!(
                call!(rm_comp_isothermal_inlet_pressure(
                    p2,
                    g,
                    t,
                    r,
                    f,
                    l,
                    d,
                    o.as_mut_ptr(),
                    null_mut()
                )),
                0
            );
            close(o[0], p1, 1e-9);
        }
    }
}

#[test]
fn adiabatic_replays_reference() {
    let (r, t1, p1) = (287.05_f64, 300.0, 3.0e5);
    let mut o = [0.0_f64; 6];
    for &[gamma, m1, n, m2, pr, tr] in refs::ADI {
        let (d, f) = (0.05, 0.02);
        let loss = f * (n * d / f) / d;
        // SAFETY: `o` holds six values; a null detail is allowed.
        let code = call!(rm_comp_adiabatic_mass_flux(
            gamma,
            p1,
            t1,
            p1 * pr,
            r,
            loss,
            o.as_mut_ptr(),
            null_mut()
        ));
        assert_eq!(code, 0);
        close(o[1], m1, 1e-8);
        close(o[2], m2, 1e-8);
        close(o[3], t1 * tr, 1e-9);
        close(o[0], p1 * m1 * (gamma / (r * t1)).sqrt(), 1e-8);
        assert_eq!(o[5], 0.0);
    }
}

#[test]
fn bits_equal_rust_in_both_widths() {
    let mut o = [0.0_f64; 6];
    let mut s = [0.0_f32; 6];
    {
        assert_eq!(
            call!(rm_comp_isothermal_choke_pressure_ratio(
                4.0,
                o.as_mut_ptr(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            o[0].to_bits(),
            p::isothermal_choke_pressure_ratio(4.0_f64)
                .unwrap()
                .to_bits()
        );
        assert_eq!(
            call!(rm_comp_isothermal_choke_pressure_ratio_f32(
                4.0,
                s.as_mut_ptr(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            s[0].to_bits(),
            p::isothermal_choke_pressure_ratio(4.0_f32)
                .unwrap()
                .to_bits()
        );
    }
}

#[test]
fn bits_equal_rust_f32_flux() {
    let mut s = [0.0_f32; 6];
    {
        let w =
            p::isothermal_mass_flux(5.0e5_f32, 1.0e5, 300.0, 287.05, 0.02, 100.0, 0.05).unwrap();
        assert_eq!(
            call!(rm_comp_isothermal_mass_flux_f32(
                5.0e5,
                1.0e5,
                300.0,
                287.05,
                0.02,
                100.0,
                0.05,
                s.as_mut_ptr(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            s.map(f32::to_bits)[..3],
            [
                w.mass_flux,
                w.outlet_pressure,
                f32::from(u8::from(w.choked))
            ]
            .map(f32::to_bits)
        );
    }
}

#[test]
fn bits_equal_rust_adiabatic() {
    let mut o = [0.0_f64; 6];
    {
        let a = p::adiabatic_mass_flux(1.4_f64, 3.0e5, 300.0, 1.0e3, 287.05, 32.0).unwrap();
        assert_eq!(
            call!(rm_comp_adiabatic_mass_flux(
                1.4,
                3.0e5,
                300.0,
                1.0e3,
                287.05,
                32.0,
                o.as_mut_ptr(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            o.map(f64::to_bits),
            [
                a.mass_flux,
                a.mach1,
                a.mach2,
                a.temperature2,
                a.outlet_pressure,
                1.0
            ]
            .map(f64::to_bits)
        );
    }
}

#[test]
fn bits_equal_rust_volume() {
    let mut o = [0.0_f64; 6];
    {
        let q = p::volumetric_flow_at_reference(2.0_f64, 287.05, 101_325.0, 273.15).unwrap();
        assert_eq!(
            call!(rm_comp_volumetric_flow_at_reference(
                2.0,
                287.05,
                101_325.0,
                273.15,
                o.as_mut_ptr(),
                null_mut()
            )),
            0
        );
        assert_eq!(o[0].to_bits(), q.to_bits());
    }
}

#[test]
fn invalid_input_gives_code_and_leaves_out() {
    let mut o = [-1.0_f64; 6];
    let (bad, null) = (
        call!(rm_comp_isothermal_mass_flux(
            0.0,
            1.0,
            300.0,
            287.05,
            0.02,
            100.0,
            0.05,
            o.as_mut_ptr(),
            null_mut()
        )),
        call!(rm_comp_volumetric_flow_at_reference(
            1.0,
            287.05,
            1e5,
            300.0,
            null_mut(),
            null_mut()
        )),
    );
    assert_eq!(bad & 255, 1);
    assert_eq!(bad >> 8, 1); // argument 1: p1
    assert_eq!(null & 255, 4);
    assert_eq!(o, [-1.0; 6]);
}
