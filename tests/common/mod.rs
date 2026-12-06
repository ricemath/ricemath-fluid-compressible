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
//! Shared helper tests exercise parsing, bounds and rejection paths in each test target.

use std::collections::HashMap;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;

use ricemath_fluid_compressible::{Error, Float, Regime, ShockBranch};

/// Extracts a validated value, retaining the diagnostic on failure.
fn checked<T: Default>(result: Result<T, String>) -> T {
    assert!(
        result.is_ok(),
        "{}",
        result.as_ref().err().map_or("", String::as_str)
    );
    result.unwrap_or_default()
}

/// Reads a field after checking its index.
fn field(row: &[String], index: usize) -> &str {
    let value = row.get(index);
    assert!(value.is_some(), "missing fixture field {index}");
    value.map_or("", String::as_str)
}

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
        let text =
            checked(fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display())));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = checked(
            lines
                .next()
                .ok_or_else(|| format!("{name}: no column line")),
        )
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
        checked(
            self.columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| format!("{}: no column {column}", self.name)),
        )
    }

    /// The diagnostic location of a replay row.
    fn location(&self, function: &str, row: &[String], columns: [usize; 4]) -> String {
        let [cg, cb, ca1, ca2] = columns;
        format!(
            "{} {function} gamma={} branch={} a1={} a2={}",
            self.name,
            field(row, cg),
            field(row, cb),
            field(row, ca1),
            field(row, ca2)
        )
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    checked(
        field
            .parse()
            .map_err(|e| format!("bad number {field:?}: {e}")),
    )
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
    assert!(
        matches!(branch, "subsonic" | "supersonic"),
        "not a regime: {branch}"
    );
    if branch == "subsonic" {
        Regime::Subsonic
    } else {
        Regime::Supersonic
    }
}

/// The shock branch of the column `branch` (`weak` or `strong`).
pub(crate) fn shock_branch(branch: &str) -> ShockBranch {
    assert!(
        matches!(branch, "weak" | "strong"),
        "not a shock branch: {branch}"
    );
    if branch == "weak" {
        ShockBranch::Weak
    } else {
        ShockBranch::Strong
    }
}

/// The numeric arguments of a row, in the order of the signature: `gamma`, `a1`, `a2`
/// (each one only when its field is not `-`), rounded to `T` (exact: the f32 file holds
/// f32 values).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    ["gamma", "a1", "a2"]
        .iter()
        .filter_map(|c| opt(field(r, t.col(c))).map(T::from_f64))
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

/// Records an unexpected error outcome with its row location.
fn check_error<T: core::fmt::Debug>(
    error: &str,
    got: &Result<T, Error>,
    at: &str,
    failures: &mut Vec<String>,
) {
    let ok = match error.strip_prefix("InvalidInput:") {
        Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want),
        None => matches!(got, Err(Error::NoValue { .. })),
    };
    if !ok {
        failures.push(format!("{at}: expected {error}, got {got:?}"));
    }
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
pub(crate) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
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
    for r in t.rows.iter().filter(|r| field(r, cf) == function) {
        report.rows += 1;
        let at = t.location(function, r, [cg, cb, ca1, ca2]);
        let got = f(field(r, cb), &args::<T>(&t, r));
        let error = field(r, ce);
        if error != "-" {
            report.error_rows += 1;
            check_error(error, &got, &at, &mut failures);
            continue;
        }
        let o = num(field(r, co));
        let y = match got {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps::<T>() * num(field(r, cs));
        let bound = num(field(r, ck)) * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if !within((y - o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                (y - o).abs()
            ));
        }
        if let Some(x) = opt(field(r, cx)) {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, numpy {x:e}"));
            }
        }
        let direction = field(r, cm);
        if direction != "-" {
            if let Some(&(py, pb)) = last.get(field(r, cg)) {
                report.mono_steps += 1;
                let step = if direction == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {direction}: {py:e} then {y:e}"));
                }
            }
            last.insert(field(r, cg).to_string(), (y, bound));
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    checked(
        writeln!(
            std::io::stderr().lock(),
            "{} {function}: {report:?}",
            t.name
        )
        .map_err(|e| format!("failed printing to stderr: {e}")),
    );
    report
}

/// `|a - b| <= k * eps * |b|` in the type `T` (a helper for the route P tests).
#[cfg(test)]
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_branches_and_bounds() {
        assert_eq!(num("1.5").to_bits(), 1.5_f64.to_bits());
        assert!(num("nan").is_nan());
        assert_eq!(opt("-"), None);
        assert_eq!(opt("inf"), Some(f64::INFINITY));
        assert_eq!(regime("subsonic"), Regime::Subsonic);
        assert_eq!(regime("supersonic"), Regime::Supersonic);
        assert_eq!(shock_branch("weak"), ShockBranch::Weak);
        assert_eq!(shock_branch("strong"), ShockBranch::Strong);
        assert!(close(1.0_f64, 1.0, 0.0));
        assert!(!close(1.0_f32, 2.0, 1.0));
        assert!(!within(f64::NAN, 1.0));
        assert!(within(1.0, 1.0));
        finish("empty", &[]);
    }

    #[test]
    #[should_panic(expected = "no rows of missing_function")]
    fn replay_rejects_unknown_function() {
        replay::<f64, _>("missing_function", |_, _| Ok(0.0));
    }

    #[test]
    #[should_panic(expected = "missing fixture field")]
    fn field_rejects_missing_column() {
        field(&[], 0);
    }
}
