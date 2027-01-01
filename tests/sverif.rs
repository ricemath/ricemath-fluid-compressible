//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and edge, error and property tests of `docs/sverif/dod.md`.

mod common;
#[path = "sverif/uncertain_states.rs"]
mod uncertain_states;

use common::{Table, args, num, opt, regime, shock_branch, within};
use ricemath_fluid_compressible::*;

fn field(row: &[String], index: usize) -> &str {
    row.get(index).map_or("", String::as_str)
}

type R<T> = Result<T, Error>;
/// A function at f32 and at f64 with its name (finding F3 test).
type Pair = (fn(f32, f32) -> R<f32>, fn(f64, f64) -> R<f64>, &'static str);

fn call<T: Float>(name: &str, br: &str, a: &[T]) -> R<T> {
    let (r, s) = (|| regime(br), || shock_branch(br));
    let g = a[0];
    let x = *a.get(1).unwrap_or(&g);
    let y = *a.get(2).unwrap_or(&g);
    macro_rules! table {
        ($($f:ident($($arg:expr),*))*) => {{
            $(if name == stringify!($f) { return $f($($arg),*); })*
            panic!("unknown function {name}")
        }};
    }
    table! {
        isentropic_temperature_ratio(g, x) isentropic_pressure_ratio(g, x) isentropic_density_ratio(g, x)
        isentropic_area_ratio(g, x) isentropic_mach_from_temperature_ratio(g, x)
        isentropic_mach_from_pressure_ratio(g, x) isentropic_mach_from_density_ratio(g, x)
        isentropic_mach_from_area_ratio(g, x, r()) normal_shock_mach(g, x) normal_shock_pressure_ratio(g, x)
        normal_shock_density_ratio(g, x) normal_shock_temperature_ratio(g, x)
        normal_shock_total_pressure_ratio(g, x) normal_shock_pitot_ratio(g, x)
        normal_shock_mach_from_pressure_ratio(g, x) normal_shock_mach_from_density_ratio(g, x)
        normal_shock_mach_from_temperature_ratio(g, x) normal_shock_mach_from_downstream_mach(g, x)
        normal_shock_mach_from_total_pressure_ratio(g, x) oblique_shock_deflection(g, x, y)
        oblique_shock_downstream_mach(g, x, y) oblique_shock_max_deflection(g, x)
        oblique_shock_max_deflection_wave_angle(g, x) oblique_shock_sonic_wave_angle(g, x)
        oblique_shock_sonic_deflection(g, x) oblique_shock_wave_angle(g, x, y, s())
        prandtl_meyer_angle(g, x) prandtl_meyer_max_angle(g) prandtl_meyer_mach(g, x)
        expansion_fan_mach(g, x, y) mach_angle(g) fanno_temperature_ratio(g, x) fanno_pressure_ratio(g, x)
        fanno_density_ratio(g, x) fanno_velocity_ratio(g, x) fanno_total_pressure_ratio(g, x)
        fanno_friction_parameter(g, x) fanno_mach_from_friction_parameter(g, x, r())
        fanno_mach_from_total_pressure_ratio(g, x, r()) fanno_mach_from_temperature_ratio(g, x)
        fanno_mach_from_pressure_ratio(g, x) rayleigh_pressure_ratio(g, x) rayleigh_temperature_ratio(g, x)
        rayleigh_density_ratio(g, x) rayleigh_velocity_ratio(g, x) rayleigh_total_temperature_ratio(g, x)
        rayleigh_total_pressure_ratio(g, x) rayleigh_mach_from_total_temperature_ratio(g, x, r())
        rayleigh_mach_from_total_pressure_ratio(g, x, r()) rayleigh_mach_from_pressure_ratio(g, x)
    }
}

/// The largest `k` of a function in the fixture file of the type (the route rule of its rows).
fn k_of(fixture: &Table, name: &str) -> f64 {
    let (cf, ck) = (fixture.col("function"), fixture.col("k"));
    let rows = fixture.rows.iter().filter(|r| field(r, cf) == name);
    rows.filter_map(|r| opt(field(r, ck))).fold(0.0, f64::max)
}

/// Checks every fresh row at the type; returns the failures and the number of rows.
fn fresh<T: Float>() -> (Vec<String>, usize) {
    let (failures, n, _) = fresh_worst::<T>();
    (failures, n)
}

/// As [`fresh`], and also the largest route O error in units of the C9 bound `k eps scale`
/// with its row (D7.3).
fn fresh_worst<T: Float>() -> (Vec<String>, usize, (f64, String)) {
    let mut worst = (0.0_f64, String::new());
    let fixture = Table::read::<T>();
    let t = Table::read_file("../sverif/generated/fresh_points.tsv");
    let (cf, cb, co, cx) = (t.col("function"), t.col("branch"), t.col("o"), t.col("x"));
    let f64_type = T::MANTISSA_DIGITS == 53;
    let cs = t.col(["scale_f32", "scale_f64"][usize::from(f64_type)]);
    let mut failures = Vec::new();
    let cm = t.col("more");
    for r in &t.rows {
        if field(r, cm) != "-" {
            continue; // rows of the families added since 2026-12-07: `fresh_new`
        }
        let name = field(r, cf);
        let (o, scale) = (num(field(r, co)), num(field(r, cs)));
        let bound = k_of(&fixture, name) * T::EPSILON.to_f64() * scale;
        let at = format!("{name} {}", r.join(" "));
        let result = call::<T>(name, field(r, cb), &args::<T>(&t, r));
        if o.abs() > T::MAX.to_f64() {
            // D3.14: a finite oracle value above the type maximum must be NoValue.
            if !matches!(result, Err(Error::NoValue { .. })) {
                failures.push(format!("{at}: oracle {o:e} overflows, got {result:?}"));
            }
            continue;
        }
        match result {
            Err(e) => failures.push(format!("{at}: expected {o:e}, got {e:?}")),
            Ok(y) => {
                let y = y.to_f64();
                if bound > 0.0 && (y - o).abs() / bound > worst.0 {
                    worst = ((y - o).abs() / bound, at.clone());
                }
                if !within((y - o).abs(), bound) {
                    failures.push(format!("{at}: route O got {y:e} oracle {o:e}"));
                }
                if let Some(x) = opt(field(r, cx)) {
                    if !within((y - x).abs(), bound + (x - o).abs()) {
                        failures.push(format!("{at}: route X got {y:e} numpy {x:e}"));
                    }
                }
            }
        }
    }
    (failures, t.rows.len(), worst)
}

type S<T> = Result<T, String>;

/// One function of the families added since 2026-12-07 (D1.18 to D1.27), at the type of `a`.
fn call_new<T: Float>(name: &str, a: &[T]) -> S<T> {
    fn e<X: core::fmt::Debug>(r: Result<X, impl core::fmt::Debug>) -> S<X> {
        r.map_err(|x| format!("{x:?}"))
    }
    use ricemath_fluid_compressible::{
        compression as c, nozzle as n, pipe_flow as p, vibrational as v,
    };
    let (n6, n7) = (<[T; 6]>::try_from(&a[..a.len().min(6)]), a.len() == 7);
    match name {
        "isothermal_work_compression" => e(c::isothermal_work_compression(a[0], a[1], a[2], a[3])),
        "isentropic_work_compression" => e(c::isentropic_work_compression(
            a[0], a[1], a[2], a[3], a[4], a[5],
        )),
        "isentropic_t_rise_compression" => e(c::isentropic_t_rise_compression(
            a[0], a[1], a[2], a[3], a[4],
        )),
        "polytropic_exponent" => e(c::polytropic_exponent(a[0], a[1])),
        "polytropic_efficiency_from_exponent" => {
            e(c::polytropic_efficiency_from_exponent(a[0], a[1]))
        }
        "isentropic_efficiency_from_polytropic" => {
            e(c::isentropic_efficiency_from_polytropic(a[0], a[1], a[2]))
        }
        "polytropic_efficiency_from_isentropic" => {
            e(c::polytropic_efficiency_from_isentropic(a[0], a[1], a[2]))
        }
        "compression_power" => e(c::compression_power(a[0], a[1])),
        "compression_power_mass" => e(c::compression_power_mass(a[0], a[1], a[2])),
        "isothermal_work_compression_u_std" => e(c::isothermal_work_compression_u(
            [a[0], a[1], a[2], a[3]],
            [a[4], a[5], a[6], a[7]],
        )
        .map(|u| u.std_dev)),
        "isentropic_work_compression_u_std" if n6.is_ok() => {
            let sd = [a[6], a[7], a[8], a[9], a[10], a[11]];
            e(c::isentropic_work_compression_u(n6.unwrap(), sd).map(|u| u.std_dev))
        }
        "mass_flow" => e(n::mass_flow(a[0], a[1], a[2], a[3], a[4], a[5])),
        "choked_mass_flow" => e(n::choked_mass_flow(a[0], a[1], a[2], a[3], a[4])),
        "throat_area_for_mass_flow" => {
            e(n::throat_area_for_mass_flow(a[0], a[1], a[2], a[3], a[4]))
        }
        "critical_pressure_ratio" => e(n::critical_pressure_ratio(a[0])),
        "characteristic_velocity" => e(n::characteristic_velocity(a[0], a[1], a[2])),
        "isothermal_choke_pressure_ratio" => e(p::isothermal_choke_pressure_ratio(a[0])),
        "isothermal_mass_flux_value" if n7 => e(p::isothermal_mass_flux(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6],
        )
        .map(|f| f.mass_flux)),
        "isothermal_outlet_pressure" if n7 => e(p::isothermal_outlet_pressure(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6],
        )),
        "volumetric_flow_at_reference" => {
            e(p::volumetric_flow_at_reference(a[0], a[1], a[2], a[3]))
        }
        "vibrational_gamma" => e(v::vibrational_gamma(a[0], a[1], a[2])),
        "shock_polar_velocity_u" => {
            e(shock_polar::shock_polar_velocity(a[0], a[1], a[2]).map(|x| x.0))
        }
        "shock_polar_velocity_v" => {
            e(shock_polar::shock_polar_velocity(a[0], a[1], a[2]).map(|x| x.1))
        }
        "shock_polar_pressure_theta" => {
            e(shock_polar::shock_polar_pressure(a[0], a[1], a[2]).map(|x| x.0))
        }
        "shock_polar_pressure_p" => {
            e(shock_polar::shock_polar_pressure(a[0], a[1], a[2]).map(|x| x.1))
        }
        _ => call_extended(name, a),
    }
}

/// Dispatch of the previously omitted families, without changing the existing row bounds.
fn call_extended<T: Float>(name: &str, a: &[T]) -> S<T> {
    fn e<X: core::fmt::Debug>(r: Result<X, impl core::fmt::Debug>) -> S<X> {
        r.map_err(|x| format!("{x:?}"))
    }
    use ricemath_fluid_compressible::{nozzle as n, pipe_flow as p};
    if name.starts_with("uncertain_") {
        return uncertain_states::call(name, a);
    }
    if name == "pipeline_flow" {
        return call_pipeline(a);
    }
    match name {
        "thrust_u_std" => {
            use uncertain::Measured;
            e(n::thrust_u(
                Measured::new(a[0], a[3]).unwrap(),
                Measured::new(a[1], a[4]).unwrap(),
                Measured::new(a[2], a[5]).unwrap(),
            )
            .map(|s| s.std_dev))
        }
        "discharge_mass_flow_u_std" => {
            use uncertain::Measured;
            let vals: [Measured<T>; 5] =
                core::array::from_fn(|i| Measured::new(a[i], a[i + 5]).unwrap());
            e(
                n::discharge_mass_flow_u(vals[0], vals[1], vals[2], a[10], a[11], vals[3], vals[4])
                    .map(|s| s.std_dev),
            )
        }
        "adiabatic_mass_flux" => {
            e(p::adiabatic_mass_flux(a[0], a[1], a[2], a[3], a[4], a[5]).map(|s| s.mass_flux))
        }
        "isothermal_inlet_pressure" => e(p::isothermal_inlet_pressure(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6],
        )),
        "nozzle_pressure_0" | "nozzle_pressure_1" | "nozzle_pressure_2" => {
            e(n::nozzle_pressure_ratios(a[0], a[1]).map(|s| match name {
                "nozzle_pressure_0" => s.0,
                "nozzle_pressure_1" => s.1,
                _ => s.2,
            }))
        }
        "thrust_coefficient" => e(n::thrust_coefficient(a[0], a[1], a[2])),
        "thrust" => e(n::thrust(a[0], a[1], a[2])),
        "specific_impulse" => e(n::specific_impulse(a[0], a[1])),
        "discharge_mass_flow" => {
            e(n::discharge_mass_flow(a[0], a[1], a[2], a[3], a[4], a[5], a[6]).map(|s| s.0))
        }
        _ => call_state(name, a),
    }
}

