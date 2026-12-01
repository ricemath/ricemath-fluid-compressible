//! Writes the validation report: one JSON object per public function and each of `f64` and `f32`.
//!
//! Order: modules as declared in `src/lib.rs`, then functions as declared in each module,
//! `f64` before `f32`. Keys: `name`, `type`, `rows`, `error_rows`, `x_rows`, `worst`.
//! `worst` uses the format `{:.3e}`.

#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_fluid_compressible::{
    expansion_fan_mach, fanno_density_ratio, fanno_friction_parameter,
    fanno_mach_from_friction_parameter, fanno_mach_from_pressure_ratio,
    fanno_mach_from_temperature_ratio, fanno_mach_from_total_pressure_ratio, fanno_pressure_ratio,
    fanno_temperature_ratio, fanno_total_pressure_ratio, fanno_velocity_ratio,
    isentropic_area_ratio, isentropic_density_ratio, isentropic_mach_from_area_ratio,
    isentropic_mach_from_density_ratio, isentropic_mach_from_pressure_ratio,
    isentropic_mach_from_temperature_ratio, isentropic_pressure_ratio,
    isentropic_temperature_ratio, mach_angle, normal_shock_density_ratio, normal_shock_mach,
    normal_shock_mach_from_density_ratio, normal_shock_mach_from_downstream_mach,
    normal_shock_mach_from_pressure_ratio, normal_shock_mach_from_temperature_ratio,
    normal_shock_mach_from_total_pressure_ratio, normal_shock_pitot_ratio,
    normal_shock_pressure_ratio, normal_shock_temperature_ratio, normal_shock_total_pressure_ratio,
    oblique_shock_deflection, oblique_shock_downstream_mach, oblique_shock_max_deflection,
    oblique_shock_max_deflection_wave_angle, oblique_shock_sonic_deflection,
    oblique_shock_sonic_wave_angle, oblique_shock_wave_angle, prandtl_meyer_angle,
    prandtl_meyer_mach, prandtl_meyer_max_angle, rayleigh_density_ratio,
    rayleigh_mach_from_pressure_ratio, rayleigh_mach_from_total_pressure_ratio,
    rayleigh_mach_from_total_temperature_ratio, rayleigh_pressure_ratio,
    rayleigh_temperature_ratio, rayleigh_total_pressure_ratio, rayleigh_total_temperature_ratio,
    rayleigh_velocity_ratio,
};

fn push_entry(out: &mut String, name: &str, ty: &str, report: &common::Report) {
    out.push_str(&format!(
        "{{\"name\":\"{name}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}},\n",
        report.rows, report.error_rows, report.x_rows, report.worst
    ));
}

