//! SVERIF-2 checks: fresh oracle points (tests/sverif/generated/fresh_points.tsv, made by
//! tools/sverif/fresh_points.py) and edge, error and property tests of docs/sverif/dod.md.

mod common;

use common::{Table, args, num, opt, regime, shock_branch, within};
use ricemath_fluid_compressible::*;

fn field(row: &[String], index: usize) -> &str {
    row.get(index).map_or("", String::as_str)
}

type R<T> = Result<T, Error>;

fn call<T: Float>(name: &str, br: &str, a: &[T]) -> R<T> {
    let (r, s) = (|| regime(br), || shock_branch(br));
    let g = a[0];
    let x = *a.get(1).unwrap_or(&g);
    let y = *a.get(2).unwrap_or(&g);
    macro_rules! table {
        ($($n:literal => $e:expr,)*) => { match name { $($n => $e,)* _ => panic!("unknown function {name}") } };
    }
    table! {
        "isentropic_temperature_ratio" => isentropic_temperature_ratio(g, x),
        "isentropic_pressure_ratio" => isentropic_pressure_ratio(g, x),
        "isentropic_density_ratio" => isentropic_density_ratio(g, x),
        "isentropic_area_ratio" => isentropic_area_ratio(g, x),
        "isentropic_mach_from_temperature_ratio" => isentropic_mach_from_temperature_ratio(g, x),
        "isentropic_mach_from_pressure_ratio" => isentropic_mach_from_pressure_ratio(g, x),
        "isentropic_mach_from_density_ratio" => isentropic_mach_from_density_ratio(g, x),
        "isentropic_mach_from_area_ratio" => isentropic_mach_from_area_ratio(g, x, r()),
        "normal_shock_mach" => normal_shock_mach(g, x),
        "normal_shock_pressure_ratio" => normal_shock_pressure_ratio(g, x),
        "normal_shock_density_ratio" => normal_shock_density_ratio(g, x),
        "normal_shock_temperature_ratio" => normal_shock_temperature_ratio(g, x),
        "normal_shock_total_pressure_ratio" => normal_shock_total_pressure_ratio(g, x),
        "normal_shock_pitot_ratio" => normal_shock_pitot_ratio(g, x),
        "normal_shock_mach_from_pressure_ratio" => normal_shock_mach_from_pressure_ratio(g, x),
        "normal_shock_mach_from_density_ratio" => normal_shock_mach_from_density_ratio(g, x),
        "normal_shock_mach_from_temperature_ratio" => normal_shock_mach_from_temperature_ratio(g, x),
        "normal_shock_mach_from_downstream_mach" => normal_shock_mach_from_downstream_mach(g, x),
        "normal_shock_mach_from_total_pressure_ratio" => normal_shock_mach_from_total_pressure_ratio(g, x),
        "oblique_shock_deflection" => oblique_shock_deflection(g, x, y),
        "oblique_shock_downstream_mach" => oblique_shock_downstream_mach(g, x, y),
        "oblique_shock_max_deflection" => oblique_shock_max_deflection(g, x),
        "oblique_shock_max_deflection_wave_angle" => oblique_shock_max_deflection_wave_angle(g, x),
        "oblique_shock_sonic_wave_angle" => oblique_shock_sonic_wave_angle(g, x),
        "oblique_shock_sonic_deflection" => oblique_shock_sonic_deflection(g, x),
        "oblique_shock_wave_angle" => oblique_shock_wave_angle(g, x, y, s()),
        "prandtl_meyer_angle" => prandtl_meyer_angle(g, x),
        "prandtl_meyer_max_angle" => prandtl_meyer_max_angle(g),
        "prandtl_meyer_mach" => prandtl_meyer_mach(g, x),
        "expansion_fan_mach" => expansion_fan_mach(g, x, y),
        "mach_angle" => mach_angle(g),
        "fanno_temperature_ratio" => fanno_temperature_ratio(g, x),
        "fanno_pressure_ratio" => fanno_pressure_ratio(g, x),
        "fanno_density_ratio" => fanno_density_ratio(g, x),
        "fanno_velocity_ratio" => fanno_velocity_ratio(g, x),
        "fanno_total_pressure_ratio" => fanno_total_pressure_ratio(g, x),
        "fanno_friction_parameter" => fanno_friction_parameter(g, x),
        "fanno_mach_from_friction_parameter" => fanno_mach_from_friction_parameter(g, x, r()),
        "fanno_mach_from_total_pressure_ratio" => fanno_mach_from_total_pressure_ratio(g, x, r()),
        "fanno_mach_from_temperature_ratio" => fanno_mach_from_temperature_ratio(g, x),
        "fanno_mach_from_pressure_ratio" => fanno_mach_from_pressure_ratio(g, x),
        "rayleigh_pressure_ratio" => rayleigh_pressure_ratio(g, x),
        "rayleigh_temperature_ratio" => rayleigh_temperature_ratio(g, x),
        "rayleigh_density_ratio" => rayleigh_density_ratio(g, x),
        "rayleigh_velocity_ratio" => rayleigh_velocity_ratio(g, x),
        "rayleigh_total_temperature_ratio" => rayleigh_total_temperature_ratio(g, x),
        "rayleigh_total_pressure_ratio" => rayleigh_total_pressure_ratio(g, x),
        "rayleigh_mach_from_total_temperature_ratio" => rayleigh_mach_from_total_temperature_ratio(g, x, r()),
        "rayleigh_mach_from_total_pressure_ratio" => rayleigh_mach_from_total_pressure_ratio(g, x, r()),
        "rayleigh_mach_from_pressure_ratio" => rayleigh_mach_from_pressure_ratio(g, x),
    }
}

