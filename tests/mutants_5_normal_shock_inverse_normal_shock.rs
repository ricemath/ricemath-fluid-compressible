//! Exploration.
use ricemath_fluid_compressible::{Error, normal_shock_mach_from_density_ratio};
use std::fs;
fn alt(g: f64, r: f64) -> f64 {
    let gm1 = g - 1.0;
    let rm1 = r - 1.0;
    let d = 2.0 - gm1 * rm1;
    (2.0 * r / d).sqrt()
}
#[test]
fn explore() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/values.tsv")).unwrap();
    let (mut n, mut real_ok, mut alt_ok, mut diff) = (0, 0, 0, 0);
    for l in text.lines().filter(|l| l.starts_with("normal_shock_mach_from_density_ratio\t")) {
        let c: Vec<&str> = l.split('\t').collect();
        if c[5] != "-" {
            continue;
        }
        let g: f64 = c[1].parse().unwrap();
        let r: f64 = c[3].parse().unwrap();
        let o: f64 = c[6].parse().unwrap();
        let Ok(m) = normal_shock_mach_from_density_ratio(g, r) else { continue };
        let a = alt(g, r);
        n += 1;
        if m.to_bits() == o.to_bits() {
            real_ok += 1;
        }
        if a.to_bits() == o.to_bits() {
            alt_ok += 1;
        }
        if a.to_bits() != m.to_bits() {
            diff += 1;
            println!("g={g} r={r} o={o} real={m} alt={a}");
        }
    }
    println!("n={n} real_ok={real_ok} alt_ok={alt_ok} diff={diff}");
    for g in [1.001f64, 1.01, 1.1, 1.2, 1.3, 1.4, 1.5, 5.0 / 3.0, 1.7, 1.9, 2.0, 3.0, 1.0000009536743164] {
        let lim = (g + 1.0) / (g - 1.0);
        let mut r = lim;
        for _ in 0..40 {
            r = f64::from_bits(r.to_bits() - 1);
        }
        for _ in 0..80 {
            if let Err(Error::NoValue { reason }) = normal_shock_mach_from_density_ratio(g, r) {
                if reason.starts_with("the result") {
                    println!("DELTA0 g={g} r={r}");
                }
            }
            r = f64::from_bits(r.to_bits() + 1);
        }
    }
}
