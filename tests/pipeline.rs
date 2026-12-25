//! Gas-pipeline formulas against the values of `tools/oracle/gen_pipeline.py` (mpmath).

use ricemath_fluid_compressible::Error;
use ricemath_fluid_compressible::pipeline::{
    PIPELINE_FORMULAS, PipelineFormula, PipelineInput, PipelineStdDev, pipeline_diameter,
    pipeline_flow, pipeline_flow_all, pipeline_flow_budget, pipeline_flow_propagate,
    pipeline_flow_u, pipeline_inlet_pressure, pipeline_length, pipeline_outlet_pressure,
};

#[rustfmt::skip] // generated file
#[path = "pipeline/refs.rs"]
mod refs;

#[track_caller]
fn close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

type Edit = fn(&mut PipelineInput<f64>);

fn page_input() -> PipelineInput<f64> {
    PipelineInput::new(0.693, 277.15, 160_000.0, 0.340, 9.0e6, 2.0e6)
}

fn invalid(r: Result<impl core::fmt::Debug, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("want InvalidInput {name}, got {other:?}"),
    }
}

fn formula_of(x: f64) -> PipelineFormula {
    let k = (0_u8..8).find(|&k| (f64::from(k) - x).abs() < 0.5).unwrap();
    PIPELINE_FORMULAS[usize::from(k)]
}

fn case(row: &[f64; 11]) -> (PipelineFormula, PipelineInput<f64>, f64) {
    let f = formula_of(row[0]);
    let mut i = PipelineInput::new(row[1], row[2], row[3], row[4], row[5], row[6]);
    i.z_avg = row[7];
    i.efficiency = row[8];
    i.viscosity = row[9];
    (f, i, row[10])
}

#[test]
fn page_example_matches_rounded_constants_and_page() {
    for row in refs::PAGE {
        let f = formula_of(row[0]);
        let mut i = page_input();
        i.efficiency = row[1];
        let q = pipeline_flow(f, &i).unwrap();
        close(q, row[3], 1e-12);
        close(q, row[2], 1e-5);
    }
}

#[test]
fn flow_all_is_in_enum_order() {
    let mut out = [0.0; 8];
    pipeline_flow_all(&page_input(), &mut out).unwrap();
    for (q, f) in out.iter().zip(PIPELINE_FORMULAS) {
        assert_eq!(*q, pipeline_flow(f, &page_input()).unwrap());
    }
    let mut bad = page_input();
    bad.p2 = bad.p1;
    let mut keep = [7.0; 8];
    invalid(pipeline_flow_all(&bad, &mut keep), "p2");
    assert_eq!(keep, [7.0; 8]);
}

#[test]
fn sixty_cases_and_inverses() {
    assert_eq!(refs::CASES.len(), 60);
    for row in refs::CASES {
        let (f, i, q) = case(row);
        close(pipeline_flow(f, &i).unwrap(), q, 1e-12);
        close(pipeline_inlet_pressure(f, &i, q).unwrap(), i.p1, 1e-10);
        close(pipeline_outlet_pressure(f, &i, q).unwrap(), i.p2, 1e-10);
        close(pipeline_length(f, &i, q).unwrap(), i.length, 1e-10);
        close(pipeline_diameter(f, &i, q).unwrap(), i.diameter, 1e-10);
    }
}