/// The largest k of a function in the fixture file of the type (the route rule of its rows).
fn k_of<T: Float>(fixture: &Table, name: &str) -> f64 {
    let (cf, ck) = (fixture.col("function"), fixture.col("k"));
    fixture
        .rows
        .iter()
        .filter(|r| field(r, cf) == name)
        .filter_map(|r| opt(field(r, ck)))
        .fold(0.0, f64::max)
}

/// Checks the fresh rows of `only` (all functions when empty); returns the failures and rows.
fn fresh<T: Float>(only: &[&str]) -> (Vec<String>, usize) {
    let fixture = Table::read::<T>();
    let t = Table::read_file("../sverif/generated/fresh_points.tsv");
    let (cf, cb, co, cx) = (t.col("function"), t.col("branch"), t.col("o"), t.col("x"));
    let cs = t.col(if T::MANTISSA_DIGITS == 53 {
        "scale_f64"
    } else {
        "scale_f32"
    });
    let (mut failures, mut n) = (Vec::new(), 0);
    for r in &t.rows {
        let name = field(r, cf);
        if !only.is_empty() && !only.contains(&name) {
            continue;
        }
        n += 1;
        let (o, scale) = (num(field(r, co)), num(field(r, cs)));
        let bound = k_of::<T>(&fixture, name) * T::EPSILON.to_f64() * scale;
        let at = format!("{name} {}", r.join(" "));
        let result = call::<T>(name, field(r, cb), &args::<T>(&t, r));
        if o.abs() > T::MAX.to_f64() {
            // D3.14: a finite oracle value above the type maximum must be NoValue.
            if !matches!(result, Err(Error::NoValue { .. })) {
                failures.push(format!(
                    "{at}: oracle {o:e} overflows the type, got {result:?}"
                ));
            }
            continue;
        }
        match result {
            Err(e) => failures.push(format!("{at}: expected {o:e}, got {e:?}")),
            Ok(y) => {
                let y = y.to_f64();
                if !within((y - o).abs(), bound) {
                    failures.push(format!(
                        "{at}: route O got {y:e} oracle {o:e} bound {bound:e}"
                    ));
                }
                if let Some(x) = opt(field(r, cx)) {
                    if !within((y - x).abs(), bound + (x - o).abs()) {
                        failures.push(format!("{at}: route X got {y:e} numpy {x:e}"));
                    }
                }
            }
        }
    }
    (failures, n)
}

#[test]
fn fresh_points_f64() {
    let (failures, n) = fresh::<f64>(&[]);
    assert!(n > 250, "only {n} fresh rows");
    common::finish("fresh_points.tsv f64", &failures);
}

#[test]
fn fresh_points_f32() {
    let (failures, n) = fresh::<f32>(&[]);
    assert!(n > 250, "only {n} fresh rows");
    common::finish("fresh_points.tsv f32", &failures);
}

fn invalid<T: core::fmt::Debug>(r: R<T>, want: &str) {
    assert!(
        matches!(&r, Err(Error::InvalidInput { name, .. }) if *name == want),
        "{r:?}"
    );
}

