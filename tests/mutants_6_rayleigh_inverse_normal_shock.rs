//! probe
use ricemath_fluid_compressible::*;
fn up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}
fn dn(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}
fn err(g: f64, r: f64, m: f64) -> f64 {
    (rayleigh_total_temperature_ratio(g, m).unwrap() - r).abs()
}
#[test]
fn probe() {
    for g in [1e15_f64, 1e12, 1e300] {
        println!("sup g={g} {:?}", rayleigh_mach_from_total_pressure_ratio(g, 2.0, Regime::Supersonic));
    }
    println!("f32 {:?}", rayleigh_mach_from_total_pressure_ratio(1e15_f32, 2.0, Regime::Supersonic));
    let g = 1e6;
    let r = f64::EPSILON * f64::EPSILON;
    let m = rayleigh_mach_from_total_temperature_ratio(g, r, Regime::Subsonic).unwrap();
    let lead = r.sqrt() / (2.0 * (g + 1.0)).sqrt();
    println!("eps2 real err {:e} {:e} {:e}", err(g, r, dn(m)), err(g, r, m), err(g, r, up(m)));
    println!("eps2 lead err {:e} {:e} {:e}", err(g, r, dn(lead)), err(g, r, lead), err(g, r, up(lead)));
    let mut stats = [0; 4];
    for g in [1.4_f64, 3.0, 100.0, 1e4, 1e6] {
        let mut r = 2.0 * f64::EPSILON;
        for _ in 0..50 {
            r = dn(r);
            let m = rayleigh_mach_from_total_temperature_ratio(g, r, Regime::Subsonic).unwrap();
            let lead = r.sqrt() / (2.0 * (g + 1.0)).sqrt();
            let best = |x: f64| err(g, r, x) <= err(g, r, dn(x)) && err(g, r, x) <= err(g, r, up(x));
            if best(m) { stats[0] += 1; }
            if best(lead) { stats[1] += 1; }
            if best(m) && !best(lead) && stats[2] < 3 { stats[2] += 1; println!("kill g={g} r={r:e}"); }
            stats[3] += 1;
        }
    }
    println!("{stats:?}");
}