/// D7.7: every row of the new families (column `more` is not `-`) against its mpmath value. The
/// bound is `TOL_F64` or `TOL_F32` of the value; the failures are returned with the worst ratio.
fn fresh_new<T: Float>(tol: f64) -> (Vec<String>, usize, f64) {
    let t = Table::read_file("../sverif/generated/fresh_points.tsv");
    let (cf, co, cm) = (t.col("function"), t.col("o"), t.col("more"));
    let cs = t.col(["scale_f32", "scale_f64"][usize::from(T::MANTISSA_DIGITS == 53)]);
    let (mut failures, mut n, mut worst) = (Vec::new(), 0, 0.0_f64);
    for r in &t.rows {
        if field(r, cm) == "-" {
            continue;
        }
        n += 1;
        let (name, o, scale) = (field(r, cf), num(field(r, co)), num(field(r, cs)));
        let a: Vec<T> = field(r, cm)
            .split(';')
            .map(|x| T::from_f64(num(x)))
            .collect();
        match call_new::<T>(name, &a) {
            Err(e) => failures.push(format!("{name} {}: expected {o:e}, got {e}", field(r, cm))),
            Ok(y) => {
                let ratio = (y.to_f64() - o).abs() / (tol * scale);
                worst = worst.max(ratio);
                if ratio > 1.0 {
                    failures.push(format!(
                        "{name} {}: got {:e} oracle {o:e} ({ratio:.2} bounds)",
                        field(r, cm),
                        y.to_f64()
                    ));
                }
            }
        }
    }
    (failures, n, worst)
}

#[test]
fn fresh_points_new_f64() {
    let (failures, n, worst) = fresh_new::<f64>(1e-10);
    println!("f64: {n} rows, worst {worst:.3} bounds");
    assert!(
        n >= 100 && failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn fresh_points_new_f32() {
    let (failures, n, worst) = fresh_new::<f32>(2e-5);
    println!("f32: {n} rows, worst {worst:.3} bounds");
    assert!(
        n >= 100 && failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// D7.3: the largest fresh-row error is inside the C9 bound; `--nocapture` prints it in bound units.
#[test]
fn fresh_points_worst_error_in_bound_units() {
    for (ty, (failures, _, (w, at))) in
        [("f64", fresh_worst::<f64>()), ("f32", fresh_worst::<f32>())]
    {
        println!("{ty}: largest error {w:.3} bound units at {at}");
        assert!(failures.is_empty() && w <= 1.0, "{ty}: {w} at {at}");
    }
}

/// Finding F3 (closed): at Mach 2^40 + 2^18 the f32 maximum and sonic deflections gave 0 and their
/// wave angles pi/2, while f64 gives a deflection near pi/2 (an intermediate power of M overflows
/// f32). The test compares f32 with the f64 result of the crate, so it types no oracle value.
#[test]
fn oblique_max_and_sonic_at_very_large_mach_f32() {
    let (g, m) = (
        1.0_f32 + 2.0_f32.powi(-20),
        2.0_f32.powi(40) + 2.0_f32.powi(18),
    );
    let pairs: [Pair; 4] = [
        (
            oblique_shock_max_deflection,
            oblique_shock_max_deflection,
            "max deflection",
        ),
        (
            oblique_shock_sonic_deflection,
            oblique_shock_sonic_deflection,
            "sonic deflection",
        ),
        (
            oblique_shock_max_deflection_wave_angle,
            oblique_shock_max_deflection_wave_angle,
            "max wave angle",
        ),
        (
            oblique_shock_sonic_wave_angle,
            oblique_shock_sonic_wave_angle,
            "sonic wave angle",
        ),
    ];
    for (f32_fn, f64_fn, what) in pairs {
        let wide = f64_fn(f64::from(g), f64::from(m)).unwrap();
        let narrow = f64::from(f32_fn(g, m).unwrap());
        assert!(
            within(
                (narrow - wide).abs(),
                64.0 * f64::from(f32::EPSILON) * wide.abs()
            ),
            "{what}: f32 {narrow:e} f64 {wide:e}"
        );
    }
}

#[test]
fn fresh_points_f64() {
    let (failures, n) = fresh::<f64>();
    assert!(n > 250, "only {n} fresh rows");
    common::finish("fresh_points.tsv f64", &failures);
}

#[test]
fn fresh_points_f32() {
    let (failures, n) = fresh::<f32>();
    assert!(n > 250, "only {n} fresh rows");
    common::finish("fresh_points.tsv f32", &failures);
}

fn inv<T: core::fmt::Debug>(r: &R<T>, want: &str) {
    let named = matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want);
    assert!(named, "{r:?}");
}

#[test]
fn invalid_inputs_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        inv(&isentropic_pressure_ratio(1.4, bad), "mach");
        inv(&normal_shock_mach(1.4, bad), "mach");
        inv(&fanno_friction_parameter(1.4, bad), "mach");
        inv(&rayleigh_total_pressure_ratio(1.4, bad), "mach");
        inv(
            &isentropic_mach_from_area_ratio(1.4, bad, Regime::Subsonic),
            "ratio",
        );
        inv(&prandtl_meyer_mach(1.4, bad), "nu");
        inv(&mach_angle(bad), "mach");
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0, 1.0] {
        inv(&isentropic_pressure_ratio(bad, 2.0), "gamma");
        inv(&prandtl_meyer_max_angle(bad), "gamma");
        inv(&rayleigh_mach_from_pressure_ratio(bad, 1.0), "gamma");
    }
    inv(&isentropic_pressure_ratio(1.0_f32, 2.0), "gamma");
}

#[test]
fn invalid_input_precedes_no_value_and_gamma_is_first() {
    let nan = f64::NAN;
    inv(&isentropic_mach_from_temperature_ratio(nan, 0.5), "gamma");
    inv(&isentropic_mach_from_temperature_ratio(1.4, nan), "ratio");
    inv(&normal_shock_mach_from_pressure_ratio(1.0, nan), "gamma");
    inv(&oblique_shock_deflection(nan, nan, 0.5), "gamma");
    inv(&expansion_fan_mach(1.4, nan, nan), "mach");
}

fn no_value<T: core::fmt::Debug>(r: &R<T>) {
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

#[test]
fn no_value_and_special_values() {
    no_value(&isentropic_mach_from_temperature_ratio(1.4, 0.5));
    no_value(&oblique_shock_wave_angle(1.4, 2.0, 1.0, ShockBranch::Weak));
    no_value(&prandtl_meyer_mach(1.4, 10.0));
    assert_eq!(isentropic_pressure_ratio(1.4, 0.0), Ok(1.0));
    assert_eq!(isentropic_area_ratio(1.4, 1.0), Ok(1.0));
    assert_eq!(fanno_friction_parameter(1.4, 1.0), Ok(0.0));
    assert_eq!(rayleigh_pressure_ratio(1.4, 1.0), Ok(1.0));
    assert_eq!(normal_shock_mach(1.4, 1.0), Ok(1.0));
    assert_eq!(prandtl_meyer_angle(1.4, 1.0), Ok(0.0));
    assert_eq!(mach_angle(1.0), Ok(core::f64::consts::FRAC_PI_2));
    assert_eq!(oblique_shock_max_deflection(1.4, 1.0), Ok(0.0));
    let strong = oblique_shock_wave_angle(1.4, 2.0, 0.0, ShockBranch::Strong);
    assert_eq!(strong, Ok(core::f64::consts::FRAC_PI_2));
    let (sub, sup) = (Regime::Subsonic, Regime::Supersonic);
    assert_eq!(
        isentropic_mach_from_area_ratio(1.4, 1.0, sub),
        isentropic_mach_from_area_ratio(1.4, 1.0, sup)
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
            assert!(normal_shock_mach(g, m).unwrap() < 1.0);
        }
    }
}

// ---- F1 tests: D3.1 to D3.16 edges (generated checks, no typed fixture values) ----

/// The next representable value above and below, by bit pattern.
trait Step: Float {
    fn up(self) -> Self;
    fn down(self) -> Self;
}
macro_rules! step_impl {
    ($t:ty) => {
        impl Step for $t {
            fn up(self) -> Self {
                if self == 0.0 {
                    return <$t>::from_bits(1);
                }
                let b = self.to_bits();
                <$t>::from_bits(if self > 0.0 { b + 1 } else { b - 1 })
            }
            fn down(self) -> Self {
                if self == 0.0 {
                    return -<$t>::from_bits(1);
                }
                let b = self.to_bits();
                <$t>::from_bits(if self > 0.0 { b - 1 } else { b + 1 })
            }
        }
    };
}
step_impl!(f32);
step_impl!(f64);

fn t<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

/// Valid arguments of every public function (inputs, not oracle values): gamma first.
const VALID: &[(&str, &str, &[f64])] = &[
    ("isentropic_temperature_ratio", "", &[1.4, 2.0]),
    ("isentropic_pressure_ratio", "", &[1.4, 2.0]),
    ("isentropic_density_ratio", "", &[1.4, 2.0]),
    ("isentropic_area_ratio", "", &[1.4, 2.0]),
    ("isentropic_mach_from_temperature_ratio", "", &[1.4, 1.5]),
    ("isentropic_mach_from_pressure_ratio", "", &[1.4, 1.5]),
    ("isentropic_mach_from_density_ratio", "", &[1.4, 1.5]),
    ("isentropic_mach_from_area_ratio", "subsonic", &[1.4, 1.5]),
    ("normal_shock_mach", "", &[1.4, 2.0]),
    ("normal_shock_pressure_ratio", "", &[1.4, 2.0]),
    ("normal_shock_density_ratio", "", &[1.4, 2.0]),
    ("normal_shock_temperature_ratio", "", &[1.4, 2.0]),
    ("normal_shock_total_pressure_ratio", "", &[1.4, 2.0]),
    ("normal_shock_pitot_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_pressure_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_density_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_temperature_ratio", "", &[1.4, 2.0]),
    ("normal_shock_mach_from_downstream_mach", "", &[1.4, 0.7]),
    (
        "normal_shock_mach_from_total_pressure_ratio",
        "",
        &[1.4, 0.7],
    ),
    ("oblique_shock_deflection", "", &[1.4, 2.0, 1.0]),
    ("oblique_shock_downstream_mach", "", &[1.4, 2.0, 1.0]),
    ("oblique_shock_max_deflection", "", &[1.4, 2.0]),
    ("oblique_shock_max_deflection_wave_angle", "", &[1.4, 2.0]),
    ("oblique_shock_sonic_wave_angle", "", &[1.4, 2.0]),
    ("oblique_shock_sonic_deflection", "", &[1.4, 2.0]),
    ("oblique_shock_wave_angle", "weak", &[1.4, 2.0, 0.1]),
    ("prandtl_meyer_angle", "", &[1.4, 2.0]),
    ("prandtl_meyer_max_angle", "", &[1.4]),
    ("prandtl_meyer_mach", "", &[1.4, 0.5]),
    ("expansion_fan_mach", "", &[1.4, 2.0, 0.1]),
    ("mach_angle", "", &[2.0]),
    ("fanno_temperature_ratio", "", &[1.4, 2.0]),
    ("fanno_pressure_ratio", "", &[1.4, 2.0]),
    ("fanno_density_ratio", "", &[1.4, 2.0]),
    ("fanno_velocity_ratio", "", &[1.4, 2.0]),
    ("fanno_total_pressure_ratio", "", &[1.4, 2.0]),
    ("fanno_friction_parameter", "", &[1.4, 2.0]),
    (
        "fanno_mach_from_friction_parameter",
        "subsonic",
        &[1.4, 0.5],
    ),
    (
        "fanno_mach_from_total_pressure_ratio",
        "subsonic",
        &[1.4, 1.5],
    ),
    ("fanno_mach_from_temperature_ratio", "", &[1.4, 1.1]),
    ("fanno_mach_from_pressure_ratio", "", &[1.4, 1.1]),
    ("rayleigh_pressure_ratio", "", &[1.4, 2.0]),
    ("rayleigh_temperature_ratio", "", &[1.4, 2.0]),
    ("rayleigh_density_ratio", "", &[1.4, 2.0]),
    ("rayleigh_velocity_ratio", "", &[1.4, 2.0]),
    ("rayleigh_total_temperature_ratio", "", &[1.4, 2.0]),
    ("rayleigh_total_pressure_ratio", "", &[1.4, 2.0]),
    (
        "rayleigh_mach_from_total_temperature_ratio",
        "subsonic",
        &[1.4, 0.5],
    ),
    (
        "rayleigh_mach_from_total_pressure_ratio",
        "subsonic",
        &[1.4, 1.1],
    ),
    ("rayleigh_mach_from_pressure_ratio", "", &[1.4, 1.1]),
];

fn with_arg<T: Float>(base: &[f64], at: usize, v: T) -> Vec<T> {
    let mut a: Vec<T> = base.iter().map(|&x| t(x)).collect();
    a[at] = v;
    a
}

fn argument_name(function: &str, at: usize) -> &'static str {
    if function == "mach_angle" {
        return "mach";
    }
    if at == 0 {
        return "gamma";
    }
    if at == 2 {
        return match function {
            "expansion_fan_mach" => "turn",
            "oblique_shock_wave_angle" => "theta",
            _ => "beta",
        };
    }
    match function {
        "normal_shock_mach_from_downstream_mach" => "mach2",
        "prandtl_meyer_mach" => "nu",
        "fanno_mach_from_friction_parameter" => "value",
        _ if function.contains("_from_") => "ratio",
        _ => "mach",
    }
}