#[test]
fn invalid_inputs_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        invalid(isentropic_pressure_ratio(1.4, bad), "mach");
        invalid(normal_shock_mach(1.4, bad), "mach");
        invalid(fanno_friction_parameter(1.4, bad), "mach");
        invalid(rayleigh_total_pressure_ratio(1.4, bad), "mach");
        invalid(
            isentropic_mach_from_area_ratio(1.4, bad, Regime::Subsonic),
            "ratio",
        );
        invalid(prandtl_meyer_mach(1.4, bad), "nu");
        invalid(mach_angle(bad), "mach");
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0, 1.0] {
        invalid(isentropic_pressure_ratio(bad, 2.0), "gamma");
        invalid(prandtl_meyer_max_angle(bad), "gamma");
        invalid(rayleigh_mach_from_pressure_ratio(bad, 1.0), "gamma");
    }
    invalid(isentropic_pressure_ratio(1.0_f32, 2.0), "gamma");
}

#[test]
fn invalid_input_precedes_no_value_and_gamma_is_first() {
    invalid(
        isentropic_mach_from_temperature_ratio(f64::NAN, 0.5),
        "gamma",
    );
    invalid(
        isentropic_mach_from_temperature_ratio(1.4, f64::NAN),
        "ratio",
    );
    invalid(
        normal_shock_mach_from_pressure_ratio(1.0, f64::NAN),
        "gamma",
    );
    invalid(oblique_shock_deflection(f64::NAN, f64::NAN, 0.5), "gamma");
    invalid(expansion_fan_mach(1.4, f64::NAN, f64::NAN), "mach");
}

#[test]
fn no_value_and_special_values() {
    assert!(matches!(
        isentropic_mach_from_temperature_ratio(1.4, 0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        oblique_shock_wave_angle(1.4, 2.0, 1.0, ShockBranch::Weak),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        prandtl_meyer_mach(1.4, 10.0),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(isentropic_pressure_ratio(1.4, 0.0), Ok(1.0));
    assert_eq!(isentropic_area_ratio(1.4, 1.0), Ok(1.0));
    assert_eq!(fanno_friction_parameter(1.4, 1.0), Ok(0.0));
    assert_eq!(rayleigh_pressure_ratio(1.4, 1.0), Ok(1.0));
    assert_eq!(normal_shock_mach(1.4, 1.0), Ok(1.0));
    assert_eq!(prandtl_meyer_angle(1.4, 1.0), Ok(0.0));
    assert_eq!(mach_angle(1.0), Ok(core::f64::consts::FRAC_PI_2));
    assert_eq!(oblique_shock_max_deflection(1.4, 1.0), Ok(0.0));
    assert_eq!(
        oblique_shock_wave_angle(1.4, 2.0, 0.0, ShockBranch::Strong),
        Ok(core::f64::consts::FRAC_PI_2)
    );
    assert_eq!(
        isentropic_mach_from_area_ratio(1.4, 1.0, Regime::Subsonic),
        isentropic_mach_from_area_ratio(1.4, 1.0, Regime::Supersonic)
    );
}

#[test]
fn round_trips_and_gas_law() {
    for g in [1.2_f64, 1.35, 1.5] {
        for m in [0.3_f64, 0.8, 1.5, 4.0] {
            let p = isentropic_pressure_ratio(g, m).unwrap();
            let rho = isentropic_density_ratio(g, m).unwrap();
            let t = isentropic_temperature_ratio(g, m).unwrap();
            assert!(
                within((p - rho * t).abs(), 64.0 * f64::EPSILON * p),
                "gas law {g} {m}"
            );
            let back = isentropic_mach_from_pressure_ratio(g, p).unwrap();
            assert!(
                within((back - m).abs(), 1e-9 * m),
                "round trip {g} {m}: {back}"
            );
        }
        for m in [1.2_f64, 2.5, 6.0] {
            let p = normal_shock_pressure_ratio(g, m).unwrap();
            let back = normal_shock_mach_from_pressure_ratio(g, p).unwrap();
            assert!(
                within((back - m).abs(), 1e-9 * m),
                "shock round trip {g} {m}: {back}"
            );
            let m2 = normal_shock_mach(g, m).unwrap();
            assert!(m2 < 1.0);
        }
    }
}
