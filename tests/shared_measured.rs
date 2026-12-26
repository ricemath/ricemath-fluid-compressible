//! The measured-value type is the shared type of the ricemath libraries.

use ricemath_fluid_compressible::uncertain::{self, UncertainError};
use ricemath_fluid_compressible::{Regime, isentropic_mach_from_area_ratio_u};

#[test]
fn shared_measured_goes_into_a_u_function_with_no_conversion() {
    let gamma = num_core::measured::Measured::new(1.4_f64, 0.01).unwrap();
    let ratio = num_core::measured::Measured::new(2.0_f64, 0.05).unwrap();
    let out = isentropic_mach_from_area_ratio_u(gamma, ratio, Regime::Supersonic).unwrap();
    // The local path is the same type.
    let same: uncertain::Measured<f64> = gamma;
    let again = isentropic_mach_from_area_ratio_u(same, ratio, Regime::Supersonic).unwrap();
    assert_eq!(out.value.to_bits(), again.value.to_bits());
    assert!(out.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_an_input_with_no_uncertainty() {
    let third = uncertain::Fraction::new(1, 3).unwrap();
    let m = uncertain::Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn shared_error_becomes_the_library_error_with_the_same_text() {
    fn make() -> Result<uncertain::Measured<f64>, UncertainError> {
        Ok(uncertain::Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
