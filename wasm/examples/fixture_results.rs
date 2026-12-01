//! Native replay of every fixture row through the call of the `WebAssembly` crate.
//!
//! Each row is checked with the route O rule of `tests/common/mod.rs`. Stdout gets one line for
//! each row for `wasm/tests/replay.mjs`, which compares the bits of the module with these:
//! `R`, type, function, branch code, argument bits, status, result bits, invalid input name
//! (tab-separated). The last line is `END <count>`. Failed rows go to stderr, exit code 1.

use core::{fmt::Write as _, str::FromStr};
use std::{
    io::{self, Write as _},
    process::ExitCode,
};

use ricemath_fluid_compressible::{Error, Float};
use ricemath_fluid_compressible_capi::error_status;
use ricemath_fluid_compressible_wasm::{FUNCTION_NAMES, Fault, call};

/// The columns that the replay reads.
const COLUMNS: [&str; 9] = [
    "function", "gamma", "branch", "a1", "a2", "error", "o", "scale", "k",
];

/// What the replay of both files collected.
#[derive(Default)]
struct Run {
    lines: String,
    count: usize,
    failures: Vec<String>,
}

fn number<N: FromStr>(field: &str) -> Result<N, String> {
    field.parse().map_err(|_| format!("bad number {field:?}"))
}

fn hex(value: f64) -> String {
    format!("{:016x}", value.to_bits())
}

/// Checks one row (fields in the order of [`COLUMNS`]) and adds its line.
fn row<T: Float>(
    run: &mut Run,
    kind: &str,
    eps: f64,
    fields: [&str; 9],
) -> Result<(), String> {
    let [function, gamma, branch, a1, a2, error, o, scale, k] = fields;
    let index = FUNCTION_NAMES
        .iter()
        .position(|name| name.to_str() == Ok(function))
        .and_then(|i| u32::try_from(i).ok())
        .ok_or_else(|| format!("unknown function {function}"))?;
    let code = match branch {
        "subsonic" | "weak" => 0,
        "supersonic" | "strong" => 1,
        "-" => -1,
        other => return Err(format!("unknown branch {other}")),
    };
    let args = [gamma, a1, a2]
        .into_iter()
        .filter(|field| *field != "-")
        .map(number::<f64>)
        .collect::<Result<Vec<_>, _>>()?;
    let got = call::<T>(index, code, &args);
    let ok = match (error, got) {
        ("-", Ok(y)) => {
            let bound = number::<f64>(k)? * eps * number::<f64>(scale)?;
            (y - number::<f64>(o)?).abs() <= bound
        }
        ("NoValue", Err(Fault::Core(Error::NoValue { .. }))) => true,
        (want, Err(Fault::Core(Error::InvalidInput { name, .. }))) => {
            want.strip_prefix("InvalidInput:") == Some(name)
        }
        _ => false,
    };
    let at = format!("{kind} {function} gamma={gamma} branch={branch} a1={a1} a2={a2}");
    if !ok {
        run.failures.push(format!("{at}: expected {error} {o}, got {got:?}"));
    }
    let (status, result, input) = match got {
        Ok(y) => (0, hex(y), "-"),
        Err(Fault::Core(e)) => {
            let input = match e {
                Error::InvalidInput { name, .. } => name,
                _ => "-",
            };
            (error_status(&e), "-".to_string(), input)
        }
        Err(Fault::BadCall(text)) => return Err(format!("{at}: bad call: {text}")),
    };
    let bits: Vec<String> = args.into_iter().map(hex).collect();
    let bits = bits.join(",");
    run.count += 1;
    writeln!(
        run.lines,
        "R\t{kind}\t{function}\t{code}\t{bits}\t{status}\t{result}\t{input}"
    )
    .map_err(|e| e.to_string())
}

/// Replays one fixture file, with the columns found by their names.
fn replay<T: Float>(run: &mut Run, kind: &str, eps: f64, text: &str) -> Result<usize, String> {
    let before = run.count;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().ok_or("no column line")?.split('\t').collect();
    let mut at = [0; 9];
    for (slot, wanted) in at.iter_mut().zip(COLUMNS) {
        *slot = columns
            .iter()
            .position(|c| *c == wanted)
            .ok_or_else(|| format!("no column {wanted}"))?;
    }
    for line in lines {
        let all: Vec<&str> = line.split('\t').collect();
        if all.len() != columns.len() {
            return Err(format!("bad row {line:?}"));
        }
        let fields = at.map(|i| all.get(i).copied().unwrap_or_default());
        row::<T>(run, kind, eps, fields)?;
    }
    Ok(run.count - before)
}

fn work() -> Result<bool, String> {
    let mut run = Run::default();
    let double = include_str!("../../tests/fixtures/values.tsv");
    let single = include_str!("../../tests/fixtures/values_f32.tsv");
    let rows64 = replay::<f64>(&mut run, "f64", f64::EPSILON, double)?;
    let rows32 = replay::<f32>(&mut run, "f32", f64::from(f32::EPSILON), single)?;
    assert_eq!((rows64, rows32), (6653, 6609), "row counts of the fixtures");
    let mut out = io::stdout().lock();
    write!(out, "{}END {}\n", run.lines, run.count).map_err(|e| e.to_string())?;
    let mut err = io::stderr().lock();
    for failure in &run.failures {
        writeln!(err, "{failure}").map_err(|e| e.to_string())?;
    }
    Ok(run.failures.is_empty())
}

fn main() -> ExitCode {
    match work() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(text) => {
            // A failed write of the message leaves the exit code as the report.
            let _ = writeln!(io::stderr(), "fixture_results: {text}");
            ExitCode::FAILURE
        }
    }
}