/// D3.1 and D3.3: every floating argument rejects NaN, infinities and negatives; gamma first.
fn bad_arguments<T: Step>() {
    for (name, br, base) in VALID {
        let ok = call::<T>(name, br, &with_arg(base, 0, t(base[0])));
        assert!(ok.is_ok(), "{name} base {ok:?}");
        for at in 0..base.len() {
            let bads = [
                T::NAN,
                t::<T>(f64::INFINITY),
                t(f64::NEG_INFINITY),
                t(-1.0),
                -T::MIN_POSITIVE,
            ];
            for bad in bads {
                let r = call::<T>(name, br, &with_arg(base, at, bad));
                inv(&r, argument_name(name, at));
                // With every later argument invalid, the first invalid argument wins.
                let mut a = with_arg(base, at, bad);
                for later in a.iter_mut().skip(at + 1) {
                    *later = T::NAN;
                }
                inv(&call::<T>(name, br, &a), argument_name(name, at));
            }
        }
        if base.len() > 1 {
            // gamma 0, 1 and below 1 are invalid, also with a later invalid argument (order).
            for g in [T::ZERO, -T::ZERO, T::ONE, t(0.5)] {
                let mut a = with_arg(base, 0, g);
                let r = call::<T>(name, br, &a);
                assert!(
                    matches!(r, Err(Error::InvalidInput { name: "gamma", .. })),
                    "{name} {g}: {r:?}"
                );
                a[1] = T::NAN;
                let r = call::<T>(name, br, &a);
                assert!(
                    matches!(r, Err(Error::InvalidInput { name: "gamma", .. })),
                    "{name} {g} nan: {r:?}"
                );
            }
        }
    }
}

#[test]
fn every_argument_rejects_bad_values_f64() {
    bad_arguments::<f64>();
}
#[test]
fn every_argument_rejects_bad_values_f32() {
    bad_arguments::<f32>();
}

/// D3.2, D3.15 and D3.16: bit-pattern edges give a finite value or a named error, never NaN or
/// infinity, never `NoConvergence`, and -0 behaves as +0.
fn bit_patterns<T: Step>() {
    let sub = T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64();
    let subn: T = t(sub);
    assert!(subn > T::ZERO && subn.down() == T::ZERO);
    let edges = [
        T::ZERO,
        -T::ZERO,
        subn,
        T::MIN_POSITIVE.down(),
        T::MIN_POSITIVE,
        T::MAX,
    ];
    for (name, br, base) in VALID {
        for at in 0..base.len() {
            for e in edges {
                match call::<T>(name, br, &with_arg(base, at, e)) {
                    Ok(y) => assert!(y.is_finite(), "{name} arg {at} = {e}: {y}"),
                    // Finding F2 (docs/sverif/report.md): the only public call that gives NoConvergence.
                    Err(Error::NoConvergence { .. })
                        if *name == "rayleigh_mach_from_total_temperature_ratio"
                            && at == 1
                            && e > T::ZERO
                            && e <= T::MIN_POSITIVE => {}
                    Err(Error::NoConvergence { .. }) => {
                        panic!("{name} arg {at} = {e}: no convergence")
                    }
                    Err(_) => {}
                }
            }
            let p = call::<T>(name, br, &with_arg(base, at, T::ZERO));
            let n = call::<T>(name, br, &with_arg(base, at, -T::ZERO));
            assert_eq!(
                format!("{p:?}"),
                format!("{n:?}"),
                "{name} arg {at}: +0 and -0 differ"
            );
        }
    }
    // The type decides the branch: gamma next above 1 is valid at the type, and 1 is not.
    let g1 = T::ONE.up();
    assert!(isentropic_pressure_ratio(g1, T::TWO).is_ok());
    assert!(prandtl_meyer_max_angle(g1).is_ok());
    assert!(isentropic_pressure_ratio(T::ONE, T::TWO).is_err());
    assert_eq!(isentropic_pressure_ratio(t::<T>(1.4), subn), Ok(T::ONE));
    assert_eq!(
        rayleigh_pressure_ratio(t::<T>(1.4), subn),
        rayleigh_pressure_ratio(t::<T>(1.4), T::ZERO)
    );
    assert!(isentropic_pressure_ratio(t::<T>(1.4), T::MAX).is_err());
    // D3.15: InvalidInput and NoValue witnesses; the Rayleigh subnormal solver
    // witness for NoConvergence is recorded above and in the report.
    assert!(is_inv(&isentropic_pressure_ratio(T::NAN, T::ONE)));
    assert!(is_nov(&prandtl_meyer_mach(t::<T>(1.4), t(10.0))));
}

#[test]
fn bit_pattern_edges_f64() {
    bit_patterns::<f64>();
}
#[test]
fn bit_pattern_edges_f32() {
    bit_patterns::<f32>();
}

