//! Given / When / Then tests of the uncertain forms of `isentropic_mach_from_pressure_ratio`.
//! The reference table has no rows for this form yet (its generator needs sympy, which this
//! machine lacks), so these tests check the value bits, the seams and the slope by finite differences.

use ricemath_fluid_compressible::uncertain::{Measured, UncertainError};
use ricemath_fluid_compressible::{
    isentropic_mach_from_pressure_ratio, isentropic_mach_from_pressure_ratio_propagate,
    isentropic_mach_from_pressure_ratio_u,
};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

// Given exact inputs, when the _u form runs, then the value has the bits of the plain call.
#[test]
fn value_bits_match_plain_call() {
    for &(g, r) in &[(1.4_f64, 1.8_f64), (1.1, 2.0), (5.0 / 3.0, 7.5), (1.4, 1.0)] {
        let plain = isentropic_mach_from_pressure_ratio(g, r).unwrap();
        let u = isentropic_mach_from_pressure_ratio_u(m(g, 0.0), m(r, 0.0)).unwrap();
        assert_eq!(u.value.to_bits(), plain.to_bits(), "g={g} r={r}");
        if (r - 1.0).abs() < f64::EPSILON {
            continue; // the slope at ratio 1 is not finite, so only the _u form is checked there
        }
        let p = isentropic_mach_from_pressure_ratio_propagate([g, r], [0.0, 0.0], None).unwrap();
        assert_eq!(
            p.output.value.to_bits(),
            plain.to_bits(),
            "propagate g={g} r={r}"
        );
    }
}

// Given ratio = 1 with a standard deviation, when the slope is taken, then it is not finite and
// the call gives Unavailable (the seam at the edge of the range).
#[test]
fn ratio_one_with_spread_is_unavailable() {
    assert!(matches!(
        isentropic_mach_from_pressure_ratio_u(m(1.4, 0.01), m(1.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        isentropic_mach_from_pressure_ratio_propagate([1.4, 1.0], [0.0, 0.01], None),
        Err(UncertainError::Unavailable(_))
    ));
}

// Given ratio just above 1, when the spread is taken, then the standard deviation matches a
// central finite difference of the plain call.
#[test]
fn slope_matches_finite_difference_near_edge() {
    let (g, r, ur) = (1.4_f64, 1.0001_f64, 1e-7_f64);
    let u = isentropic_mach_from_pressure_ratio_u(m(g, 0.0), m(r, ur)).unwrap();
    let h = 1e-8;
    let dm = (isentropic_mach_from_pressure_ratio(g, r + h).unwrap()
        - isentropic_mach_from_pressure_ratio(g, r - h).unwrap())
        / (2.0 * h);
    assert!(
        (u.std_dev - dm.abs() * ur).abs() <= 1e-6 * u.std_dev,
        "{} vs {}",
        u.std_dev,
        dm * ur
    );
}

// Given gamma and ratio linked by a correlation, when the propagate form runs, then the standard
// deviation matches the correlated slope of the plain call.
#[test]
fn linked_inputs_match_finite_difference() {
    let (g, r) = (1.3_f64, 2.5_f64);
    let (sg, sr) = (0.01_f64, 0.05_f64);
    let corr = [[1.0, 0.5], [0.5, 1.0]];
    let p = isentropic_mach_from_pressure_ratio_propagate([g, r], [sg, sr], Some(&corr)).unwrap();
    let h = 1e-6;
    let f = |gg: f64, rr: f64| isentropic_mach_from_pressure_ratio(gg, rr).unwrap();
    let dg = (f(g + h, r) - f(g - h, r)) / (2.0 * h);
    let dr = (f(g, r + h) - f(g, r - h)) / (2.0 * h);
    let var = (dg * sg).powi(2) + (dr * sr).powi(2) + 2.0 * 0.5 * dg * sg * dr * sr;
    assert!((p.output.std_dev - var.sqrt()).abs() <= 1e-5 * var.sqrt());
}
