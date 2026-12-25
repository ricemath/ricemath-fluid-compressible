//! tmp
use ricemath_fluid_compressible::nozzle::*;
use ricemath_fluid_compressible::shock_polar::*;
fn main() {
    let d = include_str!("../tests/data/nozzle_reference.tsv");
    let all = [
        NozzleRegime::Subsonic,
        NozzleRegime::ShockInside,
        NozzleRegime::Overexpanded,
        NozzleRegime::Design,
        NozzleRegime::Underexpanded,
    ];
    let mut bad = 0;
    for l in d.lines().filter(|l| l.starts_with("regime\t")) {
        let r: Vec<f64> = l.split('\t').skip(1).map(|x| x.parse().unwrap()).collect();
        let g = nozzle_regime(r[1] as f32, r[2] as f32, r[0] as f32).unwrap();
        if g != all[r[3] as usize] {
            bad += 1;
            if bad < 6 {
                println!("{:?} want {}", r, r[3]);
            }
        }
    }
    println!("bad {bad}");
    for &[g, m, b, th, ..] in &[[
        1.4f64,
        2.0,
        0.698131700797731,
        0.185404749097165,
        0.0,
        0.0,
        0.0,
    ]] {
        let (u, v) = shock_polar_velocity(g as f32, m as f32, b as f32).unwrap();
        println!("{u} {v} {}", (th as f32).tan());
    }
}