fn is_inv<X: core::fmt::Debug>(r: &R<X>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}
fn is_nov<X: core::fmt::Debug>(r: &R<X>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

/// Collects failed checks with their line, so one run reports all of them.
#[derive(Default)]
struct Checks(Vec<String>);
impl Checks {
    #[track_caller]
    fn yes(&mut self, cond: bool) {
        if !cond {
            self.0.push(core::panic::Location::caller().to_string());
        }
    }
    #[track_caller]
    fn eq<T: Copy + PartialEq + core::fmt::Debug>(&mut self, actual: T, expected: T) {
        if actual != expected {
            self.0.push(format!(
                "{}: {actual:?} != {expected:?}",
                core::panic::Location::caller()
            ));
        }
    }
    fn done(&self) {
        assert!(self.0.is_empty(), "failed checks: {:?}", self.0);
    }
}

fn ends_d34<T: Step>(c: &mut Checks, g: T) {
    let (one, e, two): (T, f64, T) = (T::ONE, T::EPSILON.to_f64(), t(2.0));
    let (far, gd) = (1.0 + 1e3 * e, g.to_f64());
    let _ = (far, gd, two, one, e);
    // D3.4
    for f in [
        isentropic_temperature_ratio::<T>,
        isentropic_pressure_ratio,
        isentropic_density_ratio,
    ] {
        c.yes(f(g, T::ZERO) == Ok(one));
        c.yes(is_inv(&f(g, T::ZERO.down())));
        c.yes(f(g, T::ZERO.up()).is_ok());
    }
    c.yes(is_inv(&isentropic_area_ratio(g, T::ZERO)));
    for f in [
        isentropic_mach_from_temperature_ratio::<T>,
        isentropic_mach_from_pressure_ratio,
        isentropic_mach_from_density_ratio,
    ] {
        c.yes(f(g, one) == Ok(T::ZERO));
        c.yes(is_nov(&f(g, one.down())));
        c.yes(f(g, one.up()).is_ok());
    }
    for r in [Regime::Subsonic, Regime::Supersonic] {
        c.yes(isentropic_mach_from_area_ratio(g, one, r) == Ok(one));
        c.yes(is_nov(&isentropic_mach_from_area_ratio(g, one.down(), r)));
        c.yes(isentropic_mach_from_area_ratio(g, one.up(), r).is_ok());
    }
}

fn ends_d35<T: Step>(c: &mut Checks, g: T) {
    let (one, e, two): (T, f64, T) = (T::ONE, T::EPSILON.to_f64(), t(2.0));
    let (far, gd) = (1.0 + 1e3 * e, g.to_f64());
    let _ = (far, gd, two, one, e);
    // D3.5
    c.yes(normal_shock_mach(g, one) == Ok(one));
    c.yes(is_inv(&normal_shock_mach(g, one.down())));
    c.yes(normal_shock_mach(g, one.up()).is_ok());
    c.yes(normal_shock_mach_from_pressure_ratio(g, one) == Ok(one));
    c.yes(normal_shock_mach_from_temperature_ratio(g, one) == Ok(one));
    c.yes(normal_shock_mach_from_density_ratio(g, one) == Ok(one));
    c.yes(normal_shock_mach_from_downstream_mach(g, one) == Ok(one));
    c.yes(normal_shock_mach_from_total_pressure_ratio(g, one) == Ok(one));
    c.yes(normal_shock_mach_from_pressure_ratio(g, one.down()).is_err());
    c.yes(normal_shock_mach_from_temperature_ratio(g, one.down()).is_err());
    c.yes(normal_shock_mach_from_density_ratio(g, one.down()).is_err());
    c.yes(normal_shock_mach_from_total_pressure_ratio(g, one.up()).is_err());
    c.yes(normal_shock_mach_from_total_pressure_ratio(g, T::ZERO).is_err());
    c.yes(normal_shock_mach_from_downstream_mach(g, one.up()).is_err());
    let dens = (gd + 1.0) / (gd - 1.0);
    c.yes(is_nov(&normal_shock_mach_from_density_ratio(
        g,
        t(dens * far),
    )));
    let m2 = ((gd - 1.0) / (2.0 * gd)).sqrt();
    c.yes(normal_shock_mach_from_downstream_mach(g, t(m2 * (1.0 - 1e3 * e))).is_err());
    c.yes(normal_shock_mach_from_downstream_mach(g, t(m2 * 1.01)).is_ok());
}

fn ends_d36<T: Step>(c: &mut Checks, g: T) {
    let (one, e, two): (T, f64, T) = (T::ONE, T::EPSILON.to_f64(), t(2.0));
    let (far, gd) = (1.0 + 1e3 * e, g.to_f64());
    let _ = (far, gd, two, one, e);
    // D3.6 to D3.8
    c.yes(oblique_shock_max_deflection(g, one) == Ok(T::ZERO));
    c.yes(oblique_shock_sonic_deflection(g, one) == Ok(T::ZERO));
    c.eq(
        oblique_shock_max_deflection_wave_angle(g, one),
        Ok(T::FRAC_PI_2),
    );
    c.yes(oblique_shock_sonic_wave_angle(g, one) == Ok(T::FRAC_PI_2));
    c.yes(is_inv(&oblique_shock_deflection(g, two, T::ZERO)));
    c.yes(is_inv(&oblique_shock_deflection(g, two, T::FRAC_PI_2.up())));
    c.yes(oblique_shock_deflection(g, two, T::FRAC_PI_2).is_ok());
    let mu = mach_angle(two).unwrap();
    c.yes(is_nov(&oblique_shock_deflection(
        g,
        two,
        t(mu.to_f64() * (1.0 - 1e3 * e)),
    )));
    c.eq(
        oblique_shock_wave_angle(g, two, T::ZERO, ShockBranch::Weak),
        Ok(mu),
    );
    c.eq(
        oblique_shock_wave_angle(g, two, T::ZERO, ShockBranch::Strong),
        Ok(T::FRAC_PI_2),
    );
    let tm = oblique_shock_max_deflection(g, two).unwrap();
    for b in [ShockBranch::Weak, ShockBranch::Strong] {
        c.yes(oblique_shock_wave_angle(g, two, tm, b).is_ok());
        c.yes(oblique_shock_wave_angle(g, two, t(tm.to_f64() * (1.0 - 1e-3)), b).is_ok());
        c.yes(is_nov(&oblique_shock_wave_angle(
            g,
            two,
            t(tm.to_f64() * far),
            b,
        )));
        c.yes(is_inv(&oblique_shock_wave_angle(g, two, T::ZERO.down(), b)));
    }
    c.yes(prandtl_meyer_angle(g, one) == Ok(T::ZERO));
    c.yes(is_inv(&prandtl_meyer_angle(g, one.down())));
    c.yes(prandtl_meyer_angle(g, one.up()).is_ok());
    c.yes(mach_angle(one) == Ok(T::FRAC_PI_2));
    c.yes(is_inv(&mach_angle(one.down())));
    c.yes(prandtl_meyer_mach(g, T::ZERO) == Ok(one));
    c.yes(is_inv(&prandtl_meyer_mach(g, T::ZERO.down())));
    let numax = prandtl_meyer_max_angle(g).unwrap().to_f64();
    c.yes(is_nov(&prandtl_meyer_mach(g, t(numax * far))));
    c.yes(prandtl_meyer_mach(g, t(numax * (1.0 - 1e-2))).is_ok());
    c.yes(expansion_fan_mach(g, two, T::ZERO) == Ok(two));
    c.yes(is_inv(&expansion_fan_mach(g, two, T::ZERO.down())));
    let rest = numax - prandtl_meyer_angle(g, two).unwrap().to_f64();
    c.yes(is_nov(&expansion_fan_mach(g, two, t(rest * far))));
    c.yes(expansion_fan_mach(g, two, t(rest * 0.5)).is_ok());
}

fn ends_d39<T: Step>(c: &mut Checks, g: T) {
    let (one, e, two): (T, f64, T) = (T::ONE, T::EPSILON.to_f64(), t(2.0));
    let (far, gd) = (1.0 + 1e3 * e, g.to_f64());
    let _ = (far, gd, two, one, e);
    // D3.9 to D3.10
    c.yes(fanno_temperature_ratio(g, T::ZERO).is_ok());
    c.yes(fanno_velocity_ratio(g, T::ZERO).is_ok());
    c.yes(is_inv(&fanno_pressure_ratio(g, T::ZERO)));
    c.yes(is_inv(&fanno_density_ratio(g, T::ZERO)));
    c.yes(is_inv(&fanno_total_pressure_ratio(g, T::ZERO)));
    c.yes(is_inv(&fanno_friction_parameter(g, T::ZERO)));
    let tmax = (g + T::ONE) / T::TWO;
    // The upper end is exact in the formula; a rounded end may fall just outside the type.
    let end = fanno_mach_from_temperature_ratio(g, tmax);
    if 2.0 * (tmax.to_f64() - 1.0) > gd - 1.0 {
        c.yes(is_nov(&end));
    } else {
        c.yes(end.is_ok_and(|m| m.to_f64() < 1e-2));
    }
    c.yes(fanno_mach_from_temperature_ratio(g, t(tmax.to_f64() * far)).is_err());
    c.yes(is_nov(&fanno_mach_from_temperature_ratio(g, T::ZERO)));
    c.yes(fanno_mach_from_temperature_ratio(g, tmax.down()).is_ok());
    c.yes(is_nov(&fanno_mach_from_pressure_ratio(g, T::ZERO)));
    for r in [Regime::Subsonic, Regime::Supersonic] {
        c.yes(fanno_mach_from_total_pressure_ratio(g, one, r) == Ok(one));
        c.yes(is_nov(&fanno_mach_from_total_pressure_ratio(
            g,
            one.down(),
            r,
        )));
        c.yes(fanno_mach_from_friction_parameter(g, T::ZERO, r) == Ok(one));
        c.yes(is_inv(&fanno_mach_from_friction_parameter(
            g,
            T::ZERO.down(),
            r,
        )));
    }
    let lim = -1.0 / gd + (gd + 1.0) / (2.0 * gd) * ((gd + 1.0) / (gd - 1.0)).ln();
    c.yes(fanno_mach_from_friction_parameter(g, t(lim * 0.5), Regime::Supersonic).is_ok());
    c.yes(is_nov(&fanno_mach_from_friction_parameter(
        g,
        t(lim * far),
        Regime::Supersonic,
    )));
    c.yes(fanno_mach_from_friction_parameter(g, t(lim * 4.0), Regime::Subsonic).is_ok());
}

fn ends_d311<T: Step>(c: &mut Checks, g: T) {
    let (one, e, two): (T, f64, T) = (T::ONE, T::EPSILON.to_f64(), t(2.0));
    let (far, gd) = (1.0 + 1e3 * e, g.to_f64());
    let _ = (far, gd, two, one, e);
    // D3.11 to D3.13
    c.yes(rayleigh_pressure_ratio(g, T::ZERO).is_ok());
    c.yes(rayleigh_temperature_ratio(g, T::ZERO).is_ok());
    c.yes(rayleigh_velocity_ratio(g, T::ZERO).is_ok());
    c.yes(rayleigh_total_temperature_ratio(g, T::ZERO).is_ok());
    c.yes(rayleigh_total_pressure_ratio(g, T::ZERO).is_ok());
    c.yes(is_inv(&rayleigh_density_ratio(g, T::ZERO)));
    let pmax = g + T::ONE;
    let end = rayleigh_mach_from_pressure_ratio(g, pmax);
    if pmax.to_f64() - 1.0 > gd {
        c.yes(is_nov(&end));
    } else {
        c.yes(end.is_ok_and(|m| m.to_f64() < 1e-2));
    }
    c.yes(rayleigh_mach_from_pressure_ratio(g, t(pmax.to_f64() * far)).is_err());
    c.yes(is_nov(&rayleigh_mach_from_pressure_ratio(g, T::ZERO)));
    c.yes(rayleigh_mach_from_pressure_ratio(g, pmax.down()).is_ok());
    for r in [Regime::Subsonic, Regime::Supersonic] {
        c.eq(
            rayleigh_mach_from_total_temperature_ratio(g, one, r),
            Ok(one),
        );
        c.yes(rayleigh_mach_from_total_pressure_ratio(g, one, r) == Ok(one));
    }
    c.yes(rayleigh_mach_from_total_temperature_ratio(g, T::ZERO, Regime::Subsonic).is_ok());
    c.yes(is_inv(&rayleigh_mach_from_total_temperature_ratio(
        g,
        T::ZERO.down(),
        Regime::Subsonic,
    )));
    c.yes(rayleigh_mach_from_total_temperature_ratio(g, one.up(), Regime::Subsonic).is_err());
    let floor = 1.0 - 1.0 / (gd * gd);
    let sup = Regime::Supersonic;
    c.yes(is_nov(&rayleigh_mach_from_total_temperature_ratio(
        g,
        t(floor * (1.0 - 1e3 * e)),
        sup,
    )));
    c.yes(
        rayleigh_mach_from_total_temperature_ratio(g, t(floor + (1.0 - floor) * 0.5), sup).is_ok(),
    );
    let top = (gd + 1.0) * (gd / (gd - 1.0) * (-(gd - 1.0) / (gd + 1.0)).ln_1p()).exp();
    c.yes(is_nov(&rayleigh_mach_from_total_pressure_ratio(
        g,
        t(top * far),
        Regime::Subsonic,
    )));
    let near = rayleigh_mach_from_total_pressure_ratio(g, t(top * (1.0 - 1e-2)), Regime::Subsonic);
    c.yes(near.is_ok());
    c.yes(rayleigh_mach_from_total_pressure_ratio(g, t(1e3), sup).is_ok());
    c.yes(is_nov(&rayleigh_mach_from_total_pressure_ratio(
        g,
        one.down(),
        sup,
    )));
}

/// D3.4 to D3.13: range ends and the next representable value on each side.
fn range_ends<T: Step>() {
    let mut c = Checks::default();
    for g in [t::<T>(1.4), T::ONE.up(), t(1.1)] {
        ends_d34(&mut c, g);
        ends_d35(&mut c, g);
        ends_d36(&mut c, g);
        ends_d39(&mut c, g);
        ends_d311(&mut c, g);
    }
    c.done();
}

#[test]
fn range_ends_f64() {
    range_ends::<f64>();
}
#[test]
fn range_ends_f32() {
    range_ends::<f32>();
}

// ---- D4: identities, conservation and monotonic properties (bound: k * epsilon * scale, C9) ----

/// `|a - b| <= k eps max(|a|, |b|, 1)`: the propagated bound of a short formula chain.
fn close<T: Float>(a: T, b: T, k: f64, what: &str) {
    let (a, b) = (a.to_f64(), b.to_f64());
    let bound = k * T::EPSILON.to_f64() * a.abs().max(b.abs()).max(1.0);
    assert!(
        within((a - b).abs(), bound),
        "{what}: {a:e} vs {b:e} bound {bound:e}"
    );
}

/// Mach numbers on both sides of 1: close to 1 on each side, then a geometric sweep.
fn machs<T: Float>() -> Vec<f64> {
    let (lo, hi) = (1.0 - 2.0_f64.powi(-6), 1.0 + 2.0_f64.powi(-6));
    let mut v = vec![0.05, 0.3, 0.6, 0.9, lo, hi, 1.2, 1.7, 2.5, 4.0, 8.0, 20.0];
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.into_iter().map(|m| t::<T>(m).to_f64()).collect()
}

fn gammas<T: Float>() -> Vec<T> {
    [1.1, 1.2, 1.4, 1.667].iter().map(|&g| t(g)).collect()
}

/// `true` when `values` are ordered by `up` (non-strict): rounding plateaus are allowed, reversal is not.
fn ordered(values: &[f64], up: bool, slack: f64) -> bool {
    values.windows(2).all(|w| {
        if up {
            w[1] >= w[0] - slack
        } else {
            w[1] <= w[0] + slack
        }
    })
}

fn normal_shock_properties<T: Step>() {
    for g in gammas::<T>() {
        let gd = g.to_f64();
        let mut totals = Vec::new();
        for m in machs::<T>().into_iter().filter(|m| *m >= 1.0) {
            let mt: T = t(m);
            let (m2, p, rho, tt, p0) = (
                normal_shock_mach(g, mt).unwrap(),
                normal_shock_pressure_ratio(g, mt).unwrap(),
                normal_shock_density_ratio(g, mt).unwrap(),
                normal_shock_temperature_ratio(g, mt).unwrap(),
                normal_shock_total_pressure_ratio(g, mt).unwrap(),
            );
            let (m2d, pd, rd, td) = (m2.to_f64(), p.to_f64(), rho.to_f64(), tt.to_f64());
            assert!(
                m2d <= 1.0 && p0 <= T::ONE && rd < (gd + 1.0) / (gd - 1.0) * (1.0 + 1e-6),
                "{gd} {m}"
            );
            if m > 1.0 + 1e-3 {
                assert!(m2d < 1.0 && p0 < T::ONE, "{gd} {m}");
            }
            close(tt, t(pd / rd), 32.0, "T = p / rho");
            // Conservation with upstream rho = T = 1, speed of sound a = sqrt(T), V = M a.
            let (v1, v2) = (m, m2d * td.sqrt());
            close(t::<T>(rd * v2), t(v1), 64.0 * m, "mass");
            close(
                t::<T>(pd * (1.0 + gd * m2d * m2d)),
                t(1.0 + gd * m * m),
                64.0 * m * m,
                "momentum",
            );
            let h = |mm: f64, tk: f64| tk * (1.0 + (gd - 1.0) / 2.0 * mm * mm);
            close(
                t::<T>(h(m2d, td)),
                t(h(m, 1.0)),
                64.0 * m * m,
                "total enthalpy",
            );
            let pitot = normal_shock_pitot_ratio(g, mt).unwrap();
            close(
                pitot,
                t(p0.to_f64() * isentropic_pressure_ratio(g, mt).unwrap().to_f64()),
                128.0,
                "pitot",
            );
            totals.push(p0.to_f64());
        }
        assert!(
            ordered(&totals, false, 0.0),
            "total pressure decreases {totals:?}"
        );
        // D4.6: at Mach 1.
        let one = T::ONE;
        for v in [
            normal_shock_mach(g, one),
            normal_shock_pressure_ratio(g, one),
            normal_shock_density_ratio(g, one),
            normal_shock_temperature_ratio(g, one),
            normal_shock_total_pressure_ratio(g, one),
        ] {
            close(v.unwrap(), one, 8.0, "Mach 1");
        }
        close(
            normal_shock_pitot_ratio(g, one).unwrap(),
            isentropic_pressure_ratio(g, one).unwrap(),
            8.0,
            "pitot at Mach 1 is the stagnation ratio, not 1",
        );
        assert!(normal_shock_pitot_ratio(g, one).unwrap() > one);
        // High-Mach limits (D4.4).
        let big: T = t(1e3);
        assert!(
            normal_shock_density_ratio(g, big).unwrap().to_f64()
                <= (gd + 1.0) / (gd - 1.0) * (1.0 + 1e-6)
        );
        let lim = ((gd - 1.0) / (2.0 * gd)).sqrt();
        let m2 = normal_shock_mach(g, big).unwrap().to_f64();
        assert!(
            (m2 - lim).abs() <= 4.0 / 1e6 + 1e3 * T::EPSILON.to_f64(),
            "M2 limit {m2} {lim}"
        );
    }
}

#[test]
fn normal_shock_properties_f64() {
    normal_shock_properties::<f64>();
}
#[test]
fn normal_shock_properties_f32() {
    normal_shock_properties::<f32>();
}

fn oblique_properties<T: Step>() {
    for g in gammas::<T>() {
        let e = T::EPSILON.to_f64();
        for m in machs::<T>().into_iter().filter(|m| *m >= 1.05) {
            let mt: T = t(m);
            let (tmax, bmax) = (
                oblique_shock_max_deflection(g, mt).unwrap(),
                oblique_shock_max_deflection_wave_angle(g, mt).unwrap(),
            );
            let (tson, bson) = (
                oblique_shock_sonic_deflection(g, mt).unwrap(),
                oblique_shock_sonic_wave_angle(g, mt).unwrap(),
            );
            assert!(
                tson < tmax,
                "{m}: sonic deflection {tson} below maximum {tmax}"
            );
            // D4.8: the maximum deflection angle gives theta_max; the sonic angle gives downstream Mach 1.
            let th = oblique_shock_deflection(g, mt, bmax).unwrap().to_f64();
            assert!(
                (th - tmax.to_f64()).abs() <= 1e3 * e * tmax.to_f64().max(1e-3).max(1.0),
                "{m}: {th} {tmax}"
            );
            let md = oblique_shock_downstream_mach(g, mt, bson).unwrap().to_f64();
            assert!(
                (md - 1.0).abs() <= 1e3 * e.sqrt(),
                "{m}: downstream Mach at sonic angle {md}"
            );
            // D4.9: beta = pi/2 is a normal shock.
            let n = oblique_shock_downstream_mach(g, mt, T::FRAC_PI_2)
                .unwrap()
                .to_f64();
            close(
                t::<T>(n),
                normal_shock_mach(g, mt).unwrap(),
                1e3,
                "normal limit",
            );
            assert!(
                oblique_shock_deflection(g, mt, T::FRAC_PI_2)
                    .unwrap()
                    .to_f64()
                    .abs()
                    <= 1e3 * e
            );
            // D4.10: ordering and monotonic branches.
            let mu = mach_angle(mt).unwrap();
            let (mut weak, mut strong) = (Vec::new(), Vec::new());
            for k in 1..=8 {
                let th = t::<T>(tmax.to_f64() * (1.0 - 0.5_f64.powi(k)));
                let (w, s) = (
                    oblique_shock_wave_angle(g, mt, th, ShockBranch::Weak).unwrap(),
                    oblique_shock_wave_angle(g, mt, th, ShockBranch::Strong).unwrap(),
                );
                let slack = 1e3 * e;
                assert!(
                    mu.to_f64() <= w.to_f64() + slack && w.to_f64() <= bmax.to_f64() + slack,
                    "{m} weak {w}"
                );
                assert!(
                    bmax.to_f64() <= s.to_f64() + slack
                        && s.to_f64() <= T::FRAC_PI_2.to_f64() + slack,
                    "{m} strong {s}"
                );
                let back = oblique_shock_deflection(g, mt, w).unwrap().to_f64();
                assert!(
                    (back - th.to_f64()).abs() <= 1e3 * e.sqrt() * tmax.to_f64(),
                    "{m} weak round trip {back} {th}"
                );
                weak.push(w.to_f64());
                strong.push(s.to_f64());
            }
            assert!(
                ordered(&weak, true, 1e3 * e) && ordered(&strong, false, 1e3 * e),
                "{m}: {weak:?} {strong:?}"
            );
        }
    }
}

#[test]
fn oblique_properties_f64() {
    oblique_properties::<f64>();
}
#[test]
fn oblique_properties_f32() {
    oblique_properties::<f32>();
}

fn prandtl_meyer_properties<T: Step>() {
    for g in gammas::<T>() {
        let gd = g.to_f64();
        assert_eq!(prandtl_meyer_angle(g, T::ONE), Ok(T::ZERO));
        assert_eq!(mach_angle(T::ONE), Ok(T::FRAC_PI_2));
        let numax = prandtl_meyer_max_angle(g).unwrap().to_f64();
        let (mut nus, mut mus) = (Vec::new(), Vec::new());
        for m in machs::<T>().into_iter().filter(|m| *m >= 1.0) {
            let mt: T = t(m);
            let nu = prandtl_meyer_angle(g, mt).unwrap();
            assert!(nu.to_f64() < numax * (1.0 + 1e-6));
            nus.push(nu.to_f64());
            mus.push(mach_angle(mt).unwrap().to_f64());
            if m < 8.0 {
                let back = prandtl_meyer_mach(g, nu).unwrap().to_f64();
                assert!(
                    (back - m).abs() <= 1e3 * T::EPSILON.to_f64() * m * m,
                    "{gd} {m}: {back}"
                );
            }
            close(
                expansion_fan_mach(g, mt, T::ZERO).unwrap(),
                mt,
                1e3 * m * m,
                "zero turn keeps Mach",
            );
            // D4.12: turns compose, and nu(M after) = nu(M before) + turn.
            let room = numax - nu.to_f64();
            let (a, b): (T, T) = (t(room * 0.2), t(room * 0.3));
            let two_steps =
                expansion_fan_mach(g, mt, a).and_then(|m1| expansion_fan_mach(g, m1, b));
            let one_step = expansion_fan_mach(g, mt, t(a.to_f64() + b.to_f64()));
            if let (Ok(x), Ok(y)) = (two_steps, one_step) {
                let after = prandtl_meyer_angle(g, y).unwrap().to_f64();
                assert!(
                    (after - (nu.to_f64() + a.to_f64() + b.to_f64())).abs()
                        <= 1e3 * T::EPSILON.to_f64().sqrt() * numax,
                    "{gd} {m}"
                );
                assert!(
                    (x.to_f64() - y.to_f64()).abs()
                        <= 1e3 * T::EPSILON.to_f64().sqrt() * y.to_f64(),
                    "{gd} {m}: {x} {y}"
                );
            }
        }
        assert!(ordered(&nus, true, 0.0), "nu rises {nus:?}");
        assert!(ordered(&mus, false, 0.0), "mu falls {mus:?}");
    }
}

#[test]
fn prandtl_meyer_properties_f64() {
    prandtl_meyer_properties::<f64>();
}
#[test]
fn prandtl_meyer_properties_f32() {
    prandtl_meyer_properties::<f32>();
}

fn fanno_rayleigh_properties<T: Step>() {
    for g in gammas::<T>() {
        let gd = g.to_f64();
        let one = T::ONE;
        for f in [
            fanno_temperature_ratio::<T>,
            fanno_pressure_ratio,
            fanno_density_ratio,
            fanno_velocity_ratio,
            fanno_total_pressure_ratio,
            rayleigh_pressure_ratio,
            rayleigh_temperature_ratio,
            rayleigh_density_ratio,
            rayleigh_velocity_ratio,
            rayleigh_total_temperature_ratio,
            rayleigh_total_pressure_ratio,
        ] {
            close(f(g, one).unwrap(), one, 8.0, "ratio at Mach 1");
        }
        assert_eq!(fanno_friction_parameter(g, one), Ok(T::ZERO));
        let (mut fr_below, mut fr_above) = (Vec::new(), Vec::new());
        let mut tt_sub = Vec::new();
        for m in machs::<T>().into_iter().filter(|m| *m > 0.0) {
            let mt: T = t(m);
            let (ft, fp, fd, fv, fp0) = (
                fanno_temperature_ratio(g, mt).unwrap().to_f64(),
                fanno_pressure_ratio(g, mt).unwrap().to_f64(),
                fanno_density_ratio(g, mt).unwrap().to_f64(),
                fanno_velocity_ratio(g, mt).unwrap().to_f64(),
                fanno_total_pressure_ratio(g, mt).unwrap().to_f64(),
            );
            close(t::<T>(fp), t(fd * ft), 32.0, "Fanno p = rho T");
            close(t::<T>(fv), t(1.0 / fd), 32.0, "Fanno V = 1 / rho");
            close(
                t::<T>(fp0),
                isentropic_area_ratio(g, mt).unwrap(),
                32.0,
                "Fanno p0 = A/A*",
            );
            // D4.15: mass flux rho V and stagnation temperature T (1 + (g-1) M^2 / 2), relative to the sonic state.
            close(t::<T>(fd * fv), one, 32.0, "mass flux");
            let h = |mm: f64, tk: f64| tk * (1.0 + (gd - 1.0) / 2.0 * mm * mm);
            close(
                t::<T>(h(m, ft)),
                t(h(1.0, 1.0)),
                64.0 * (1.0 + m * m),
                "stagnation temperature",
            );
            let f_val = fanno_friction_parameter(g, mt).unwrap().to_f64();
            assert!(f_val >= 0.0);
            if m < 1.0 {
                fr_below.push(f_val);
            } else {
                fr_above.push(f_val);
            }
            let rtt = rayleigh_flux_properties(g, mt);
            if m < 1.0 {
                tt_sub.push(rtt);
            }
        }

        assert!(
            ordered(&fr_below, false, 0.0),
            "friction falls to 0 below Mach 1 {fr_below:?}"
        );
        assert!(
            ordered(&fr_above, true, 0.0),
            "friction rises above Mach 1 {fr_above:?}"
        );
        assert!(ordered(&tt_sub, true, 0.0), "T0/T0* rises to 1 {tt_sub:?}");
        // D4.16: static temperature maximum at 1/sqrt(gamma).
        let mstar = 1.0 / gd.sqrt();
        let at = |m: f64| rayleigh_temperature_ratio(g, t::<T>(m)).unwrap().to_f64();
        assert!(
            at(mstar) >= at(mstar * 0.9) && at(mstar) >= at(mstar * 1.1),
            "{gd}"
        );
        fanno_rayleigh_inverse_properties(g);
    }
}

fn rayleigh_flux_properties<T: Float>(g: T, mt: T) -> f64 {
    let (gd, m, one) = (g.to_f64(), mt.to_f64(), T::ONE);
    // Rayleigh (D4.16, D4.17).
    let (rp, rt, rv, rtt) = (
        rayleigh_pressure_ratio(g, mt).unwrap().to_f64(),
        rayleigh_temperature_ratio(g, mt).unwrap().to_f64(),
        rayleigh_velocity_ratio(g, mt).unwrap().to_f64(),
        rayleigh_total_temperature_ratio(g, mt).unwrap().to_f64(),
    );
    let rd = rayleigh_density_ratio(g, mt).unwrap().to_f64();
    close(t::<T>(rv), t(1.0 / rd), 32.0, "Rayleigh V = 1 / rho");
    close(t::<T>(rp), t(rd * rt), 64.0, "Rayleigh p = rho T");
    close(
        t::<T>(rtt),
        t(rt * (2.0 + (gd - 1.0) * m * m) / (gd + 1.0)),
        64.0,
        "Rayleigh T0 = T (2 + (g-1) M^2) / (g+1)",
    );
    assert!(rtt <= 1.0 + 8.0 * T::EPSILON.to_f64());
    // Mass flux rho V = 1 and momentum p + rho V^2 (gas-constant-free form p (1 + g M^2)) are constant.
    close(t::<T>(rd * rv), one, 64.0, "Rayleigh mass flux");
    close(
        t::<T>(rp * (1.0 + gd * m * m)),
        t(gd + 1.0),
        64.0 * (1.0 + m * m) * (1.0 + gd * m * m).max(gd + 1.0),
        "Rayleigh momentum",
    );

    rtt
}

fn fanno_rayleigh_inverse_properties<T: Float>(g: T) {
    let gd = g.to_f64();
    // Inverses (D4.14, D4.18): round trips on the selected side and meeting at Mach 1.
    for m in [0.2_f64, 0.5, 0.8, 1.3, 2.0, 3.0] {
        let sub = m < 1.0;
        let r = if sub {
            Regime::Subsonic
        } else {
            Regime::Supersonic
        };
        let mt: T = t(m);
        let tol = 1e4 * T::EPSILON.to_f64() * m.max(1.0) * 1e2;
        let back =
            fanno_mach_from_friction_parameter(g, fanno_friction_parameter(g, mt).unwrap(), r)
                .unwrap();
        assert!(
            (back.to_f64() - m).abs() <= tol * 1e1,
            "fanno friction {gd} {m}: {back}"
        );
        let back =
            fanno_mach_from_total_pressure_ratio(g, fanno_total_pressure_ratio(g, mt).unwrap(), r)
                .unwrap();
        assert!(
            (back.to_f64() - m).abs() <= tol * 1e1,
            "fanno p0 {gd} {m}: {back}"
        );
        let back = rayleigh_mach_from_total_temperature_ratio(
            g,
            rayleigh_total_temperature_ratio(g, mt).unwrap(),
            r,
        )
        .unwrap();
        assert!(
            (back.to_f64() - m).abs() <= tol * 1e1,
            "rayleigh T0 {gd} {m}: {back}"
        );
        let back = rayleigh_mach_from_total_pressure_ratio(
            g,
            rayleigh_total_pressure_ratio(g, mt).unwrap(),
            r,
        )
        .unwrap();
        assert!(
            (back.to_f64() - m).abs() <= tol * 1e1,
            "rayleigh p0 {gd} {m}: {back}"
        );
    }
}

#[test]
fn fanno_rayleigh_properties_f64() {
    fanno_rayleigh_properties::<f64>();
}
#[test]
fn fanno_rayleigh_properties_f32() {
    fanno_rayleigh_properties::<f32>();
}

/// D4.2: as gamma tends to 1 the isentropic pressure ratio tends to exp(M^2 / 2).
fn gamma_to_one<T: Step>() {
    let m = 1.5_f64;
    let limit = (m * m / 2.0).exp();
    let mut last = f64::INFINITY;
    for k in [4, 8, 12, 16, 20] {
        let dg = 0.5_f64.powi(k);
        let g: T = t(1.0 + dg);
        assert_eq!(g.to_f64(), 1.0 + dg, "exact in the type");
        let p = isentropic_pressure_ratio(g, t::<T>(m)).unwrap().to_f64();
        let err = (p - limit).abs();
        // Finite-gamma error is O(gamma - 1); rounding adds a few epsilon.
        assert!(
            err <= 2.0 * dg * m.powi(4) * limit + 64.0 * T::EPSILON.to_f64() * limit,
            "k {k}: {p} {limit}"
        );
        assert!(
            err <= last + 64.0 * T::EPSILON.to_f64() * limit,
            "error does not grow as gamma tends to 1"
        );
        last = err;
    }
}

#[test]
fn gamma_to_one_limit_f64() {
    gamma_to_one::<f64>();
}
#[test]
fn gamma_to_one_limit_f32() {
    gamma_to_one::<f32>();
}

/// Given an exactly representable gamma and density limit, when the ratio is one
/// representable step below the limit, then the finite inverse is retained (D3.5).
fn density_limit_adjacent<T: Step>() {
    for g in [T::TWO, t(3.0), t(5.0)] {
        let limit = (g + T::ONE) / (g - T::ONE);
        no_value(&normal_shock_mach_from_density_ratio(g, limit));
        no_value(&normal_shock_mach_from_density_ratio(g, limit.up()));
        let ratio = limit.down();
        let mach = normal_shock_mach_from_density_ratio(g, ratio).expect("finite below limit");
        assert!(mach.is_finite() && mach > T::ONE);
        // Exact power-of-two gamma - 1: evaluate the denominator in f64 using
        // (limit - ratio), avoiding cancellation in the textbook expression.
        let squared =
            2.0 * ratio.to_f64() / ((g.to_f64() - 1.0) * (limit.to_f64() - ratio.to_f64()));
        close(
            mach,
            t(squared.sqrt()),
            256.0,
            "density inverse below limit",
        );
    }
}

#[test]
fn density_limit_adjacent_f32() {
    density_limit_adjacent::<f32>();
}

#[test]
fn density_limit_adjacent_f64() {
    density_limit_adjacent::<f64>();
}

/// Finding F2 (docs/sverif/report.md): given a subsonic Rayleigh total-temperature ratio in
/// (0, `MIN_POSITIVE`], when the inverse is called, then it gives the finite Mach number near
/// sqrt(r / (2 (gamma + 1))) (D3.2, D3.11, D3.12), not `NoConvergence`.
fn rayleigh_tiny_total_temperature<T: Step>() {
    let g: T = t(1.4);
    let sub: T = t(T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64());
    for r in [sub, T::MIN_POSITIVE] {
        let m = rayleigh_mach_from_total_temperature_ratio(g, r, Regime::Subsonic)
            .unwrap_or_else(|e| panic!("ratio {:e}: {e:?}", r.to_f64()));
        // Square roots first: r / (2 (g + 1)) underflows to 0 at the smallest f64 subnormal.
        let want = r.to_f64().sqrt() / (2.0 * (g.to_f64() + 1.0)).sqrt();
        let err = (m.to_f64() - want).abs();
        assert!(
            err <= 64.0 * T::EPSILON.to_f64() * want + sub.to_f64(),
            "ratio {:e}: {:e} vs {want:e}",
            r.to_f64(),
            m.to_f64()
        );
    }
}

#[test]
fn rayleigh_tiny_total_temperature_f64() {
    rayleigh_tiny_total_temperature::<f64>();
}

#[test]
fn rayleigh_tiny_total_temperature_f32() {
    rayleigh_tiny_total_temperature::<f32>();
}

/// D1.12: the associated constants of `Float` are those of the primitive type.
fn float_items_match<T: Float + core::fmt::Debug>(
    pi: T,
    frac_pi_2: T,
    eps: T,
    max: T,
    min_pos: T,
    digits: u32,
) {
    let same = |a: T, b: T| a.to_f64().to_bits() == b.to_f64().to_bits();
    assert!(same(T::ZERO, T::from_f64(0.0)));
    assert!(same(T::ONE, T::from_f64(1.0)));
    assert!(same(T::TWO, T::from_f64(2.0)));
    assert!(same(T::HALF, T::from_f64(0.5)));
    assert!(same(T::PI, pi));
    assert!(same(T::FRAC_PI_2, frac_pi_2));
    assert!(T::NAN.to_f64().is_nan());
    assert!(same(T::EPSILON, eps));
    assert!(same(T::MAX, max));
    assert!(same(T::MIN_POSITIVE, min_pos));
    assert_eq!(T::MANTISSA_DIGITS, digits);
}

#[test]
fn float_trait_items_f32_f64() {
    float_items_match::<f32>(
        core::f32::consts::PI,
        core::f32::consts::FRAC_PI_2,
        f32::EPSILON,
        f32::MAX,
        f32::MIN_POSITIVE,
        f32::MANTISSA_DIGITS,
    );
    float_items_match::<f64>(
        core::f64::consts::PI,
        core::f64::consts::FRAC_PI_2,
        f64::EPSILON,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::MANTISSA_DIGITS,
    );
}

fn is_std_error<E: core::error::Error + core::fmt::Display + Send + Sync + 'static>(_: &E) {}

/// D1.13: public error, branch types and version.
#[test]
fn public_error_branch_types_and_version() {
    let errors = [
        Error::InvalidInput {
            name: "gamma",
            reason: "r",
        },
        Error::NoValue { reason: "r" },
        Error::NoConvergence { reason: "r" },
    ];
    let mut kinds = Vec::new();
    for e in &errors {
        is_std_error(e);
        assert_ne!(e.to_string(), "");
        // `Error` is non_exhaustive, so an external match needs the wildcard arm.
        let kind = match e {
            Error::InvalidInput { name, reason } => {
                assert_eq!((*name, *reason), ("gamma", "r"));
                1
            }
            Error::NoValue { .. } => 2,
            Error::NoConvergence { .. } => 3,
            _ => 0,
        };
        kinds.push(kind);
    }
    assert_eq!(kinds, [1, 2, 3]);
    assert_eq!(errors[0].to_string(), "invalid input gamma: r");
    assert_ne!(Regime::Subsonic, Regime::Supersonic);
    assert_ne!(ShockBranch::Weak, ShockBranch::Strong);
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
}

/// D1.17: libm is the only dependency and there is no dev-dependency.
#[test]
fn manifest_has_only_libm() {
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("[dev-dependencies]"));
    assert!(!manifest.contains("[build-dependencies]"));
    let deps: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap_or("")
        .lines()
        .map(str::trim)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    // Owner exception 2026-12-25: the shared number crate (alias `num_core`) is allowed.
    assert_eq!(
        deps,
        [
            "libm = \"=0.2.16\"",
            "num_core = { package = \"ricemath-core\", version = \"0.1.3\" }"
        ]
    );
}

