//! Prints the native results of the X28 functions for `wasm/tests/x28.mjs`. One line per call:
//! `R`, type, function number, branch, argument bits, status, result bits (tab separated).
use ricemath_fluid_compressible::{Float, ShockBranch};
use ricemath_fluid_compressible_capi::{error_status, x28};
use std::io::{self, Write};

const G: f64 = 1.4;

fn bits(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn line<T: Float>(
    stdout: &mut impl Write,
    kind: &str,
    function: u32,
    branch: i32,
    args: &[f64],
) -> io::Result<()> {
    let typed: Vec<T> = args.iter().map(|v| T::from_f64(*v)).collect();
    let shock = if branch == 0 {
        ShockBranch::Weak
    } else {
        ShockBranch::Strong
    };
    let (status, results) = match x28::call_by_number(function, shock, &typed) {
        Ok(out) => (
            0,
            out.values
                .iter()
                .take(out.count)
                .map(|v| v.to_f64())
                .collect(),
        ),
        Err(e) => (error_status(&e), Vec::new()),
    };
    writeln!(
        stdout,
        "R\t{kind}\t{function}\t{branch}\t{}\t{status}\t{}",
        bits(args),
        bits(&results)
    )
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    // Function number and arguments; the last three calls fail.
    let calls: [(u32, &[f64]); 16] = [
        (0, &[G, 3.0, 0.6]),
        (0, &[G, 1.5, 0.9]),
        (1, &[G, 3.0]),
        (2, &[G, 3.0, 0.3]),
        (3, &[G, 2.0, 0.9]),
        (4, &[G, 2.0, 0.9]),
        (5, &[G, 3.0, 0.5]),
        (6, &[G, 2.0]),
        (7, &[G, 3056.0, 1000.0]),
        (8, &[G, 3056.0, 2000.0, 1000.0]),
        (9, &[G, 3056.0, 2000.0, 1000.0]),
        (10, &[G, 3056.0, 3.0, 300.0]),
        (10, &[G, 3056.0, 6.0, 300.0]),
        (3, &[1.0, 2.0, 0.9]),
        (2, &[G, 1.5, 1.4]),
        (7, &[G, -1.0, 1000.0]),
    ];
    let mut count = 0;
    for (function, args) in calls {
        for branch in [0, 1] {
            line::<f64>(&mut stdout, "f64", function, branch, args)?;
            line::<f32>(&mut stdout, "f32", function, branch, args)?;
            count += 2;
        }
    }
    writeln!(stdout, "END {count}")
}
