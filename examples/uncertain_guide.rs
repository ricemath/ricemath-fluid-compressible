//! The Rust example of docs/guide/numbers-with-an-uncertainty.md.

use std::io::Write;

use ricemath_fluid_compressible::uncertain::Measured;
use ricemath_fluid_compressible::{isentropic_pressure_ratio, isentropic_pressure_ratio_u};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();
    let plain = isentropic_pressure_ratio(1.4_f64, 2.0)?;
    let result = isentropic_pressure_ratio_u(Measured::exact(1.4_f64), Measured::new(2.0, 0.02)?)?;
    writeln!(out, "plain     = {plain:.6}")?;
    writeln!(out, "value     = {:.6}", result.value)?;
    writeln!(out, "std_dev   = {:.6}", result.std_dev)?;
    writeln!(
        out,
        "same bits = {}",
        result.value.to_bits() == plain.to_bits()
    )?;
    let near = isentropic_pressure_ratio_u(Measured::exact(1.4_f64), Measured::new(0.03, 0.02)?)?;
    match near.warning {
        Some(warning) => writeln!(out, "warning   = {warning}")?,
        None => writeln!(out, "warning   = none")?,
    }
    Ok(())
}