/// D6.3: every public function doc names its precision rule (caller precision, or f64 with
/// one rounding).
#[test]
fn function_docs_name_precision_rule() {
    let sources = [
        include_str!("../src/isentropic.rs"),
        include_str!("../src/isentropic_inverse.rs"),
        include_str!("../src/normal_shock.rs"),
        include_str!("../src/normal_shock_inverse.rs"),
        include_str!("../src/oblique.rs"),
        include_str!("../src/oblique_wave.rs"),
        include_str!("../src/prandtl_meyer.rs"),
        include_str!("../src/fanno.rs"),
        include_str!("../src/fanno_inverse.rs"),
        include_str!("../src/rayleigh.rs"),
        include_str!("../src/rayleigh_inverse.rs"),
    ];
    let mut count = 0;
    for src in sources {
        let lines: Vec<&str> = src.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.starts_with("pub fn ") {
                continue;
            }
            count += 1;
            let rule: Vec<&str> = lines[..i]
                .iter()
                .rev()
                .take_while(|l| {
                    l.starts_with("///") || l.starts_with("#[") || l.starts_with("    ")
                })
                .filter(|l| l.starts_with("/// Precision:"))
                .copied()
                .collect();
            assert_eq!(rule.len(), 1, "{line}: one precision line");
            assert!(
                rule[0].contains("caller precision") || rule[0].contains("one rounding"),
                "{line}: {}",
                rule[0]
            );
        }
    }
    assert_eq!(count, 50);
}

