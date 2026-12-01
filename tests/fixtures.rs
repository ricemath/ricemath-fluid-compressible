//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use common::{Table, num, opt};
use ricemath_fluid_compressible::Float;

const PLAN: [&str; 50] = [
    "expansion_fan_mach",
    "fanno_density_ratio",
    "fanno_friction_parameter",
    "fanno_mach_from_friction_parameter",
    "fanno_mach_from_pressure_ratio",
    "fanno_mach_from_temperature_ratio",
    "fanno_mach_from_total_pressure_ratio",
    "fanno_pressure_ratio",
    "fanno_temperature_ratio",
    "fanno_total_pressure_ratio",
    "fanno_velocity_ratio",
    "isentropic_area_ratio",
    "isentropic_density_ratio",
    "isentropic_mach_from_area_ratio",
    "isentropic_mach_from_density_ratio",
    "isentropic_mach_from_pressure_ratio",
    "isentropic_mach_from_temperature_ratio",
    "isentropic_pressure_ratio",
    "isentropic_temperature_ratio",
    "mach_angle",
    "normal_shock_density_ratio",
    "normal_shock_mach",
    "normal_shock_mach_from_density_ratio",
    "normal_shock_mach_from_downstream_mach",
    "normal_shock_mach_from_pressure_ratio",
    "normal_shock_mach_from_temperature_ratio",
    "normal_shock_mach_from_total_pressure_ratio",
    "normal_shock_pitot_ratio",
    "normal_shock_pressure_ratio",
    "normal_shock_temperature_ratio",
    "normal_shock_total_pressure_ratio",
    "oblique_shock_deflection",
    "oblique_shock_downstream_mach",
    "oblique_shock_max_deflection",
    "oblique_shock_max_deflection_wave_angle",
    "oblique_shock_sonic_deflection",
    "oblique_shock_sonic_wave_angle",
    "oblique_shock_wave_angle",
    "prandtl_meyer_angle",
    "prandtl_meyer_mach",
    "prandtl_meyer_max_angle",
    "rayleigh_density_ratio",
    "rayleigh_mach_from_pressure_ratio",
    "rayleigh_mach_from_total_pressure_ratio",
    "rayleigh_mach_from_total_temperature_ratio",
    "rayleigh_pressure_ratio",
    "rayleigh_temperature_ratio",
    "rayleigh_total_pressure_ratio",
    "rayleigh_total_temperature_ratio",
    "rayleigh_velocity_ratio",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows in both files: gamma near 1 and gamma 5/3,
/// Mach just below and above 1, a very large Mach number, and the oblique shock near its
/// maximum deflection on both branches.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (f, g, b, a1, a2, o) = (
            t.col("function"),
            t.col("gamma"),
            t.col("branch"),
            t.col("a1"),
            t.col("a2"),
            t.col("o"),
        );
        let has = |function: &str, gamma: f64, a: f64| {
            t.rows.iter().any(|r| {
                r[f] == function
                    && r[o] != "-"
                    && opt(&r[g]).is_some_and(|v| (v - gamma).abs() <= 1e-7 * gamma)
                    && opt(&r[a1]).is_some_and(|v| (v - a).abs() <= 1e-9 * a.max(1.0))
            })
        };
        let near_one = 1.0 + 1.0 / 1_048_576.0;
        for function in ["isentropic_pressure_ratio", "isentropic_density_ratio"] {
            assert!(has(function, near_one, 0.5), "{}: {function}", t.name);
        }
        for function in [
            "fanno_friction_parameter",
            "prandtl_meyer_angle",
            "oblique_shock_max_deflection",
            "normal_shock_total_pressure_ratio",
        ] {
            assert!(has(function, 1.4, near_one), "{}: {function}", t.name);
            assert!(has(function, 5.0 / 3.0, 2.0), "{}: {function}", t.name);
        }
        assert!(has(
            "fanno_friction_parameter",
            1.4,
            1.0 - 1.0 / 1_048_576.0
        ));
        assert!(has("isentropic_temperature_ratio", 1.4, 1e8));
        for branch in ["weak", "strong"] {
            let near_max = t.rows.iter().filter(|r| {
                r[f] == "oblique_shock_wave_angle"
                    && r[b] == branch
                    && r[o] != "-"
                    && opt(&r[a2]).is_some_and(|v| v > 0.0)
            });
            assert!(near_max.count() > 250, "{}: {branch}", t.name);
        }
    }
}
