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

    fn dirty() -> c::RmCompErrorDetail {
        c::RmCompErrorDetail {
            code: -1,
            set: 31,
            expected: 7,
            found: 7,
            index: 7,
            expected_value: 7.0,
            found_value: 7.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }
    fn text(bytes: &[core::ffi::c_char]) -> String {
        let end = bytes.iter().position(|&b| b == 0).unwrap();
        String::from_utf8(bytes[..end].iter().map(|b| b.to_ne_bytes()[0]).collect()).unwrap()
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

    fn call(row: &Row<'_>) -> (i32, u64, c::RmCompErrorDetail) {
        let mut detail = dirty();
        let a = &row.args;
        let code = match row.branch {
            "subsonic" | "weak" | "-" => 0,
            "supersonic" | "strong" => 1,
            other => panic!("invalid branch {other}"),
        };
        let mut out = -123.25_f64;
        let status = match row.function {
            "isentropic_mach_from_area_ratio" => {
                // SAFETY: out and detail are aligned, writable, exclusive and distinct.
                unsafe {
                    c::rm_comp_isentropic_mach_from_area_ratio(
                        a[0],
                        a[1],
                        code,
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            }
            "oblique_shock_wave_angle" => {
                // SAFETY: out and detail are aligned, writable, exclusive and distinct.
                unsafe {
                    c::rm_comp_oblique_shock_wave_angle(
                        a[0],
                        a[1],
                        a[2],
                        code,
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            }
            "normal_shock_pressure_ratio" => {
                // SAFETY: out and detail are aligned, writable, exclusive and distinct.
                unsafe {
                    c::rm_comp_normal_shock_pressure_ratio(
                        a[0],
                        a[1],
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            }
            other => panic!("unknown function {other}"),
        };
        (status, out.to_bits(), detail)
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
        let (code, detail) = thread::spawn(|| {
            let mut value = -123.0;
            let mut detail = dirty();
            // SAFETY: value and detail are valid, exclusive and distinct.
            let code = unsafe {
                c::rm_comp_isentropic_pressure_ratio(1.4, -1.0, &raw mut value, &raw mut detail)
            };
            (code, detail)
        })
        .join()
        .unwrap();
        thread::spawn(move || {
            let mut value = -123.0;
            let mut other_detail = dirty();
            // SAFETY: value and other_detail are valid, exclusive and distinct.
            let other = unsafe {
                c::rm_comp_isentropic_pressure_ratio(
                    1.0,
                    2.0,
                    &raw mut value,
                    &raw mut other_detail,
                )
            };
            assert_eq!(other, 257);
            assert_eq!(other_detail.code, 257);
            assert_eq!(text(&other_detail.field), "gamma");
            assert_eq!(
                text(&other_detail.reason),
                "must be finite and greater than 1"
            );
            assert_eq!(detail.code, code);
            assert_eq!(text(&detail.field), "mach");
            assert_eq!(text(&detail.reason), "must be finite and at least 0");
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
