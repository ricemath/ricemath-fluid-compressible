//! probe
use ricemath_fluid_compressible::*;
#[test]
fn probe() {
    let t = std::time::Instant::now();
    for g in [1e6_f64, 1e3, 1e9] {
        println!("sup g={g} {:?} {:?}", rayleigh_mach_from_total_pressure_ratio(g, 1.5, Regime::Supersonic), t.elapsed());
    }
    println!("f32 {:?}", rayleigh_mach_from_total_pressure_ratio(1e6_f32, 1.5, Regime::Supersonic));
    for g in [1.4_f64, 3.0, 100.0, 1e6] {
        let r = f64::EPSILON * f64::EPSILON;
        let m = rayleigh_mach_from_total_temperature_ratio(g, r, Regime::Subsonic).unwrap();
        let lead = r.sqrt() / (2.0 * (g + 1.0)).sqrt();
        println!("eps2 f64 g={g} {m:e} lead {lead:e} same={}", m == lead);
        let r = f32::EPSILON * f32::EPSILON;
        let g32 = g as f32;
        let m = rayleigh_mach_from_total_temperature_ratio(g32, r, Regime::Subsonic).unwrap();
        let lead = r.sqrt() / (2.0 * (g32 + 1.0)).sqrt();
        println!("eps2 f32 g={g} {m:e} lead {lead:e} same={}", m == lead);
    }
    let mut diff = 0;
    let mut n = 0;
    let mut realbad = 0;
    for g in [1.4_f32, 3.0, 100.0, 1e4, 1e6] {
        let mut r = 2.0 * f32::EPSILON;
        for _ in 0..200 {
            r = f32::from_bits(r.to_bits() - 1);
            let m = rayleigh_mach_from_total_temperature_ratio(g, r, Regime::Subsonic).unwrap();
            let lead = r.sqrt() / (2.0 * (g + 1.0)).sqrt();
            let m64 = rayleigh_mach_from_total_temperature_ratio(g as f64, r as f64, Regime::Subsonic).unwrap() as f32;
            n += 1;
            if m != lead {
                diff += 1;
            }
            if m != m64 {
                realbad += 1;
            }
            if m != lead && m == m64 && diff < 5 {
                println!("kill g={g} r={r:e} bits {:#x}", r.to_bits());
            }
        }
    }
    println!("f32 n={n} diff={diff} realbad={realbad}");
    let mut diff = 0;
    for g in [1.4_f64, 3.0, 100.0, 1e4, 1e6] {
        let mut r = 2.0 * f64::EPSILON;
        for _ in 0..200 {
            r = f64::from_bits(r.to_bits() - 1);
            let m = rayleigh_mach_from_total_temperature_ratio(g, r, Regime::Subsonic).unwrap();
            let lead = r.sqrt() / (2.0 * (g + 1.0)).sqrt();
            if m != lead {
                diff += 1;
                if diff < 3 {
                    println!("f64 kill g={g} r={r:e}");
                }
            }
        }
    }
    println!("f64 diff={diff}");
}
