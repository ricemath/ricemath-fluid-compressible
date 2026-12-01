//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|branch, args|`: `branch` is the text of the
//! column `branch` (`-`, `subsonic`, `supersonic`, `weak`, `strong`; [`regime`] and
//! [`shock_branch`] turn it into the enum) and `args` holds the numeric arguments of the row
//! in the order of the signature: `gamma` (when the column is not `-`), then `a1` and `a2`
//! (when not `-`). Example: `|_, a| isentropic_area_ratio(a[0], a[1])`.
//!
//! Items here are used by some test files and not by others, so dead-code warnings are
//! switched off for this module only.
#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_fluid_compressible::{Error, Float, Regime, ShockBranch};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The regime of the column `branch` (`subsonic` or `supersonic`).
pub(crate) fn regime(branch: &str) -> Regime {
    match branch {
        "subsonic" => Regime::Subsonic,
        "supersonic" => Regime::Supersonic,
        other => panic!("not a regime: {other}"),
    }
}

/// The shock branch of the column `branch` (`weak` or `strong`).
pub(crate) fn shock_branch(branch: &str) -> ShockBranch {
    match branch {
        "weak" => ShockBranch::Weak,
        "strong" => ShockBranch::Strong,
        other => panic!("not a shock branch: {other}"),
    }
}

/// The numeric arguments of a row, in the order of the signature: `gamma`, `a1`, `a2`
/// (each one only when its field is not `-`), rounded to `T` (exact: the f32 file holds
/// f32 values).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    ["gamma", "a1", "a2"]
        .iter()
        .filter_map(|c| opt(&r[t.col(c)]).map(T::from_f64))
        .collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub error_rows: usize,
    /// The rows with a route X value.
    pub x_rows: usize,
    /// The steps of the monotonic check.
    pub mono_steps: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub worst: f64,
}

/// Replays every row of `function` through `f(branch, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up` or `down`): over the rows of one `gamma` in the order of
///   the file (rising Mach number), no step against the direction larger than
///   `2 * k * eps * scale` (the larger bound of the two rows).
pub(crate) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(function: &str, f: F) -> Report {
    let t = Table::read::<T>();
    let (cf, cg, cb, ca1, ca2) = (
        t.col("function"),
        t.col("gamma"),
        t.col("branch"),
        t.col("a1"),
        t.col("a2"),
    );
    let (ce, co, cs, ck, cx, cm) = (
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
        t.col("mono"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let at = format!(
            "{} {function} gamma={} branch={} a1={} a2={}",
            t.name, r[cg], r[cb], r[ca1], r[ca2]
        );
        let got = f(&r[cb], &args::<T>(&t, r));
        let error = r[ce].as_str();
        if error != "-" {
            report.error_rows += 1;
            let ok = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let o = num(&r[co]);
        let y = match got {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps::<T>() * num(&r[cs]);
        let bound = num(&r[ck]) * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if !within((y - o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                (y - o).abs()
            ));
        }
        if let Some(x) = opt(&r[cx]) {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, numpy {x:e}"));
            }
        }
        let direction = r[cm].as_str();
        if direction != "-" {
            if let Some(&(py, pb)) = last.get(&r[cg]) {
                report.mono_steps += 1;
                let step = if direction == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {direction}: {py:e} then {y:e}"));
                }
            }
            last.insert(r[cg].clone(), (y, bound));
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// `|a - b| <= k * eps * |b|` in the type `T` (a helper for the route P tests).
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs(),
    )
}
