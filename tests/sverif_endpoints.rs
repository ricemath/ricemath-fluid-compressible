//! Both-precision endpoint and inverse checks for the remaining local verification gaps.

use ricemath_fluid_compressible::nozzle::*;
use ricemath_fluid_compressible::pipeline::*;
use ricemath_fluid_compressible::{Error, Float};

fn t<T: Float>(x: f64) -> T {
    T::from_f64(x)
}

#[track_caller]
fn close<T: Float>(got: T, want: T) {
    // Inverse solvers stop at a few epsilon in the independent variable; allow
    // 256 epsilon for conditioning and the forward/inverse rounding steps.
    assert!(
        (got - want).abs() <= t::<T>(256.0) * T::EPSILON * want.abs(),
        "got {got:?}, want {want:?}"
    );
}

fn nozzle_endpoints<T: Float>() {
    for k in [1.125, 1.375, 1.625] {
        let k = t::<T>(k);
        for ar in [1.25, 2.0, 4.0] {
            let ar = t::<T>(ar);
            let (r1, r2, r3) = nozzle_pressure_ratios(ar, k).unwrap();
            assert!(T::ONE > r1 && r1 > r2 && r2 > r3 && r3 > T::ZERO);
            let cases = [
                ((T::ONE + r1) * T::HALF, NozzleRegime::Subsonic),
                (r1, NozzleRegime::ShockInside),
                ((r1 + r2) * T::HALF, NozzleRegime::ShockInside),
                (r2, NozzleRegime::Overexpanded),
                ((r2 + r3) * T::HALF, NozzleRegime::Overexpanded),
                (r3, NozzleRegime::Design),
                (r3 * T::HALF, NozzleRegime::Underexpanded),
            ];
            for (pb, expected) in cases {
                assert_eq!(nozzle_regime(ar, pb, k).unwrap(), expected);
                if expected != NozzleRegime::ShockInside {
                    assert!(matches!(
                        nozzle_shock_location(ar, pb, k),
                        Err(Error::NoValue { .. })
                    ));
                }
            }
            let (ms, area, me, pt) = nozzle_shock_location(ar, (r1 + r2) * T::HALF, k).unwrap();
            assert!(ms > T::ONE && me > T::ZERO && me < T::ONE);
            assert!(area > T::ONE && area < ar && pt > T::ZERO && pt < T::ONE);
        }
        assert_eq!(
            nozzle_pressure_ratios(T::ONE, k).unwrap(),
            (
                critical_pressure_ratio(k).unwrap(),
                critical_pressure_ratio(k).unwrap(),
                critical_pressure_ratio(k).unwrap(),
            )
        );
        for bad in [T::ZERO, -T::ONE, T::NAN, t::<T>(f64::INFINITY)] {
            assert!(matches!(
                nozzle_regime(t(2.0), bad, k),
                Err(Error::InvalidInput {
                    name: "back_pressure_ratio",
                    ..
                })
            ));
        }
    }
}

fn pipeline_inverses<T: Float>() {
    for formula in PIPELINE_FORMULAS {
        for length in [1000.0, 160_000.0] {
            let input = PipelineInput::new(
                t::<T>(0.6875),
                t(287.5),
                t(length),
                t(0.375),
                t(8_000_000.0),
                t(2_000_000.0),
            );
            let q = pipeline_flow(formula, &input).unwrap();
            assert!(q > T::ZERO && q.is_finite());
            close(
                pipeline_inlet_pressure(formula, &input, q).unwrap(),
                input.p1,
            );
            close(
                pipeline_outlet_pressure(formula, &input, q).unwrap(),
                input.p2,
            );
            close(pipeline_length(formula, &input, q).unwrap(), input.length);
            close(
                pipeline_diameter(formula, &input, q).unwrap(),
                input.diameter,
            );
            let exact = pipeline_flow_u(formula, &input, &PipelineStdDev::exact()).unwrap();
            assert_eq!(exact.value, q);
            assert_eq!(exact.std_dev, T::ZERO);
            let propagated = pipeline_flow_propagate(formula, &input, [T::ZERO; 11], None).unwrap();
            assert_eq!(propagated.output.value, q);
            assert_eq!(propagated.output.std_dev, T::ZERO);
        }
    }
}

#[test]
fn nozzle_regime_endpoints_f32() {
    nozzle_endpoints::<f32>();
}

#[test]
fn nozzle_regime_endpoints_f64() {
    nozzle_endpoints::<f64>();
}

#[test]
fn pipeline_inverse_and_exact_uncertainty_f32() {
    pipeline_inverses::<f32>();
}

#[test]
fn pipeline_inverse_and_exact_uncertainty_f64() {
    pipeline_inverses::<f64>();
}
