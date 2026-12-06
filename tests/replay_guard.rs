//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the properties of the fixtures hold for exact data, for
//! every function of the plan.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use std::collections::HashMap;

use common::{Table, num, opt};
use ricemath_fluid_compressible::isentropic::{
    isentropic_area_ratio, isentropic_pressure_ratio, isentropic_temperature_ratio,
};
use ricemath_fluid_compressible::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("isentropic_pressure_ratio", |_, a| {
        isentropic_pressure_ratio(a[0], a[1]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("isentropic_area_ratio", |_, a| {
        isentropic_area_ratio(a[0], a[1]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("isentropic_temperature_ratio", |_, a| {
        isentropic_temperature_ratio(a[0], a[1].abs())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("isentropic_temperature_ratio", |_, a| {
        isentropic_temperature_ratio(a[0], a[1]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_where_there_is_none() {
    common::replay::<f32, _>(
        "isentropic_pressure_ratio",
        |_, a| match isentropic_pressure_ratio(a[0], a[1]) {
            Err(Error::NoValue { .. }) => Ok(1.0),
            other => other,
        },
    );
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_error_where_there_is_a_value() {
    common::replay::<f64, _>("isentropic_area_ratio", |_, a| {
        if a[1] > 1e7 {
            Err(Error::NoConvergence { reason: "test" })
        } else {
            isentropic_area_ratio(a[0], a[1])
        }
    });
}

/// The textbook power form loses about 1 / (gamma - 1) units in the last place: the fixture
/// rows of gamma near 1 reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_power_form_near_gamma_one() {
    common::replay::<f64, _>("isentropic_pressure_ratio", |_, a| {
        let (g, m) = (a[0], a[1]);
        isentropic_pressure_ratio(g, m)?;
        Ok((1.0 + (g - 1.0) / 2.0 * m * m).powf(g / (g - 1.0)))
    });
}

/// The fixture result of each row, by (function, branch, bits of the arguments).
struct Oracle {
    map: HashMap<(String, String, Vec<u64>), Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, b, e, o) = (
            t.col("function"),
            t.col("branch"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&t, r)
                .iter()
                .map(|v| v.to_f64().to_bits())
                .collect();
            let want = match opt(&r[o]) {
                Some(v) => Ok(v),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), r[b].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, branch: &str, args: &[T]) -> Result<T, Error> {
        let key = (
            function.to_string(),
            branch.to_string(),
            args.iter().map(|v| v.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(v)) => Ok(T::from_f64(*v)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let (mut rows, mut error_rows) = (0, 0);
    for function in &names {
        let r = common::replay::<T, _>(function, |b, a| oracle.get(function, b, a));
        rows += r.rows;
        error_rows += r.error_rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows, error_rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows, _) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 50);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows, _) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 50);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    for c in ["gamma", "a1", "a2"] {
        let i = t.col(c);
        for r in &t.rows {
            if let Some(v) = opt(&r[i]) {
                let rounded = r[i].parse::<f32>().unwrap();
                assert!(
                    v.is_nan() || f64::from(rounded).to_bits() == v.to_bits(),
                    "{c} {v}"
                );
            }
        }
    }
    assert_eq!(num("1.5"), 1.5);
}
