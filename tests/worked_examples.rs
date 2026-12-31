//! Checks that the worked examples page prints the results that the code gives.

use ricemath_fluid_compressible::{
    fanno_friction_parameter, fanno_pressure_ratio, normal_shock_mach, normal_shock_pressure_ratio,
    normal_shock_temperature_ratio, prandtl_meyer_angle,
};

/// The three printed lines of docs/pages/examples.md, computed by the same calls as its Rust blocks.
fn printed_lines() -> Vec<String> {
    let gamma = 1.4_f64;
    let m1 = 2.0_f64;
    let m2 = normal_shock_mach(gamma, m1).unwrap();
    let p21 = normal_shock_pressure_ratio(gamma, m1).unwrap();
    let t21 = normal_shock_temperature_ratio(gamma, m1).unwrap();
    let shock = format!("M2 = {m2}, p2/p1 = {p21}, T2/T1 = {t21}");

    let m = 0.5_f64;
    let p_over_pstar = fanno_pressure_ratio(gamma, m).unwrap();
    let four_fl = fanno_friction_parameter(gamma, m).unwrap();
    let fanno = format!("p/p* = {p_over_pstar}, 4fL*/D = {four_fl}");

    let nu = prandtl_meyer_angle(gamma, m1).unwrap();
    let turn = format!("nu = {} deg", nu.to_degrees());

    vec![shock, fanno, turn]
}

#[test]
fn worked_examples_printed_results_match_the_page() {
    // Given the page, when each printed result is computed, then the page contains that result.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let source_page = root.join("docs/pages/examples.md");
    if !source_page.is_file() {
        // Published crate archives omit repository documentation pages.
        return;
    }
    let page = std::fs::read_to_string(source_page).expect("worked examples page is readable");
    for line in printed_lines() {
        assert!(page.contains(&format!("Printed: `{line}`")), "{line}");
    }
}
