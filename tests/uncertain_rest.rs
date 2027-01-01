// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Fixed-seed Monte Carlo checks for the measured forms.
use fluid::Float;
use fluid::uncertain::Measured;
use ricemath_fluid_compressible as fluid;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn m32(v: f64, s: f64) -> Measured<f32> {
    Measured::new(f32::from_f64(v), f32::from_f64(s)).unwrap()
}
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

#[test]
fn isentropic_t_rise_compression_u_agrees_with_monte_carlo() {
    use fluid::compression::isentropic_t_rise_compression as plain;
    use fluid::uncertain_rest::isentropic_t_rise_compression_u as measured;
    let x = [300.0, 100_000.0, 500_000.0, 1.4, 0.8];
    let u = [0.3, 100.0, 500.0, 0.0014, 0.0008];
    let [a0, a1, a2, a3, a4] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4).unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        let r = plain(*a0, *a1, *a2, *a3, *a4).unwrap();
        [r]
    };
    check(
        "isentropic_t_rise_compression",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2, a3, a4] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value(), a2.value(), a3.value(), a4.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn polytropic_exponent_u_agrees_with_monte_carlo() {
    use fluid::compression::polytropic_exponent as plain;
    use fluid::uncertain_rest::polytropic_exponent_u as measured;
    let x = [1.4, 0.8];
    let u = [0.0014, 0.0008];
    let [a0, a1] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = plain(*a0, *a1).unwrap();
        [r]
    };
    check(
        "polytropic_exponent",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn polytropic_efficiency_from_exponent_u_agrees_with_monte_carlo() {
    use fluid::compression::polytropic_efficiency_from_exponent as plain;
    use fluid::uncertain_rest::polytropic_efficiency_from_exponent_u as measured;
    let x = [1.4, 1.5];
    let u = [0.0014, 0.0015];
    let [a0, a1] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = plain(*a0, *a1).unwrap();
        [r]
    };
    check(
        "polytropic_efficiency_from_exponent",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn isentropic_efficiency_from_polytropic_u_agrees_with_monte_carlo() {
    use fluid::compression::isentropic_efficiency_from_polytropic as plain;
    use fluid::uncertain_rest::isentropic_efficiency_from_polytropic_u as measured;
    let x = [4.0, 1.4, 0.8];
    let u = [0.004, 0.0014, 0.0008];
    let [a0, a1, a2] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let r = plain(*a0, *a1, *a2).unwrap();
        [r]
    };
    check(
        "isentropic_efficiency_from_polytropic",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value(), a2.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn polytropic_efficiency_from_isentropic_u_agrees_with_monte_carlo() {
    use fluid::compression::polytropic_efficiency_from_isentropic as plain;
    use fluid::uncertain_rest::polytropic_efficiency_from_isentropic_u as measured;
    let x = [4.0, 1.4, 0.8];
    let u = [0.004, 0.0014, 0.0008];
    let [a0, a1, a2] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let r = plain(*a0, *a1, *a2).unwrap();
        [r]
    };
    check(
        "polytropic_efficiency_from_isentropic",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value(), a2.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn compression_power_u_agrees_with_monte_carlo() {
    use fluid::compression::compression_power as plain;
    use fluid::uncertain_rest::compression_power_u as measured;
    let x = [1000.0, 2.0];
    let u = [1.0, 0.002];
    let [a0, a1] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = plain(*a0, *a1).unwrap();
        [r]
    };
    check(
        "compression_power",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn compression_power_mass_u_agrees_with_monte_carlo() {
    use fluid::compression::compression_power_mass as plain;
    use fluid::uncertain_rest::compression_power_mass_u as measured;
    let x = [1000.0, 0.5, 2.0];
    let u = [1.0, 0.0005, 0.002];
    let [a0, a1, a2] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let r = plain(*a0, *a1, *a2).unwrap();
        [r]
    };
    check(
        "compression_power_mass",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value(), a2.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn mass_flow_parameter_u_agrees_with_monte_carlo() {
    use fluid::nozzle::mass_flow_parameter as plain;
    use fluid::uncertain_rest::mass_flow_parameter_u as measured;
    let x = [0.6, 1.4];
    let u = [0.0006, 0.0014];
    let [a0, a1] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = plain(*a0, *a1).unwrap();
        [r]
    };
    check(
        "mass_flow_parameter",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn choked_flow_parameter_u_agrees_with_monte_carlo() {
    use fluid::nozzle::choked_flow_parameter as plain;
    use fluid::uncertain_rest::choked_flow_parameter_u as measured;
    let x = [1.4];
    let u = [0.0014];
    let [a0] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0).unwrap();
    let f = |[a0]: &[f64; 1]| {
        let r = plain(*a0).unwrap();
        [r]
    };
    check(
        "choked_flow_parameter",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0).unwrap();
    let expected = {
        let r = plain(a0.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn mass_flow_u_agrees_with_monte_carlo() {
    use fluid::nozzle::mass_flow as plain;
    use fluid::uncertain_rest::mass_flow_u as measured;
    let x = [0.001, 0.6, 1_000_000.0, 300.0, 1.4, 287.05];
    let u = [0.000_001, 0.0006, 1000.0, 0.3, 0.0014, 0.287_05];
    let [a0, a1, a2, a3, a4, a5] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5).unwrap();
    let f = |[a0, a1, a2, a3, a4, a5]: &[f64; 6]| {
        let a5 = plain(*a0, *a1, *a2, *a3, *a4, *a5).unwrap();
        [a5]
    };
    check("mass_flow", x, u, f, [(output.value, output.std_dev)]);
    let [a0, a1, a2, a3, a4, a5] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5).unwrap();
    let expected = {
        let a5 = plain(
            a0.value(),
            a1.value(),
            a2.value(),
            a3.value(),
            a4.value(),
            a5.value(),
        )
        .unwrap();
        [a5]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn throat_area_for_mass_flow_u_agrees_with_monte_carlo() {
    use fluid::nozzle::throat_area_for_mass_flow as plain;
    use fluid::uncertain_rest::throat_area_for_mass_flow_u as measured;
    let x = [2.3, 1_000_000.0, 300.0, 1.4, 287.05];
    let u = [0.0023, 1000.0, 0.3, 0.0014, 0.287_05];
    let [a0, a1, a2, a3, a4] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4).unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        let a4 = plain(*a0, *a1, *a2, *a3, *a4).unwrap();
        [a4]
    };
    check(
        "throat_area_for_mass_flow",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2, a3, a4] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4).unwrap();
    let expected = {
        let a4 = plain(a0.value(), a1.value(), a2.value(), a3.value(), a4.value()).unwrap();
        [a4]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn critical_pressure_ratio_u_agrees_with_monte_carlo() {
    use fluid::nozzle::critical_pressure_ratio as plain;
    use fluid::uncertain_rest::critical_pressure_ratio_u as measured;
    let x = [1.4];
    let u = [0.0014];
    let [a0] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0).unwrap();
    let f = |[a0]: &[f64; 1]| {
        let r = plain(*a0).unwrap();
        [r]
    };
    check(
        "critical_pressure_ratio",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0).unwrap();
    let expected = {
        let r = plain(a0.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn nozzle_pressure_ratios_u_agrees_with_monte_carlo() {
    use fluid::nozzle::nozzle_pressure_ratios as plain;
    use fluid::uncertain_rest::nozzle_pressure_ratios_u as measured;
    let x = [2.0, 1.4];
    let u = [0.002, 0.0014];
    let [a0, a1] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = plain(*a0, *a1).unwrap();
        [r.0, r.1, r.2]
    };
    check(
        "nozzle_pressure_ratios",
        x,
        u,
        f,
        output.map(|r| (r.value, r.std_dev)),
    );
    let [a0, a1] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value()).unwrap();
        [r.0, r.1, r.2]
    };
    for (got, expected) in output.into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn nozzle_shock_location_u_agrees_with_monte_carlo() {
    use fluid::nozzle::nozzle_shock_location as plain;
    use fluid::uncertain_rest::nozzle_shock_location_u as measured;
    let x = [2.0, 0.7, 1.4];
    let u = [0.002, 0.0007, 0.0014];
    let [a0, a1, a2] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let r = plain(*a0, *a1, *a2).unwrap();
        [r.0, r.1, r.2, r.3]
    };
    check(
        "nozzle_shock_location",
        x,
        u,
        f,
        output.map(|r| (r.value, r.std_dev)),
    );
    let [a0, a1, a2] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value(), a2.value()).unwrap();
        [r.0, r.1, r.2, r.3]
    };
    for (got, expected) in output.into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn thrust_coefficient_u_agrees_with_monte_carlo() {
    use fluid::nozzle::thrust_coefficient as plain;
    use fluid::uncertain_rest::thrust_coefficient_u as measured;
    let x = [2.0, 0.1, 1.4];
    let u = [0.002, 0.0001, 0.0014];
    let [a0, a1, a2] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let r = plain(*a0, *a1, *a2).unwrap();
        [r]
    };
    check(
        "thrust_coefficient",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value(), a2.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn characteristic_velocity_u_agrees_with_monte_carlo() {
    use fluid::nozzle::characteristic_velocity as plain;
    use fluid::uncertain_rest::characteristic_velocity_u as measured;
    let x = [3000.0, 1.2, 400.0];
    let u = [3.0, 0.0012, 0.4];
    let [a0, a1, a2] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let a2 = plain(*a0, *a1, *a2).unwrap();
        [a2]
    };
    check(
        "characteristic_velocity",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2).unwrap();
    let expected = {
        let a2 = plain(a0.value(), a1.value(), a2.value()).unwrap();
        [a2]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn specific_impulse_u_agrees_with_monte_carlo() {
    use fluid::nozzle::specific_impulse as plain;
    use fluid::uncertain_rest::specific_impulse_u as measured;
    let x = [1.5, 1500.0];
    let u = [0.0015, 1.5];
    let [a0, a1] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = plain(*a0, *a1).unwrap();
        [r]
    };
    check(
        "specific_impulse",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn isothermal_choke_pressure_ratio_u_agrees_with_monte_carlo() {
    use fluid::pipe_flow::isothermal_choke_pressure_ratio as plain;
    use fluid::uncertain_rest::isothermal_choke_pressure_ratio_u as measured;
    let x = [2.0];
    let u = [0.002];
    let [a0] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0).unwrap();
    let f = |[a0]: &[f64; 1]| {
        let r = plain(*a0).unwrap();
        [r]
    };
    check(
        "isothermal_choke_pressure_ratio",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0).unwrap();
    let expected = {
        let r = plain(a0.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn isothermal_outlet_pressure_u_agrees_with_monte_carlo() {
    use fluid::pipe_flow::isothermal_outlet_pressure as plain;
    use fluid::uncertain_rest::isothermal_outlet_pressure_u as measured;
    let x = [500_000.0, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05];
    let u = [500.0, 0.117_12, 0.3, 0.287_05, 0.000_02, 0.1, 0.000_05];
    let [a0, a1, a2, a3, a4, a5, a6] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5, a6).unwrap();
    let f = |[a0, a1, a2, a3, a4, a5, a6]: &[f64; 7]| {
        let r = plain(*a0, *a1, *a2, *a3, *a4, *a5, *a6).unwrap();
        [r]
    };
    check(
        "isothermal_outlet_pressure",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2, a3, a4, a5, a6] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5, a6).unwrap();
    let expected = {
        let r = plain(
            a0.value(),
            a1.value(),
            a2.value(),
            a3.value(),
            a4.value(),
            a5.value(),
            a6.value(),
        )
        .unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn isothermal_inlet_pressure_u_agrees_with_monte_carlo() {
    use fluid::pipe_flow::isothermal_inlet_pressure as plain;
    use fluid::uncertain_rest::isothermal_inlet_pressure_u as measured;
    let x = [450_000.0, 117.12, 300.0, 287.05, 0.02, 100.0, 0.05];
    let u = [450.0, 0.117_12, 0.3, 0.287_05, 0.000_02, 0.1, 0.000_05];
    let [a0, a1, a2, a3, a4, a5, a6] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5, a6).unwrap();
    let f = |[a0, a1, a2, a3, a4, a5, a6]: &[f64; 7]| {
        let r = plain(*a0, *a1, *a2, *a3, *a4, *a5, *a6).unwrap();
        [r]
    };
    check(
        "isothermal_inlet_pressure",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2, a3, a4, a5, a6] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5, a6).unwrap();
    let expected = {
        let r = plain(
            a0.value(),
            a1.value(),
            a2.value(),
            a3.value(),
            a4.value(),
            a5.value(),
            a6.value(),
        )
        .unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn volumetric_flow_at_reference_u_agrees_with_monte_carlo() {
    use fluid::pipe_flow::volumetric_flow_at_reference as plain;
    use fluid::uncertain_rest::volumetric_flow_at_reference_u as measured;
    let x = [1.0, 287.05, 101_325.0, 273.15];
    let u = [0.001, 0.287_05, 101.325, 0.273_15];
    let [a0, a1, a2, a3] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3).unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        let r = plain(*a0, *a1, *a2, *a3).unwrap();
        [r]
    };
    check(
        "volumetric_flow_at_reference",
        x,
        u,
        f,
        [(output.value, output.std_dev)],
    );
    let [a0, a1, a2, a3] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3).unwrap();
    let expected = {
        let r = plain(a0.value(), a1.value(), a2.value(), a3.value()).unwrap();
        [r]
    };
    for (got, expected) in [output].into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn isothermal_mass_flux_u_agrees_with_monte_carlo() {
    use fluid::pipe_flow::isothermal_mass_flux as plain;
    use fluid::uncertain_rest::isothermal_mass_flux_u as measured;
    let x = [500_000.0, 450_000.0, 300.0, 287.05, 0.02, 100.0, 0.05];
    let u = [500.0, 450.0, 0.3, 0.287_05, 0.000_02, 0.1, 0.000_05];
    let [a0, a1, a2, a3, a4, a5, a6] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5, a6).unwrap();
    let f = |[a0, a1, a2, a3, a4, a5, a6]: &[f64; 7]| {
        let r = plain(*a0, *a1, *a2, *a3, *a4, *a5, *a6).unwrap();
        [r.mass_flux, r.outlet_pressure]
    };
    check(
        "isothermal_mass_flux",
        x,
        u,
        f,
        output.map(|r| (r.value, r.std_dev)),
    );
    let [a0, a1, a2, a3, a4, a5, a6] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5, a6).unwrap();
    let expected = {
        let r = plain(
            a0.value(),
            a1.value(),
            a2.value(),
            a3.value(),
            a4.value(),
            a5.value(),
            a6.value(),
        )
        .unwrap();
        [r.mass_flux, r.outlet_pressure]
    };
    for (got, expected) in output.into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

#[test]
fn adiabatic_mass_flux_u_agrees_with_monte_carlo() {
    use fluid::pipe_flow::adiabatic_mass_flux as plain;
    use fluid::uncertain_rest::adiabatic_mass_flux_u as measured;
    let x = [1.4, 300_000.0, 300.0, 250_000.0, 287.05, 16.0];
    let u = [0.0014, 300.0, 0.3, 250.0, 0.287_05, 0.016];
    let [a0, a1, a2, a3, a4, a5] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5).unwrap();
    let f = |[a0, a1, a2, a3, a4, a5]: &[f64; 6]| {
        let r = plain(*a0, *a1, *a2, *a3, *a4, *a5).unwrap();
        [
            r.mass_flux,
            r.mach1,
            r.mach2,
            r.temperature2,
            r.outlet_pressure,
        ]
    };
    check(
        "adiabatic_mass_flux",
        x,
        u,
        f,
        output.map(|r| (r.value, r.std_dev)),
    );
    let [a0, a1, a2, a3, a4, a5] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured(a0, a1, a2, a3, a4, a5).unwrap();
    let expected = {
        let r = plain(
            a0.value(),
            a1.value(),
            a2.value(),
            a3.value(),
            a4.value(),
            a5.value(),
        )
        .unwrap();
        [
            r.mass_flux,
            r.mach1,
            r.mach2,
            r.temperature2,
            r.outlet_pressure,
        ]
    };
    for (got, expected) in output.into_iter().zip(expected) {
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }
}

fn pipeline_input<T: Copy>(x: &[T; 12]) -> fluid::pipeline::PipelineInput<T> {
    let [
        sg,
        t_avg,
        length,
        diameter,
        p1,
        p2,
        z_avg,
        efficiency,
        viscosity,
        t_std,
        p_std,
        _,
    ] = *x;
    fluid::pipeline::PipelineInput {
        sg,
        t_avg,
        length,
        diameter,
        p1,
        p2,
        z_avg,
        efficiency,
        viscosity,
        t_std,
        p_std,
    }
}

#[test]
fn pipeline_inlet_pressure_u_agrees_with_monte_carlo() {
    use fluid::pipeline::PipelineFormula;
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = pipeline_input(&core::array::from_fn(|i| m(x[i], u[i])));
        let r =
            fluid::pipeline::pipeline_inlet_pressure_u(formula, &input, m(x[11], u[11])).unwrap();
        let f = |x: &[f64; 12]| {
            [
                fluid::pipeline::pipeline_inlet_pressure(formula, &pipeline_input(x), x[11])
                    .unwrap(),
            ]
        };
        check("pipeline_inlet_pressure", x, u, f, [(r.value, r.std_dev)]);
        let input32 = pipeline_input(&core::array::from_fn(|i| m32(x[i], u[i])));
        let plain32 = pipeline_input(&x.map(f32::from_f64));
        let r32 =
            fluid::pipeline::pipeline_inlet_pressure_u(formula, &input32, m32(2.0, 0.002)).unwrap();
        let expected =
            fluid::pipeline::pipeline_inlet_pressure(formula, &plain32, 2.0_f32).unwrap();
        assert_eq!(r32.value.to_bits(), expected.to_bits());
        assert!(r32.std_dev.is_finite() && r32.std_dev >= 0.0);
    }
}

#[test]
fn pipeline_outlet_pressure_u_agrees_with_monte_carlo() {
    use fluid::pipeline::PipelineFormula;
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = pipeline_input(&core::array::from_fn(|i| m(x[i], u[i])));
        let r =
            fluid::pipeline::pipeline_outlet_pressure_u(formula, &input, m(x[11], u[11])).unwrap();
        let f = |x: &[f64; 12]| {
            [
                fluid::pipeline::pipeline_outlet_pressure(formula, &pipeline_input(x), x[11])
                    .unwrap(),
            ]
        };
        check("pipeline_outlet_pressure", x, u, f, [(r.value, r.std_dev)]);
        let input32 = pipeline_input(&core::array::from_fn(|i| m32(x[i], u[i])));
        let plain32 = pipeline_input(&x.map(f32::from_f64));
        let r32 = fluid::pipeline::pipeline_outlet_pressure_u(formula, &input32, m32(2.0, 0.002))
            .unwrap();
        let expected =
            fluid::pipeline::pipeline_outlet_pressure(formula, &plain32, 2.0_f32).unwrap();
        assert_eq!(r32.value.to_bits(), expected.to_bits());
        assert!(r32.std_dev.is_finite() && r32.std_dev >= 0.0);
    }
}

#[test]
fn pipeline_length_u_agrees_with_monte_carlo() {
    use fluid::pipeline::PipelineFormula;
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = pipeline_input(&core::array::from_fn(|i| m(x[i], u[i])));
        let r = fluid::pipeline::pipeline_length_u(formula, &input, m(x[11], u[11])).unwrap();
        let f = |x: &[f64; 12]| {
            [fluid::pipeline::pipeline_length(formula, &pipeline_input(x), x[11]).unwrap()]
        };
        check("pipeline_length", x, u, f, [(r.value, r.std_dev)]);
        let input32 = pipeline_input(&core::array::from_fn(|i| m32(x[i], u[i])));
        let plain32 = pipeline_input(&x.map(f32::from_f64));
        let r32 = fluid::pipeline::pipeline_length_u(formula, &input32, m32(2.0, 0.002)).unwrap();
        let expected = fluid::pipeline::pipeline_length(formula, &plain32, 2.0_f32).unwrap();
        assert_eq!(r32.value.to_bits(), expected.to_bits());
        assert!(r32.std_dev.is_finite() && r32.std_dev >= 0.0);
    }
}

#[test]
fn pipeline_diameter_u_agrees_with_monte_carlo() {
    use fluid::pipeline::PipelineFormula;
    let x = [
        0.6, 300.0, 1000.0, 0.3, 500_000.0, 400_000.0, 0.9, 0.9, 0.000_01, 288.7, 101_325.0, 2.0,
    ];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth,
        PipelineFormula::PanhandleA,
        PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh,
        PipelineFormula::Oliphant,
        PipelineFormula::Fritzsche,
        PipelineFormula::Muller,
        PipelineFormula::Igt,
    ] {
        let input = pipeline_input(&core::array::from_fn(|i| m(x[i], u[i])));
        let r = fluid::pipeline::pipeline_diameter_u(formula, &input, m(x[11], u[11])).unwrap();
        let f = |x: &[f64; 12]| {
            [fluid::pipeline::pipeline_diameter(formula, &pipeline_input(x), x[11]).unwrap()]
        };
        check("pipeline_diameter", x, u, f, [(r.value, r.std_dev)]);
        let input32 = pipeline_input(&core::array::from_fn(|i| m32(x[i], u[i])));
        let plain32 = pipeline_input(&x.map(f32::from_f64));
        let r32 = fluid::pipeline::pipeline_diameter_u(formula, &input32, m32(2.0, 0.002)).unwrap();
        let expected = fluid::pipeline::pipeline_diameter(formula, &plain32, 2.0_f32).unwrap();
        assert_eq!(r32.value.to_bits(), expected.to_bits());
        assert!(r32.std_dev.is_finite() && r32.std_dev >= 0.0);
    }
}