// ---- Recheck 4 (2026-12-26): edges, properties and the existence of the functions added since 2026-12-07 ----

/// Valid inputs of the plain functions of the new families (inputs only; no expected values).
const VALID_NEW: &[(&str, &[f64])] = &[
    ("isothermal_work_compression", &[1e5, 5e5, 300.0, 0.95]),
    (
        "isentropic_work_compression",
        &[300.0, 1.4, 1e5, 5e5, 0.95, 0.8],
    ),
    (
        "isentropic_t_rise_compression",
        &[300.0, 1e5, 5e5, 1.4, 0.8],
    ),
    ("polytropic_exponent", &[1.4, 0.8]),
    ("polytropic_efficiency_from_exponent", &[1.4, 1.5]),
    ("isentropic_efficiency_from_polytropic", &[4.0, 1.4, 0.8]),
    ("polytropic_efficiency_from_isentropic", &[4.0, 1.4, 0.8]),
    ("compression_power", &[1e4, 2.0]),
    ("compression_power_mass", &[1e4, 0.016, 2.0]),
    ("mass_flow", &[1e-3, 0.7, 1e6, 400.0, 1.4, 287.0]),
    ("choked_mass_flow", &[1e-3, 1e6, 400.0, 1.4, 287.0]),
    ("throat_area_for_mass_flow", &[1.0, 1e6, 400.0, 1.4, 287.0]),
    ("critical_pressure_ratio", &[1.4]),
    ("characteristic_velocity", &[400.0, 1.4, 287.0]),
    ("isothermal_choke_pressure_ratio", &[0.5]),
    (
        "isothermal_mass_flux_value",
        &[2e5, 1.5e5, 300.0, 287.0, 0.02, 100.0, 0.1],
    ),
    (
        "isothermal_outlet_pressure",
        &[2e5, 100.0, 300.0, 287.0, 0.02, 100.0, 0.1],
    ),
    (
        "volumetric_flow_at_reference",
        &[1.0, 287.0, 101_325.0, 288.15],
    ),
    ("vibrational_gamma", &[1.4, 3000.0, 600.0]),
    (
        "isothermal_inlet_pressure",
        &[1.5e5, 100.0, 300.0, 287.0, 0.02, 100.0, 0.1],
    ),
    (
        "adiabatic_mass_flux",
        &[1.375, 183_125.0, 319.25, 125_125.0, 287.125, 7.25],
    ),
    (
        "vibrational_isentropic_mach",
        &[1.375, 3101.25, 1875.5, 537.25],
    ),
    (
        "vibrational_isentropic_pressure_ratio",
        &[1.375, 3101.25, 1875.5, 537.25],
    ),
    ("vibrational_shock_p", &[1.375, 3101.25, 2.375, 537.25]),
    ("conical_0", &[1.375, 2.375, 0.6875]),
    ("reflection_5", &[1.375, 3.125, 0.4375]),
    ("end_wall_reflected_shock_pressure_ratio", &[1.375, 3.125]),
    ("nozzle_pressure_0", &[2.3125, 1.375]),
    ("thrust_coefficient", &[2.3125, 0.078_125, 1.375]),
    (
        "discharge_mass_flow",
        &[
            0.003_125,
            1_825_000.0,
            581.25,
            1_612_500.0,
            1.375,
            287.125,
            0.96875,
        ],
    ),
    ("shock_polar_velocity_u", &[1.4, 2.0, 1.2]),
    ("shock_polar_pressure_theta", &[1.4, 2.0, 1.2]),
];

