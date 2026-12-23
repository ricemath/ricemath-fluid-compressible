//! Given / When / Then tests of the uncertain forms of the isentropic ratios.

use ricemath_fluid_compressible::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_compressible::*;

type Plain = fn(f64, f64) -> Result<f64, Error>;
type Prop = fn(
    [f64; 2],
    [f64; 2],
    Option<&[[f64; 2]; 2]>,
) -> Result<uncertain::Propagated<f64, 2>, UncertainError>;

fn cases() -> [(&'static str, Plain, Prop); 10] {
    [
        (
            "temperature",
            isentropic_temperature_ratio::<f64>,
            isentropic_temperature_ratio_propagate::<f64>,
        ),
        (
            "pressure",
            isentropic_pressure_ratio::<f64>,
            isentropic_pressure_ratio_propagate::<f64>,
        ),
        (
            "density",
            isentropic_density_ratio::<f64>,
            isentropic_density_ratio_propagate::<f64>,
        ),
        (
            "area",
            isentropic_area_ratio::<f64>,
            isentropic_area_ratio_propagate::<f64>,
        ),
        (
            "fanno_temperature_ratio",
            fanno_temperature_ratio::<f64>,
            fanno_temperature_ratio_propagate::<f64>,
        ),
        (
            "fanno_pressure_ratio",
            fanno_pressure_ratio::<f64>,
            fanno_pressure_ratio_propagate::<f64>,
        ),
        (
            "fanno_density_ratio",
            fanno_density_ratio::<f64>,
            fanno_density_ratio_propagate::<f64>,
        ),
        (
            "fanno_velocity_ratio",
            fanno_velocity_ratio::<f64>,
            fanno_velocity_ratio_propagate::<f64>,
        ),
        (
            "fanno_total_pressure_ratio",
            fanno_total_pressure_ratio::<f64>,
            fanno_total_pressure_ratio_propagate::<f64>,
        ),
        (
            "fanno_friction_parameter",
            fanno_friction_parameter::<f64>,
            fanno_friction_parameter_propagate::<f64>,
        ),
    ]
}

const POINTS: [(f64, f64); 6] = [
    (1.4, 0.3),
    (1.4, 1.0),
    (1.4, 2.0),
    (1.1, 5.0),
    (5.0 / 3.0, 0.7),
    (1.2, 12.0),
];

// Given a test point, when the gradient is compared with a central difference of the plain call,
// then it agrees (the difference is only a cross-check; the mpmath replay is a separate row).
#[test]
fn gradient_matches_central_difference() {
    for (name, plain, prop) in cases() {
        for (g, m) in POINTS {
            let p = prop([g, m], [0.0, 0.0], None).unwrap();
            let h = 1e-6;
            let dg = (plain(g + h * g, m).unwrap() - plain(g - h * g, m).unwrap()) / (2.0 * h * g);
            let dm = (plain(g, m + h * m).unwrap() - plain(g, m - h * m).unwrap()) / (2.0 * h * m);
            for (a, b) in [(p.gradient[0], dg), (p.gradient[1], dm)] {
                let tol = 1e-6 * (a.abs().max(b.abs()) + 1e-3);
                assert!((a - b).abs() <= tol, "{name} g={g} m={m}: {a} vs {b}");
            }
        }
    }
}

// Given any point, when the _u function runs, then the value has the bits of the plain result,
// and exact inputs give std_dev 0.
#[test]
fn value_bits_and_exact_inputs() {
    for (_, plain, prop) in cases() {
        for (g, m) in POINTS {
            let p = prop([g, m], [0.0, 0.0], None).unwrap();
            assert_eq!(p.output.value.to_bits(), plain(g, m).unwrap().to_bits());
            assert_eq!(p.output.std_dev, 0.0);
            let q = prop([g, m], [0.01, 0.01], None).unwrap();
            assert_eq!(q.output.value.to_bits(), p.output.value.to_bits());
        }
    }
    let r =
        isentropic_pressure_ratio_u(Measured::exact(1.4_f32), Measured::exact(2.0_f32)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        isentropic_pressure_ratio(1.4_f32, 2.0_f32)
            .unwrap()
            .to_bits()
    );
}

// Given one uncertain input, when the std_dev is formed, then it is |g| u; with correlation
// +1 the two terms add, with -1 they subtract.
#[test]
fn variance_and_correlation() {
    let (g, m) = (1.4, 2.0);
    let p = isentropic_pressure_ratio_propagate([g, m], [0.0, 0.1], None).unwrap();
    assert!((p.output.std_dev - p.gradient[1].abs() * 0.1).abs() < 1e-14);
    let u = [0.01, 0.1];
    let plus = [[1.0, 1.0], [1.0, 1.0]];
    let minus = [[1.0, -1.0], [-1.0, 1.0]];
    let a = isentropic_pressure_ratio_propagate([g, m], u, Some(&plus)).unwrap();
    let b = isentropic_pressure_ratio_propagate([g, m], u, Some(&minus)).unwrap();
    let (t0, t1) = (p.gradient[0] * 0.01, p.gradient[1] * 0.1);
    let _ = t0;
    let g0 = a.gradient[0] * u[0];
    assert!((a.output.std_dev - (g0 + t1).abs()).abs() < 1e-12);
    assert!((b.output.std_dev - (g0 - t1).abs()).abs() < 1e-12);
}

// Given a bad matrix or std_dev, when called, then an error names the problem.
#[test]
fn errors() {
    let bad_sym = [[1.0, 0.5], [0.4, 1.0]];
    let bad_diag = [[2.0, 0.0], [0.0, 1.0]];
    let not_psd = [[1.0, 2.0], [2.0, 1.0]];
    for c in [bad_sym, bad_diag, not_psd] {
        assert!(matches!(
            isentropic_area_ratio_propagate([1.4, 2.0], [0.1, 0.1], Some(&c)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    assert!(matches!(
        isentropic_area_ratio_propagate([1.4, 2.0], [0.1, f64::NAN], None),
        Err(UncertainError::BadStdDev { input: "mach" })
    ));
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    assert!(matches!(
        isentropic_area_ratio_u(Measured::exact(1.4), Measured::exact(0.0)),
        Err(UncertainError::Plain(Error::InvalidInput {
            name: "mach",
            ..
        }))
    ));
    assert_eq!(
        UncertainError::BadStdDev { input: "mach" }.to_string(),
        "std_dev of input `mach` is negative, infinite or NaN"
    );
}

// Given a nominal point within 2 standard deviations of an input limit, when called, then the full
// result and a near_limit warning naming the input come back; far from the limit, no warning.
#[test]
fn near_limit_warning() {
    let r = isentropic_temperature_ratio_u(
        Measured::new(1.4, 0.2).unwrap(),
        Measured::new(2.0, 0.1).unwrap(),
    )
    .unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "gamma"));
    assert!(r.to_string().ends_with("(warning: near_limit: gamma)"));
    let r = isentropic_temperature_ratio_u(
        Measured::new(1.4, 0.01).unwrap(),
        Measured::new(0.1, 0.1).unwrap(),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "mach");
    let r = isentropic_area_ratio_u(
        Measured::new(1.4, 0.01).unwrap(),
        Measured::new(1.0, 0.1).unwrap(),
    )
    .unwrap();
    assert!(r.warning.is_none());
    assert!(r.std_dev.is_finite());
}