#[test]
fn invalid_inputs() {
    let f = PipelineFormula::Weymouth;
    let ok = page_input();
    let set: [(&str, Edit); 10] = [
        ("sg", |i| i.sg = 0.0),
        ("t_avg", |i| i.t_avg = -1.0),
        ("length", |i| i.length = 0.0),
        ("diameter", |i| i.diameter = f64::NAN),
        ("p1", |i| i.p1 = -5.0),
        ("p2", |i| i.p2 = 0.0),
        ("z_avg", |i| i.z_avg = 0.0),
        ("efficiency", |i| i.efficiency = 0.0),
        ("t_std", |i| i.t_std = 0.0),
        ("p_std", |i| i.p_std = f64::INFINITY),
    ];
    for (name, mutate) in set {
        let mut i = ok;
        mutate(&mut i);
        invalid(pipeline_flow(f, &i), name);
    }
    let mut i = ok;
    i.viscosity = 0.0;
    invalid(pipeline_flow(PipelineFormula::Igt, &i), "viscosity");
    assert!(pipeline_flow(PipelineFormula::Weymouth, &i).is_ok());
    i = ok;
    i.p2 = i.p1;
    invalid(pipeline_flow(f, &i), "p2");
    i.p2 = 1.1 * i.p1;
    invalid(pipeline_flow(f, &i), "p2");
    invalid(pipeline_inlet_pressure(f, &ok, 0.0), "q");
    invalid(pipeline_length(f, &ok, -1.0), "q");
    // flow above the flow at zero outlet pressure
    assert!(matches!(
        pipeline_outlet_pressure(f, &ok, 1e9),
        Err(Error::NoValue { .. })
    ));
    // no diameter in range for Oliphant
    assert!(matches!(
        pipeline_diameter(PipelineFormula::Oliphant, &ok, 1e30),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn uncertainty_matches_finite_difference() {
    for f in PIPELINE_FORMULAS {
        let i = page_input();
        let sd = [
            0.01, 2.0, 100.0, 0.003, 1e5, 1e5, 0.02, 0.02, 1e-6, 0.5, 100.0,
        ];
        let p = pipeline_flow_propagate(f, &i, sd, None).unwrap();
        let q = pipeline_flow(f, &i).unwrap();
        assert_eq!(p.output.value, q);
        let xs = [
            i.sg,
            i.t_avg,
            i.length,
            i.diameter,
            i.p1,
            i.p2,
            i.z_avg,
            i.efficiency,
            i.viscosity,
            i.t_std,
            i.p_std,
        ];
        let mut var = 0.0;
        for k in 0..11 {
            let h = xs[k] * 1e-6;
            let set = |v: f64| {
                let mut j = i;
                match k {
                    0 => j.sg = v,
                    1 => j.t_avg = v,
                    2 => j.length = v,
                    3 => j.diameter = v,
                    4 => j.p1 = v,
                    5 => j.p2 = v,
                    6 => j.z_avg = v,
                    7 => j.efficiency = v,
                    8 => j.viscosity = v,
                    9 => j.t_std = v,
                    _ => j.p_std = v,
                }
                pipeline_flow(f, &j).unwrap()
            };
            let d = (set(xs[k] + h) - set(xs[k] - h)) / (2.0 * h);
            if d.abs() > 1e-300 {
                close(p.gradient[k], d, 1e-6);
            } else {
                assert!(p.gradient[k].abs() < 1e-12);
            }
            var += d * d * sd[k] * sd[k];
        }
        close(p.output.std_dev, var.sqrt(), 1e-6);
    }
}

#[test]
fn u_and_budget() {
    let i = page_input();
    let mut sd = PipelineStdDev::exact();
    sd.diameter = 0.0034;
    let r = pipeline_flow_u(PipelineFormula::Weymouth, &i, &sd).unwrap();
    close(r.std_dev / r.value, 2.667 * 0.01, 1e-12);
    let b = pipeline_flow_budget(PipelineFormula::Weymouth, &i, &sd).unwrap();
    close(b[3], 1.0, 1e-12);
    sd.efficiency = 0.0092;
    let b = pipeline_flow_budget(PipelineFormula::Weymouth, &i, &sd).unwrap();
    close(b.iter().sum::<f64>(), 1.0, 1e-12);
    let z = pipeline_flow_budget(PipelineFormula::Weymouth, &i, &PipelineStdDev::exact()).unwrap();
    assert_eq!(z, [0.0; 11]);
    sd.sg = -1.0;
    assert!(pipeline_flow_u(PipelineFormula::Weymouth, &i, &sd).is_err());
}

#[test]
fn f32_works() {
    let i = PipelineInput::new(0.693_f32, 277.15, 160_000.0, 0.34, 9.0e6, 2.0e6);
    let q = pipeline_flow(PipelineFormula::Weymouth, &i).unwrap();
    assert!((q / 34.867 - 1.0).abs() < 1e-3, "{q}");
}