/// D3.17: each argument at 0, -1, NaN and infinity gives `InvalidInput` (never a number or a panic)
/// and a valid call gives a finite number; D1.18 to D1.27 plain functions exist at both types.
fn new_bad_arguments<T: Step>() {
    for (name, base) in VALID_NEW {
        let ok: Vec<T> = base.iter().map(|&v| t(v)).collect();
        let good = call_new::<T>(name, &ok).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(good.to_f64().is_finite(), "{name}");
        for at in 0..ok.len() {
            for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
                let mut a = ok.clone();
                a[at] = t(bad);
                let r = call_new::<T>(name, &a);
                // 0 is allowed where the range note allows it (a pressure drop, a zero loss).
                let allowed_zero = bad == 0.0 && r.is_ok();
                assert!(
                    allowed_zero || matches!(&r, Err(e) if e.starts_with("InvalidInput")),
                    "{name} arg {at} = {bad}: {r:?}"
                );
            }
        }
    }
}

#[test]
fn new_functions_reject_bad_arguments_f64() {
    new_bad_arguments::<f64>();
}

#[test]
fn new_functions_reject_bad_arguments_f32() {
    new_bad_arguments::<f32>();
}

/// D4.20 to D4.22 and D2.15: round trips, the maximum at Mach 1 and the equal-pressure edge.
fn new_properties<T: Step>() {
    use ricemath_fluid_compressible::{compression as c, nozzle as n, pipe_flow as p};
    let eps = T::EPSILON.to_f64();
    for k in [1.1, 1.4, 1.67] {
        for eta in [0.7, 0.8, 0.95] {
            let e = c::polytropic_exponent(t::<T>(k), t(eta)).unwrap();
            let back = c::polytropic_efficiency_from_exponent(t::<T>(k), e)
                .unwrap()
                .to_f64();
            assert!(
                (back - eta).abs() <= 64.0 * eps,
                "polytropic round trip k {k} eta {eta}: {back}"
            );
            let s = c::isentropic_efficiency_from_polytropic(t::<T>(4.0), t(k), t(eta)).unwrap();
            let pp = c::polytropic_efficiency_from_isentropic(t::<T>(4.0), t(k), s)
                .unwrap()
                .to_f64();
            assert!(
                (pp - eta).abs() <= 256.0 * eps,
                "isentropic round trip k {k} eta {eta}: {pp}"
            );
        }
        let w1 = c::isothermal_work_compression(t::<T>(1e5), t(1e5), t(300.0), t(1.0)).unwrap();
        assert_eq!(w1.to_f64(), 0.0, "work at equal pressures");
        // D4.21: the throat area of a flow returns the area of that flow; the parameter peaks at Mach 1.
        let a = n::choked_mass_flow(t::<T>(2e-3), t(1e6), t(500.0), t(k), t(287.0)).unwrap();
        let area = n::throat_area_for_mass_flow(a, t(1e6), t(500.0), t(k), t(287.0))
            .unwrap()
            .to_f64();
        assert!(
            (area - 2e-3).abs() <= 64.0 * eps * 2e-3,
            "throat area round trip k {k}: {area}"
        );
        let m1 = n::mass_flow_parameter(t::<T>(1.0), t(k)).unwrap().to_f64();
        let ch = n::choked_flow_parameter(t::<T>(k)).unwrap().to_f64();
        assert!(
            (m1 - ch).abs() <= 16.0 * eps * ch,
            "parameter at Mach 1 k {k}: {m1} {ch}"
        );
        for m in [0.5, 0.9, 0.99, 1.01, 1.1, 2.0] {
            let v = n::mass_flow_parameter(t::<T>(m), t(k)).unwrap().to_f64();
            assert!(
                v <= m1 * (1.0 + 16.0 * eps),
                "parameter at Mach {m} k {k} above its value at Mach 1"
            );
        }
    }
    // D4.22: outlet pressure recovers the pressure of a flux.
    let (p1, p2, tt, r, f, l, d) = (2e5, 1.5e5, 300.0, 287.0, 0.02, 100.0, 0.1);
    let g = p::isothermal_mass_flux(t::<T>(p1), t(p2), t(tt), t(r), t(f), t(l), t(d)).unwrap();
    assert!(!g.choked);
    let back =
        p::isothermal_outlet_pressure(t::<T>(p1), g.mass_flux, t(tt), t(r), t(f), t(l), t(d))
            .unwrap()
            .to_f64();
    assert!(
        (back - p2).abs() <= 1e4 * eps * p2,
        "outlet pressure round trip: {back}"
    );
    // A p2 below the choke pressure gives the choked flux and the flag.
    let ch = p::isothermal_mass_flux(t::<T>(p1), t(1.0), t(tt), t(r), t(f), t(l), t(d)).unwrap();
    assert!(ch.choked && ch.mass_flux.to_f64() >= g.mass_flux.to_f64());
}

#[test]
fn new_properties_f64() {
    new_properties::<f64>();
}

#[test]
fn new_properties_f32() {
    new_properties::<f32>();
}

