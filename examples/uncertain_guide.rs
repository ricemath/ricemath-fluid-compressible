//! The Rust example of docs/guide/numbers-with-an-uncertainty.md.

#![allow(
    clippy::print_stdout,
    clippy::expect_used,
    clippy::float_cmp,
    reason = "a printed example"
)]

use ricemath_fluid_compressible::uncertain::{Measured, UncertainError};
use ricemath_fluid_compressible::{isentropic_pressure_ratio, isentropic_pressure_ratio_u};

fn main() -> Result<(), UncertainError> {
    let plain = isentropic_pressure_ratio(1.4_f64, 2.0).expect("valid input");
    let result = isentropic_pressure_ratio_u(Measured::exact(1.4_f64), Measured::new(2.0, 0.02)?)?;
    println!("plain     = {plain:.6}");
    println!("value     = {:.6}", result.value);
    println!("std_dev   = {:.6}", result.std_dev);
    println!("same bits = {}", result.value == plain);
    let near = isentropic_pressure_ratio_u(Measured::exact(1.4_f64), Measured::new(0.03, 0.02)?)?;
    match near.warning {
        Some(warning) => println!("warning   = {warning}"),
        None => println!("warning   = none"),
    }
    Ok(())
}
