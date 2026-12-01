//! Writes the validation report: one JSON object per public function and each of `f64` and `f32`.
//!
//! Order: modules as declared in `src/lib.rs`, then functions as declared in each module,
//! `f64` before `f32`. Keys: `name`, `type`, `rows`, `error_rows`, `x_rows`, `worst`.
//! `worst` uses the format `{:.3e}`.

#[expect(
    dead_code,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stderr,
    reason = "lint standard v1 baseline: refactory clears it"
)]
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

#[expect(
    clippy::format_push_string,
    reason = "lint standard v1 baseline: refactory clears it"
)]
fn push_entry(out: &mut String, name: &str, ty: &str, report: &common::Report) {
    let rows = report.rows;
    let error_rows = report.error_rows;
    let x_rows = report.x_rows;
    let worst = format!("{:.3e}", report.worst);
    out.push_str(&format!(
        "{{\"name\":\"{name}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{worst}}},\n"
    ));
}

macro_rules! replay_both {
    ($out:ident, $name:ident, |$branch:tt, $args:ident| $call:expr) => {{
        let name = stringify!($name);
        let report_f64 = common::replay::<f64, _>(name, |$branch, $args| $call);
        let report_f32 = common::replay::<f32, _>(name, |$branch, $args| $call);
        push_entry(&mut $out, name, "f64", &report_f64);
        push_entry(&mut $out, name, "f32", &report_f32);
    }};
}

macro_rules! two {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |_, a| $name(a[0], a[1]));
    };
}

macro_rules! three {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |_, a| $name(a[0], a[1], a[2]));
    };
}

macro_rules! one {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |_, a| $name(a[0]));
    };
}

macro_rules! regime {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |b, a| $name(a[0], a[1], common::regime(b)));
    };
}

macro_rules! wave {
    ($out:ident, $name:ident) => {
        replay_both!($out, $name, |b, a| $name(
            a[0],
            a[1],
            a[2],
            common::shock_branch(b)
        ));
    };
}

#[expect(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stderr,
    reason = "lint standard v1 baseline: refactory clears it"
)]
fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: validation_report <output.json>");
        std::process::exit(2);
    });
    let mut body = String::new();

    // Module order of src/lib.rs, then the order of the functions in each module.
    two!(body, fanno_temperature_ratio);
    two!(body, fanno_pressure_ratio);
    two!(body, fanno_density_ratio);
    two!(body, fanno_velocity_ratio);
    two!(body, fanno_total_pressure_ratio);
    two!(body, fanno_friction_parameter);
    regime!(body, fanno_mach_from_friction_parameter);
    regime!(body, fanno_mach_from_total_pressure_ratio);
    two!(body, fanno_mach_from_temperature_ratio);
    two!(body, fanno_mach_from_pressure_ratio);

    two!(body, isentropic_temperature_ratio);
    two!(body, isentropic_pressure_ratio);
    two!(body, isentropic_density_ratio);
    two!(body, isentropic_area_ratio);
    two!(body, isentropic_mach_from_temperature_ratio);
    two!(body, isentropic_mach_from_pressure_ratio);
    two!(body, isentropic_mach_from_density_ratio);
    regime!(body, isentropic_mach_from_area_ratio);

    two!(body, normal_shock_mach);
    two!(body, normal_shock_pressure_ratio);
    two!(body, normal_shock_density_ratio);
    two!(body, normal_shock_temperature_ratio);
    two!(body, normal_shock_total_pressure_ratio);
    two!(body, normal_shock_pitot_ratio);
    two!(body, normal_shock_mach_from_pressure_ratio);
    two!(body, normal_shock_mach_from_density_ratio);
    two!(body, normal_shock_mach_from_temperature_ratio);
    two!(body, normal_shock_mach_from_downstream_mach);
    two!(body, normal_shock_mach_from_total_pressure_ratio);

    three!(body, oblique_shock_deflection);
    three!(body, oblique_shock_downstream_mach);
    two!(body, oblique_shock_max_deflection);
    two!(body, oblique_shock_max_deflection_wave_angle);
    two!(body, oblique_shock_sonic_wave_angle);
    two!(body, oblique_shock_sonic_deflection);
    wave!(body, oblique_shock_wave_angle);

    two!(body, prandtl_meyer_angle);
    one!(body, prandtl_meyer_max_angle);
    two!(body, prandtl_meyer_mach);
    three!(body, expansion_fan_mach);
    one!(body, mach_angle);

    two!(body, rayleigh_pressure_ratio);
    two!(body, rayleigh_temperature_ratio);
    two!(body, rayleigh_density_ratio);
    two!(body, rayleigh_velocity_ratio);
    two!(body, rayleigh_total_temperature_ratio);
    two!(body, rayleigh_total_pressure_ratio);
    regime!(body, rayleigh_mach_from_total_temperature_ratio);
    regime!(body, rayleigh_mach_from_total_pressure_ratio);
    two!(body, rayleigh_mach_from_pressure_ratio);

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