/// D4.25 and D1.19, D1.21: the `_u` forms keep the plain value and give 0 for zero `std_dev`s.
fn new_uncertain_forms<T: Step>() {
    use ricemath_fluid_compressible::uncertain::Measured;
    use ricemath_fluid_compressible::{compression as c, nozzle as n};
    let v = [t::<T>(1e5), t(5e5), t(300.0), t(0.95)];
    let plain = c::isothermal_work_compression(v[0], v[1], v[2], v[3]).unwrap();
    let u = c::isothermal_work_compression_u(v, [T::ZERO; 4]).unwrap();
    assert_eq!(u.value.to_f64().to_bits(), plain.to_f64().to_bits());
    assert_eq!(u.std_dev.to_f64(), 0.0);
    let u = c::isothermal_work_compression_u(v, [t(1.0), t(1.0), t(0.1), t(0.01)]).unwrap();
    assert!(u.std_dev.to_f64() > 0.0 && u.std_dev.to_f64().is_finite());
    let m = |x: f64| Measured::exact(t::<T>(x));
    let u = n::choked_mass_flow_u(m(1e-3), m(1e6), m(400.0), m(1.0), t(1.4), m(287.0)).unwrap();
    let plain = n::choked_mass_flow(t::<T>(1e-3), t(1e6), t(400.0), t(1.4), t(287.0)).unwrap();
    assert_eq!(u.value.to_f64().to_bits(), plain.to_f64().to_bits());
    assert_eq!(u.std_dev.to_f64(), 0.0);
    let e = Measured::exact(t::<T>(2.5));
    assert_eq!((e.value().to_f64(), e.std_dev().to_f64()), (2.5, 0.0));
    assert!(Measured::new(t::<T>(1.0), t(-1.0)).is_err());
    assert!(Measured::new(t::<T>(1.0), T::NAN).is_err());
}

#[test]
fn new_uncertain_forms_f64() {
    new_uncertain_forms::<f64>();
}

#[test]
fn new_uncertain_forms_f32() {
    new_uncertain_forms::<f32>();
}

/// Finding F4 (grade C): f32 `critical_pressure_ratio` near k = 1 loses about 1000 eps. The
/// problem is well conditioned (the value tends to exp(-1/2) as k tends to 1); the f64 result
/// of the crate agrees with the mpmath rows of `fresh_points.tsv`, so it is the reference here.
#[test]
fn critical_pressure_ratio_near_one_f32() {
    for k in [
        1.0 + 2.0_f64.powi(-12),
        1.0 + 2.0_f64.powi(-13),
        1.0 + 2.0_f64.powi(-14),
        1.0 + 2.0_f64.powi(-10),
    ] {
        let k32 = t::<f32>(k);
        let want = nozzle::critical_pressure_ratio(f64::from(k32)).unwrap();
        let got = f64::from(nozzle::critical_pressure_ratio(k32).unwrap());
        assert!(
            (got - want).abs() <= 16.0 * f64::from(f32::EPSILON) * want,
            "k {k}: f32 {got} f64 {want}"
        );
    }
}

/// Recheck 4 of finding F3: two inputs of the same kind that the repair test does not use (gamma
/// and Mach other than 1 + 2^-20 and 2^40 + 2^18). f32 stays within 64 eps of the f64 result.
#[test]
fn oblique_max_and_sonic_at_other_large_mach_f32() {
    let points = [
        (
            1.0_f32 + 2.0_f32.powi(-16),
            2.0_f32.powi(39) + 2.0_f32.powi(17),
        ),
        (
            1.0_f32 + 2.0_f32.powi(-18),
            2.0_f32.powi(36) + 2.0_f32.powi(12),
        ),
    ];
    let pairs: [Pair; 4] = [
        (
            oblique_shock_max_deflection,
            oblique_shock_max_deflection,
            "max deflection",
        ),
        (
            oblique_shock_sonic_deflection,
            oblique_shock_sonic_deflection,
            "sonic deflection",
        ),
        (
            oblique_shock_max_deflection_wave_angle,
            oblique_shock_max_deflection_wave_angle,
            "max wave angle",
        ),
        (
            oblique_shock_sonic_wave_angle,
            oblique_shock_sonic_wave_angle,
            "sonic wave angle",
        ),
    ];
    for (g, m) in points {
        for (f32_fn, f64_fn, what) in pairs {
            let wide = f64_fn(f64::from(g), f64::from(m)).unwrap();
            let narrow = f64::from(f32_fn(g, m).unwrap());
            assert!(
                within(
                    (narrow - wide).abs(),
                    64.0 * f64::from(f32::EPSILON) * wide.abs()
                ),
                "{what} at gamma {g} Mach {m}: f32 {narrow:e} f64 {wide:e}"
            );
        }
    }
}

/// The omitted recheck-4 families must have independent fresh rows, including every state field.
#[test]
fn fresh_points_cover_previously_skipped_families() {
    let table = Table::read_file("../sverif/generated/fresh_points.tsv");
    let column = table.col("function");
    for name in [
        "pipeline_flow",
        "adiabatic_mass_flux",
        "isothermal_inlet_pressure",
        "uncertain_reflection_0",
        "uncertain_reflection_1",
        "uncertain_reflection_2",
        "uncertain_reflection_3",
        "uncertain_reflection_4",
        "uncertain_reflection_5",
        "uncertain_vibration_0",
        "uncertain_vibration_1",
        "uncertain_vibration_2",
        "uncertain_vibration_iso_0",
        "uncertain_vibration_iso_1",
        "uncertain_polar_0",
        "uncertain_polar_1",
        "uncertain_polar_2",
        "uncertain_polar_3",
        "uncertain_area_sub",
        "uncertain_area_super",
        "uncertain_wave_weak",
        "uncertain_wave_strong",
        "discharge_mass_flow_u_std",
        "thrust_u_std",
        "conical_0",
        "conical_1",
        "conical_2",
        "reflection_5",
        "vibrational_shock_p",
        "vibrational_shock_rho",
        "vibrational_shock_t",
        "vibrational_isentropic_mach",
        "vibrational_isentropic_pressure_ratio",
        "nozzle_pressure_0",
        "nozzle_pressure_1",
        "nozzle_pressure_2",
        "thrust_coefficient",
        "thrust",
        "specific_impulse",
        "discharge_mass_flow",
    ] {
        assert!(
            table.rows.iter().any(|r| field(r, column) == name),
            "no fresh rows for {name}"
        );
    }
}

/// D3.18, D4.20, D4.21 and D4.25 at both caller precisions.
fn omitted_properties<T: Float>() {
    use ricemath_fluid_compressible::{compression as c, nozzle as n, vibrational as v};
    use uncertain::Measured;
    let exact = |x| Measured::exact(t::<T>(x));
    for eta in [0.0, -1.0, 1.01, f64::NAN, f64::INFINITY] {
        assert!(c::isentropic_efficiency_from_polytropic(t::<T>(4.0), t(1.4), t(eta)).is_err());
        assert!(c::polytropic_efficiency_from_isentropic(t::<T>(4.0), t(1.4), t(eta)).is_err());
    }
    for ratio in [0.0, 1.0, -1.0] {
        assert!(c::isentropic_efficiency_from_polytropic(t::<T>(ratio), t(1.4), t(0.8)).is_err());
    }
    let work = |p, eta| {
        c::isentropic_work_compression(t::<T>(312.5), t(1.375), t(1e5), t(p), t(0.9375), t(eta))
            .unwrap()
    };
    assert!(work(5e5, 0.8) > work(3e5, 0.8));
    assert!(work(5e5, 0.8) > work(5e5, 0.9));
    let th = n::thrust_u(exact(0.003_125), exact(1_825_000.0), exact(1.53125)).unwrap();
    assert_eq!(
        th.value,
        n::thrust(t::<T>(0.003_125), t(1_825_000.0), t(1.53125)).unwrap()
    );
    assert_eq!(th.std_dev, T::ZERO);
    for back in [312_500.0, 1_612_500.0] {
        let u = n::discharge_mass_flow_u(
            exact(0.003_125),
            exact(1_825_000.0),
            exact(581.25),
            t(back),
            t(1.375),
            exact(287.125),
            exact(0.96875),
        )
        .unwrap();
        let p = n::discharge_mass_flow(
            t::<T>(0.003_125),
            t(1_825_000.0),
            t(581.25),
            t(back),
            t(1.375),
            t(287.125),
            t(0.96875),
        )
        .unwrap();
        assert_eq!(u.value, p.0);
        assert_eq!(u.std_dev, T::ZERO);
    }
    let shock = v::vibrational_normal_shock(t::<T>(1.375), t(3101.25), T::ONE, t(537.25)).unwrap();
    assert_eq!(
        (
            shock.pressure_ratio,
            shock.density_ratio,
            shock.temperature_ratio
        ),
        (T::ONE, T::ONE, T::ONE)
    );
    let gamma = v::vibrational_gamma(t::<T>(1.375), t(1e5), T::ONE).unwrap();
    assert!((gamma.to_f64() - 1.375).abs() <= 4.0 * T::EPSILON.to_f64());
    assert!(
        v::vibrational_gamma(t::<T>(1.375), T::ONE, t(1e6))
            .unwrap()
            .is_finite()
    );
    assert_ne!(batch_kernel(), "");
}

#[test]
fn previously_omitted_properties_f64() {
    omitted_properties::<f64>();
}

#[test]
fn previously_omitted_properties_f32() {
    omitted_properties::<f32>();
}

fn call_pipeline<T: Float>(a: &[T]) -> S<T> {
    use pipeline::{PIPELINE_FORMULAS, PipelineInput};
    let input = PipelineInput {
        sg: a[1],
        t_avg: a[2],
        length: a[3],
        diameter: a[4],
        p1: a[5],
        p2: a[6],
        z_avg: a[7],
        efficiency: a[8],
        viscosity: a[9],
        t_std: a[10],
        p_std: a[11],
    };
    let formula = PIPELINE_FORMULAS
        .iter()
        .enumerate()
        .find(|(i, _)| T::from_f64(f64::from(u32::try_from(*i).unwrap())) == a[0])
        .map(|(_, f)| *f)
        .unwrap();
    pipeline::pipeline_flow(formula, &input).map_err(|e| format!("{e:?}"))
}

fn call_state<T: Float>(name: &str, a: &[T]) -> S<T> {
    fn e<X: core::fmt::Debug>(r: Result<X, impl core::fmt::Debug>) -> S<X> {
        r.map_err(|x| format!("{x:?}"))
    }
    use vibrational as v;
    match name {
        "end_wall_reflected_shock_pressure_ratio" => e(
            reflection::end_wall_reflected_shock_pressure_ratio(a[0], a[1]),
        ),
        "vibrational_isentropic_mach" => e(v::vibrational_isentropic_mach(a[0], a[1], a[2], a[3])),
        "vibrational_isentropic_pressure_ratio" => e(v::vibrational_isentropic_pressure_ratio(
            a[0], a[1], a[2], a[3],
        )),
        "vibrational_shock_p" | "vibrational_shock_rho" | "vibrational_shock_t" => e(
            v::vibrational_normal_shock(a[0], a[1], a[2], a[3]).map(|s| match name {
                "vibrational_shock_p" => s.pressure_ratio,
                "vibrational_shock_rho" => s.density_ratio,
                _ => s.temperature_ratio,
            }),
        ),
        "conical_0" | "conical_1" | "conical_2" => e(conical::conical_shock_flow_taylor_maccoll(
            a[0], a[1], a[2],
        )
        .map(|s| match name {
            "conical_0" => s.cone_angle,
            "conical_1" => s.surface_mach,
            _ => s.surface_pressure_ratio,
        })),
        "reflection_0" | "reflection_1" | "reflection_2" | "reflection_3" | "reflection_4"
        | "reflection_5" => {
            e(
                reflection::oblique_shock_regular_reflection(a[0], a[1], a[2], ShockBranch::Weak)
                    .map(|s| match name {
                        "reflection_0" => s.deflection,
                        "reflection_1" => s.intermediate_mach,
                        "reflection_2" => s.reflected_wave_angle,
                        "reflection_3" => s.wall_angle,
                        "reflection_4" => s.downstream_mach,
                        _ => s.pressure_ratio,
                    }),
            )
        }
        _ => panic!("unknown function {name}"),
    }
}
