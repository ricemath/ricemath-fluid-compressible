//! Both-precision endpoint and inverse checks for the remaining local verification gaps.

use ricemath_fluid_compressible::compression;
use ricemath_fluid_compressible::nozzle::*;
use ricemath_fluid_compressible::pipeline::*;
use ricemath_fluid_compressible::uncertain::Measured;
use ricemath_fluid_compressible::*;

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
        let (a, b, c) = nozzle_pressure_ratios(T::ONE, k).unwrap();
        assert_eq!((a, b), (b, c));
        close(a, critical_pressure_ratio(k).unwrap());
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
            let mut all = [T::ZERO; 8];
            pipeline_flow_all(&input, &mut all).unwrap();
            for (value, named) in all.into_iter().zip(PIPELINE_FORMULAS) {
                assert_eq!(value, pipeline_flow(named, &input).unwrap());
            }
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
            let mut sd = PipelineStdDev::exact();
            sd.diameter = input.diameter / t(1000.0);
            let budget = pipeline_flow_budget(formula, &input, &sd).unwrap();
            assert_eq!(budget[3], T::ONE);
            for (index, share) in budget.into_iter().enumerate() {
                if index != 3 {
                    assert_eq!(share, T::ZERO);
                }
            }
            let mut longer = input;
            longer.length = input.length * T::TWO;
            assert!(pipeline_flow(formula, &longer).unwrap() < q);
            let mut wider = input;
            wider.diameter = input.diameter * T::TWO;
            assert!(pipeline_flow(formula, &wider).unwrap() > q);
        }
    }
}

fn uncertainty_values<T: Float>() {
    let v4 = [t::<T>(125_000.0), t(750_000.0), t(312.5), t(0.9375)];
    let plain = compression::isothermal_work_compression(v4[0], v4[1], v4[2], v4[3]).unwrap();
    let result =
        compression::isothermal_work_compression_propagate(v4, [T::ZERO; 4], None).unwrap();
    let measured = compression::isothermal_work_compression_u(v4, [T::ZERO; 4]).unwrap();
    assert_eq!((result.output.value, measured.value), (plain, plain));
    assert_eq!(
        (result.output.std_dev, measured.std_dev),
        (T::ZERO, T::ZERO)
    );
    let v6 = [
        t::<T>(312.5),
        t(1.375),
        t(125_000.0),
        t(750_000.0),
        t(0.9375),
        t(0.8125),
    ];
    let plain =
        compression::isentropic_work_compression(v6[0], v6[1], v6[2], v6[3], v6[4], v6[5]).unwrap();
    let result =
        compression::isentropic_work_compression_propagate(v6, [T::ZERO; 6], None).unwrap();
    let measured = compression::isentropic_work_compression_u(v6, [T::ZERO; 6]).unwrap();
    assert_eq!((result.output.value, measured.value), (plain, plain));
    assert_eq!(
        (result.output.std_dev, measured.std_dev),
        (T::ZERO, T::ZERO)
    );
    let g = t::<T>(1.375);
    for regime in [Regime::Subsonic, Regime::Supersonic] {
        let ratio = t::<T>(2.3125);
        let plain = isentropic_mach_from_area_ratio(g, ratio, regime).unwrap();
        let p = isentropic_mach_from_area_ratio_propagate([g, ratio], [T::ZERO; 2], None, regime)
            .unwrap();
        let u =
            isentropic_mach_from_area_ratio_u(Measured::exact(g), Measured::exact(ratio), regime)
                .unwrap();
        assert_eq!((p.output.value, u.value), (plain, plain));
        assert_eq!((p.output.std_dev, u.std_dev), (T::ZERO, T::ZERO));
    }
    for branch in [ShockBranch::Weak, ShockBranch::Strong] {
        let (m, th) = (t::<T>(3.125), t::<T>(0.1875));
        let plain = oblique_shock_wave_angle(g, m, th, branch).unwrap();
        let p = oblique_shock_wave_angle_propagate([g, m, th], [T::ZERO; 3], None, branch).unwrap();
        let u = oblique_shock_wave_angle_u(
            Measured::exact(g),
            Measured::exact(m),
            Measured::exact(th),
            branch,
        )
        .unwrap();
        assert_eq!((p.output.value, u.value), (plain, plain));
        assert_eq!((p.output.std_dev, u.std_dev), (T::ZERO, T::ZERO));
    }
}

#[test]
fn compression_area_wave_exact_uncertainty_f32() {
    uncertainty_values::<f32>();
}

#[test]
fn compression_area_wave_exact_uncertainty_f64() {
    uncertainty_values::<f64>();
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
