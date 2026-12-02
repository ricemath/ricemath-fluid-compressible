//! Concurrent fixture calls preserve results and stateless error codes.
#[cfg(test)]
mod tests {
    use ricemath_fluid_compressible_capi::{self as c};
    use std::thread;

    #[derive(Debug)]
    struct Row<'a> {
        function: &'a str,
        branch: &'a str,
        args: Vec<f64>,
    }

    fn rows() -> Vec<Row<'static>> {
        let mut lines = include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split_whitespace().collect();
        let col = |name| columns.iter().position(|&c| c == name).unwrap();
        lines
            .filter_map(|line| {
                let fields: Vec<_> = line.split_whitespace().collect();
                assert_eq!(fields.len(), columns.len());
                let function = fields[col("function")];
                if !matches!(
                    function,
                    "isentropic_mach_from_area_ratio"
                        | "oblique_shock_wave_angle"
                        | "normal_shock_pressure_ratio"
                ) {
                    return None;
                }
                Some(Row {
                    function,
                    branch: fields[col("branch")],
                    args: ["gamma", "a1", "a2"]
                        .iter()
                        .map(|&name| fields[col(name)])
                        .filter(|&field| field != "-")
                        .map(|field| field.parse::<f64>().unwrap())
                        .collect(),
                })
            })
            .collect()
    }

    fn call(row: &Row<'_>) -> (i32, u64) {
        let a = &row.args;
        let code = match row.branch {
            "subsonic" | "weak" | "-" => 0,
            "supersonic" | "strong" => 1,
            other => panic!("invalid branch {other}"),
        };
        let mut out = -123.25_f64;
        let status = match row.function {
            "isentropic_mach_from_area_ratio" => {
                // SAFETY: out is aligned, writable, and exclusively borrowed.
                unsafe {
                    c::rm_comp_isentropic_mach_from_area_ratio(
                        a[0],
                        a[1],
                        code,
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "oblique_shock_wave_angle" => {
                // SAFETY: out is aligned, writable, and exclusively borrowed.
                unsafe {
                    c::rm_comp_oblique_shock_wave_angle(
                        a[0],
                        a[1],
                        a[2],
                        code,
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            "normal_shock_pressure_ratio" => {
                // SAFETY: out is aligned, writable, and exclusively borrowed.
                unsafe {
                    c::rm_comp_normal_shock_pressure_ratio(
                        a[0],
                        a[1],
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                }
            }
            other => panic!("unknown function {other}"),
        };
        (status, out.to_bits())
    }

    #[test]
    fn four_threads_match_serial_fixture_calls() {
        let rows = rows();
        assert!(!rows.is_empty());
        let expected: Vec<_> = rows.iter().map(call).collect();
        let start = std::sync::Barrier::new(4);
        thread::scope(|scope| {
            for worker in 0..4 {
                let (rows, expected, start) = (&rows, &expected, &start);
                scope.spawn(move || {
                    start.wait();
                    for _ in 0..5 {
                        for offset in 0..rows.len() {
                            let i = (worker * rows.len() / 4 + offset) % rows.len();
                            assert_eq!(
                                call(&rows[i]),
                                expected[i],
                                "worker {worker}, row {i}: {:?}",
                                rows[i]
                            );
                        }
                    }
                });
            }
        });
    }
    #[test]
    fn code_survives_thread_exit_and_another_failure() {
        let code = thread::spawn(|| {
            let mut value = -123.0;
            // SAFETY: value is valid exclusive scalar storage.
            unsafe {
                c::rm_comp_isentropic_pressure_ratio(
                    1.4,
                    -1.0,
                    &raw mut value,
                    core::ptr::null_mut(),
                )
            }
        })
        .join()
        .unwrap();
        thread::spawn(move || {
            let mut value = -123.0;
            // SAFETY: value is valid exclusive scalar storage.
            let other = unsafe {
                c::rm_comp_isentropic_pressure_ratio(
                    1.0,
                    2.0,
                    &raw mut value,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(other, 257);
            assert_eq!(c::rm_comp_error_kind(code), 1);
            // SAFETY: the returned name is static and NUL terminated.
            let name = unsafe { std::ffi::CStr::from_ptr(c::rm_comp_error_kind_name(code)) };
            assert_eq!(name, c"invalid_input");
            assert_eq!((code >> 8) - 1, 1);
        })
        .join()
        .unwrap();
    }
}
