//! Dependency-free plain-call timings. Run the ignored test in release mode.
use core::hint::black_box;
use ricemath_fluid_compressible::{
    isentropic_pressure_ratio, isentropic_temperature_ratio, normal_shock_pressure_ratio,
};
use std::{io::Write, time::Instant};

#[test]
#[ignore = "manual timing; no speed threshold"]
fn benchmark_plain_calls() -> std::io::Result<()> {
    // These common pressure/temperature calls are representative; no usage telemetry exists.
    let functions: [(
        &str,
        fn(f64, f64) -> Result<f64, ricemath_fluid_compressible::Error>,
    ); 3] = [
        ("isentropic_temperature_ratio", isentropic_temperature_ratio),
        ("isentropic_pressure_ratio", isentropic_pressure_ratio),
        ("normal_shock_pressure_ratio", normal_shock_pressure_ratio),
    ];
    let mut output = std::io::stdout().lock();
    for (name, function) in functions {
        let _ = black_box(function(black_box(1.4), black_box(2.0)));
        let mut timings = [0.0; 5];
        for timing in &mut timings {
            let start = Instant::now();
            let mut count = 0_u32;
            while start.elapsed().as_millis() < 50 {
                for i in 0..1000_u32 {
                    let mach = 1.0 + f64::from(i % 100) * 0.05;
                    let _ = black_box(function(black_box(1.4), black_box(mach)));
                }
                count += 1000;
            }
            *timing = start.elapsed().as_secs_f64() * 1e9 / f64::from(count);
        }
        timings.sort_by(f64::total_cmp);
        writeln!(
            output,
            "| {name} | f64 | {:.3} |",
            timings.get(2).copied().unwrap_or_default()
        )?;
    }
    Ok(())
}