macro_rules! replay_both {
    ($out:ident, $name:literal, |$branch:tt, $args:ident| $call:expr) => {{
        let report_f64 = common::replay::<f64, _>($name, |$branch, $args| $call);
        let report_f32 = common::replay::<f32, _>($name, |$branch, $args| $call);
        push_entry(&mut $out, $name, "f64", &report_f64);
        push_entry(&mut $out, $name, "f32", &report_f32);
    }};
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: validation_report <output.json>");
        std::process::exit(2);
    });
    let mut body = String::new();

    // fanno, then fanno_inverse: module order of src/lib.rs, function order of each file.
    replay_both!(body, "fanno_temperature_ratio", |_, a| {
        fanno_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "fanno_pressure_ratio", |_, a| fanno_pressure_ratio(
        a[0], a[1]
    ));
    replay_both!(body, "fanno_density_ratio", |_, a| fanno_density_ratio(
        a[0], a[1]
    ));
    replay_both!(body, "fanno_velocity_ratio", |_, a| fanno_velocity_ratio(
        a[0], a[1]
    ));
    replay_both!(body, "fanno_total_pressure_ratio", |_, a| {
        fanno_total_pressure_ratio(a[0], a[1])
    });
    replay_both!(body, "fanno_friction_parameter", |_, a| {
        fanno_friction_parameter(a[0], a[1])
    });
    replay_both!(body, "fanno_mach_from_friction_parameter", |b, a| {
        fanno_mach_from_friction_parameter(a[0], a[1], common::regime(b))
    });
    replay_both!(body, "fanno_mach_from_total_pressure_ratio", |b, a| {
        fanno_mach_from_total_pressure_ratio(a[0], a[1], common::regime(b))
    });
    replay_both!(body, "fanno_mach_from_temperature_ratio", |_, a| {
        fanno_mach_from_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "fanno_mach_from_pressure_ratio", |_, a| {
        fanno_mach_from_pressure_ratio(a[0], a[1])
    });

    replay_both!(body, "isentropic_temperature_ratio", |_, a| {
        isentropic_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "isentropic_pressure_ratio", |_, a| {
        isentropic_pressure_ratio(a[0], a[1])
    });
    replay_both!(body, "isentropic_density_ratio", |_, a| {
        isentropic_density_ratio(a[0], a[1])
    });
    replay_both!(body, "isentropic_area_ratio", |_, a| isentropic_area_ratio(
        a[0], a[1]
    ));
    replay_both!(body, "isentropic_mach_from_temperature_ratio", |_, a| {
        isentropic_mach_from_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "isentropic_mach_from_pressure_ratio", |_, a| {
        isentropic_mach_from_pressure_ratio(a[0], a[1])
    });
    replay_both!(body, "isentropic_mach_from_density_ratio", |_, a| {
        isentropic_mach_from_density_ratio(a[0], a[1])
    });
    replay_both!(body, "isentropic_mach_from_area_ratio", |b, a| {
        isentropic_mach_from_area_ratio(a[0], a[1], common::regime(b))
    });

    replay_both!(body, "normal_shock_mach", |_, a| normal_shock_mach(
        a[0], a[1]
    ));
    replay_both!(body, "normal_shock_pressure_ratio", |_, a| {
        normal_shock_pressure_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_density_ratio", |_, a| {
        normal_shock_density_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_temperature_ratio", |_, a| {
        normal_shock_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_total_pressure_ratio", |_, a| {
        normal_shock_total_pressure_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_pitot_ratio", |_, a| {
        normal_shock_pitot_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_mach_from_pressure_ratio", |_, a| {
        normal_shock_mach_from_pressure_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_mach_from_density_ratio", |_, a| {
        normal_shock_mach_from_density_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_mach_from_temperature_ratio", |_, a| {
        normal_shock_mach_from_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "normal_shock_mach_from_downstream_mach", |_, a| {
        normal_shock_mach_from_downstream_mach(a[0], a[1])
    });
    replay_both!(
        body,
        "normal_shock_mach_from_total_pressure_ratio",
        |_, a| normal_shock_mach_from_total_pressure_ratio(a[0], a[1])
    );

    replay_both!(body, "oblique_shock_deflection", |_, a| {
        oblique_shock_deflection(a[0], a[1], a[2])
    });
    replay_both!(body, "oblique_shock_downstream_mach", |_, a| {
        oblique_shock_downstream_mach(a[0], a[1], a[2])
    });
    replay_both!(body, "oblique_shock_max_deflection", |_, a| {
        oblique_shock_max_deflection(a[0], a[1])
    });
    replay_both!(body, "oblique_shock_max_deflection_wave_angle", |_, a| {
        oblique_shock_max_deflection_wave_angle(a[0], a[1])
    });
    replay_both!(body, "oblique_shock_sonic_wave_angle", |_, a| {
        oblique_shock_sonic_wave_angle(a[0], a[1])
    });
    replay_both!(body, "oblique_shock_sonic_deflection", |_, a| {
        oblique_shock_sonic_deflection(a[0], a[1])
    });
    replay_both!(body, "oblique_shock_wave_angle", |b, a| {
        oblique_shock_wave_angle(a[0], a[1], a[2], common::shock_branch(b))
    });

    replay_both!(body, "prandtl_meyer_angle", |_, a| prandtl_meyer_angle(
        a[0], a[1]
    ));
    replay_both!(body, "prandtl_meyer_max_angle", |_, a| {
        prandtl_meyer_max_angle(a[0])
    });
    replay_both!(body, "prandtl_meyer_mach", |_, a| prandtl_meyer_mach(
        a[0], a[1]
    ));
    replay_both!(body, "expansion_fan_mach", |_, a| expansion_fan_mach(
        a[0], a[1], a[2]
    ));
    replay_both!(body, "mach_angle", |_, a| mach_angle(a[0]));

    replay_both!(body, "rayleigh_pressure_ratio", |_, a| {
        rayleigh_pressure_ratio(a[0], a[1])
    });
    replay_both!(body, "rayleigh_temperature_ratio", |_, a| {
        rayleigh_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "rayleigh_density_ratio", |_, a| {
        rayleigh_density_ratio(a[0], a[1])
    });
    replay_both!(body, "rayleigh_velocity_ratio", |_, a| {
        rayleigh_velocity_ratio(a[0], a[1])
    });
    replay_both!(body, "rayleigh_total_temperature_ratio", |_, a| {
        rayleigh_total_temperature_ratio(a[0], a[1])
    });
    replay_both!(body, "rayleigh_total_pressure_ratio", |_, a| {
        rayleigh_total_pressure_ratio(a[0], a[1])
    });
    replay_both!(
        body,
        "rayleigh_mach_from_total_temperature_ratio",
        |b, a| { rayleigh_mach_from_total_temperature_ratio(a[0], a[1], common::regime(b)) }
    );
    replay_both!(body, "rayleigh_mach_from_total_pressure_ratio", |b, a| {
        rayleigh_mach_from_total_pressure_ratio(a[0], a[1], common::regime(b))
    });
    replay_both!(body, "rayleigh_mach_from_pressure_ratio", |_, a| {
        rayleigh_mach_from_pressure_ratio(a[0], a[1])
    });

    assert!(body.ends_with(",\n"), "report body");
    body.truncate(body.len() - 2);
    body.push('\n');
    let mut text = String::from("[\n");
    text.push_str(&body);
    text.push_str("]\n");
    let entries = text.lines().filter(|line| line.starts_with('{')).count();
    assert_eq!(
        entries, 100,
        "one entry for each of 50 functions and f64, f32"
    );
    std::fs::write(&path, text).unwrap_or_else(|err| panic!("write {path}: {err}"));
}
