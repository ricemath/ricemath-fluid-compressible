//! Exploration.
use ricemath_fluid_compressible::normal_shock_mach_from_density_ratio;
#[test]
fn explore() {
    let mut hits = 0;
    let mut checked = 0u64;
    let mut seed = 12345u64;
    for i in 0..4000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u = (seed >> 11) as f64 / (1u64 << 53) as f64;
        let g64 = if i < 2000 { 1.0 + u * 3.0 } else { 1.0 + 1e-6 + u * u * 50.0 };
        let lim = (g64 + 1.0) / (g64 - 1.0);
        let mut r = f64::from_bits(lim.to_bits() - 300);
        for _ in 0..600 {
            checked += 1;
            { let (gm1, gp1) = (g64 - 1.0, g64 + 1.0); let rm1 = r - 1.0;
                if gp1 - gm1 * r <= gp1 * f64::EPSILON && (r + 1.0) / rm1 > g64 && 2.0 - gm1 * rm1 == 0.0 && normal_shock_mach_from_density_ratio(g64, r).is_err() {
                    hits += 1;
                    println!("DELTA0 f64 g={g64} r={r}");
                }
            }
            r = f64::from_bits(r.to_bits() + 1);
        }
        let g = g64 as f32;
        if g <= 1.0 {
            continue;
        }
        let lim = (g + 1.0) / (g - 1.0);
        let mut r = f32::from_bits(lim.to_bits() - 300);
        for _ in 0..600 {
            checked += 1;
            { let (gm1, gp1) = (g - 1.0, g + 1.0); let rm1 = r - 1.0;
                if gp1 - gm1 * r <= gp1 * f32::EPSILON && (r + 1.0) / rm1 > g && 2.0 - gm1 * rm1 == 0.0 {
                    hits += 1;
                    println!("DELTA0 f32 g={g} r={r}");
                }
            }
            r = f32::from_bits(r.to_bits() + 1);
        }
    }
    println!("checked={checked} hits={hits}");
}
