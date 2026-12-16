//! Prints the native results of the X28 functions for `wasm/tests/x28.mjs`, one line per call:
//! type, function number, branch, arguments, status, result bits (tab separated).
use ricemath_fluid_compressible::{Float, ShockBranch};
use ricemath_fluid_compressible_capi::{branch_from_code, error_status, x28};
use std::io::{self, Write};

fn line<T: Float>(kind: &str, n: u32, branch: i32, args: &[f64]) -> io::Result<()> {
    let typed: Vec<T> = args.iter().map(|v| T::from_f64(*v)).collect();
    let shock = branch_from_code(branch).unwrap_or(ShockBranch::Weak);
    let (status, results) = match x28::call_by_number(n, shock, &typed) {
        Ok((values, count)) => {
            let bits = values.iter().take(count);
            let bits = bits.map(|v| format!("{:016x}", v.to_f64().to_bits()));
            (0, bits.collect::<Vec<_>>().join(","))
        }
        Err(e) => (error_status(&e), String::new()),
    };
    let args = args.iter().map(ToString::to_string);
    let args = args.collect::<Vec<_>>().join(",");
    #[rustfmt::skip]
    return writeln!(io::stdout(), "{kind}\t{n}\t{branch}\t{args}\t{status}\t{results}");
}

#[rustfmt::skip]
fn main() -> io::Result<()> {
    let g = 1.4;
    // Function number and arguments; the last three calls fail.
    let calls: [(u32, &[f64]); 15] = [
        (0, &[g, 3.0, 0.6]), (1, &[g, 3.0]), (2, &[g, 3.0, 0.3]), (3, &[g, 2.0, 0.9]),
        (4, &[g, 2.0, 0.9]), (5, &[g, 3.0, 0.5]), (6, &[g, 2.0]), (7, &[g, 3056.0, 1000.0]),
        (8, &[g, 3056.0, 2000.0, 1000.0]), (9, &[g, 3056.0, 2000.0, 1000.0]),
        (10, &[g, 3056.0, 3.0, 300.0]), (10, &[g, 3056.0, 6.0, 300.0]),
        (3, &[1.0, 2.0, 0.9]), (2, &[g, 1.5, 1.4]), (7, &[g, -1.0, 1000.0]),
    ];
    for (n, args) in calls {
        for branch in [0, 1] {
            line::<f64>("f64", n, branch, args)?;
            line::<f32>("f32", n, branch, args)?;
        }
    }
    Ok(())
}
