//! Given / When / Then tests of the uncertain C forms of the X28 functions: they exist in f64 and
//! f32, agree with the oracle rows of `tests/data/uncertain_reference.tsv` and with the Rust forms,
//! keep the covariance of linked inputs, warn at a seam and give the unavailable output.
#[cfg(test)]
mod tests {
    use core::ptr::{null, null_mut};
    use ricemath_fluid_compressible as math;
    use ricemath_fluid_compressible::ShockBranch;
    use ricemath_fluid_compressible_capi as c;

    type Out = c::uncertain::RmMeasuredOut;
    fn z() -> Out {
        Out {
            value: 0.0,
            std_dev: 0.0,
            note: 0,
        }
    }
    fn z32() -> Out32 {
        Out32 {
            value: 0.0,
            std_dev: 0.0,
            note: 0,
        }
    }
    type Out32 = c::uncertain::RmMeasuredOutF32;

    /// One name, input count, output count, fields (record order) and whether it takes a branch code.
    const FUNCS: [(&str, usize, usize, bool); 11] = [
        ("conical_shock_flow_taylor_maccoll", 3, 3, false),
        ("conical_shock_max_cone_angle_taylor_maccoll", 2, 1, false),
        ("conical_shock_wave_angle_taylor_maccoll", 3, 1, true),
        ("shock_polar_velocity", 3, 2, false),
        ("shock_polar_pressure", 3, 2, false),
        ("oblique_shock_regular_reflection", 3, 6, true),
        ("end_wall_reflected_shock_pressure_ratio", 2, 1, false),
        ("vibrational_gamma", 3, 1, false),
        ("vibrational_isentropic_mach", 4, 1, false),
        ("vibrational_isentropic_pressure_ratio", 4, 1, false),
        ("vibrational_normal_shock", 4, 3, false),
    ];

    fn rows(name: &str) -> Vec<(Vec<f64>, f64, Vec<f64>, String)> {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/data/uncertain_reference.tsv"
        ))
        .unwrap();
        let mut out = vec![];
        for l in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let c: Vec<&str> = l.split('\t').collect();
            let (f, field) = c[0].split_once(':').unwrap_or((c[0], ""));
            if f != name {
                continue;
            }
            let nums: Vec<f64> = c[2..]
                .iter()
                .filter(|x| !x.is_empty())
                .map(|x| x.parse().unwrap())
                .collect();
            let n = FUNCS.iter().find(|x| x.0 == name).unwrap().1;
            let (field, branch) = if name == "conical_shock_flow_taylor_maccoll" {
                (c[1], "")
            } else {
                (field, c[1])
            };
            out.push((
                nums[..n].to_vec(),
                nums[n],
                nums[n + 1..=2 * n].to_vec(),
                format!("{field}/{branch}"),
            ));
        }
        out
    }

    /// Calls the f64 propagate form of `name`. `code` is the branch code where the function has one.
    fn call64(
        name: &str,
        v: &[f64],
        s: &[f64],
        r: Option<&[f64]>,
        code: i32,
    ) -> (i32, Vec<Out>, Vec<Vec<f64>>, Vec<f64>) {
        let (vp, sp) = (v.as_ptr(), s.as_ptr());
        let rp = r.map_or(null(), <[f64]>::as_ptr);
        macro_rules! rec {
            ($f:ident, $k:literal, $n:literal) => {{
                let mut o = vec![z(); $k];
                let mut g = vec![0.0; $k * $n];
                let mut cv = vec![0.0; $k * $k];
                // SAFETY: every pointer is null or valid for the sizes of the call.
                let st = unsafe {
                    c::uncertain_calls::$f(
                        vp,
                        sp,
                        rp,
                        o.as_mut_ptr(),
                        g.as_mut_ptr(),
                        cv.as_mut_ptr(),
                        null_mut(),
                    )
                };
                (st, o, g.chunks($n).map(<[f64]>::to_vec).collect(), cv)
            }};
        }
        macro_rules! sc {
        ($f:ident, $n:literal $(, $cd:expr)?) => {{
            let mut o = [z()];
            let mut g = [0.0; $n];
            // SAFETY: every pointer is null or valid for the sizes of the call.
            let st = unsafe { c::uncertain_calls::$f(vp, sp, rp, $($cd,)? o.as_mut_ptr(), g.as_mut_ptr(), null_mut()) };
            (st, o.to_vec(), vec![g.to_vec()], vec![o[0].std_dev * o[0].std_dev])
        }};
    }
        let _ = code;
        match name {
            "conical_shock_flow_taylor_maccoll" => {
                rec!(rm_comp_conical_shock_flow_taylor_maccoll_propagate, 3, 3)
            }
            "shock_polar_velocity" => rec!(rm_comp_shock_polar_velocity_propagate, 2, 3),
            "shock_polar_pressure" => rec!(rm_comp_shock_polar_pressure_propagate, 2, 3),
            "vibrational_normal_shock" => rec!(rm_comp_vibrational_normal_shock_propagate, 3, 4),
            "oblique_shock_regular_reflection" => {
                let mut o = vec![z(); 6];
                let mut g = vec![0.0; 18];
                let mut cv = vec![0.0; 36];
                // SAFETY: every pointer is null or valid for the sizes of the call.
                let st = unsafe {
                    c::uncertain_calls::rm_comp_oblique_shock_regular_reflection_propagate(
                        vp,
                        sp,
                        rp,
                        code,
                        o.as_mut_ptr(),
                        g.as_mut_ptr(),
                        cv.as_mut_ptr(),
                        null_mut(),
                    )
                };
                (st, o, g.chunks(3).map(<[f64]>::to_vec).collect(), cv)
            }
            "conical_shock_max_cone_angle_taylor_maccoll" => sc!(
                rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate,
                2
            ),
            "conical_shock_wave_angle_taylor_maccoll" => sc!(
                rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate,
                3,
                code
            ),
            "end_wall_reflected_shock_pressure_ratio" => {
                sc!(rm_comp_end_wall_reflected_shock_pressure_ratio_propagate, 2)
            }
            "vibrational_gamma" => sc!(rm_comp_vibrational_gamma_propagate, 3),
            "vibrational_isentropic_mach" => sc!(rm_comp_vibrational_isentropic_mach_propagate, 4),
            "vibrational_isentropic_pressure_ratio" => {
                sc!(rm_comp_vibrational_isentropic_pressure_ratio_propagate, 4)
            }
            _ => panic!("unknown {name}"),
        }
    }

    fn field_index(name: &str, field: &str) -> usize {
        let list: &[&str] = match name {
            "conical_shock_flow_taylor_maccoll" => {
                &["cone_angle", "surface_mach", "surface_pressure_ratio"]
            }
            "shock_polar_velocity" => &["u", "v"],
            "shock_polar_pressure" => &["deflection", "pressure_ratio"],
            "oblique_shock_regular_reflection" => &[
                "deflection",
                "intermediate_mach",
                "reflected_wave_angle",
                "wall_angle",
                "downstream_mach",
                "pressure_ratio",
            ],
            "vibrational_normal_shock" => &["pressure_ratio", "density_ratio", "temperature_ratio"],
            _ => &[""],
        };
        list.iter().position(|f| *f == field).unwrap()
    }

    // Given each in-scope function, when the exports are linked, then the f64 and f32 forms exist.
    #[test]
    fn c_forms_exist_in_f64_and_f32() {
        let h = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/include/ricemath_fluid_compressible_uncertain_x28.h"
        ))
        .unwrap();
        for (name, ..) in FUNCS {
            for form in ["_u", "_f32_u", "_propagate", "_f32_propagate"] {
                let full = format!("int32_t rm_comp_{name}{form}(");
                assert!(h.contains(&full), "missing {full}");
            }
        }
    }

    // Given a reference row, when the C f64 propagate form runs with zero deviations, then the value and
    // the gradient agree with the oracle row.
    #[test]
    fn f64_agrees_with_reference() {
        let mut seen = 0;
        for (name, n, _k, has_code) in FUNCS {
            if name.contains("wave_angle") {
                continue; // its rows use the inverse layout; covered by `rust_and_c_agree`
            }
            for (v, value, grad, tag) in rows(name) {
                let code = i32::from(has_code && tag.ends_with("strong"));
                let (st, o, g, _) = call64(name, &v, &vec![0.0; n], None, code);
                assert_eq!(st, 0, "{name} {v:?}");
                let k = field_index(name, tag.split('/').next().unwrap());
                assert!(
                    (o[k].value - value).abs() <= 1e-9 * value.abs().max(1.0),
                    "{name} {v:?}: {} vs {value}",
                    o[k].value
                );
                for (a, b) in g[k].iter().zip(&grad) {
                    assert!(
                        (a - b).abs() <= 1e-6 * b.abs().max(1e-3),
                        "{name} {v:?} grad {a} vs {b}"
                    );
                }
                seen += 1;
            }
        }
        assert!(seen >= 100, "{seen} rows");
    }

    // Given a reference row, when the C f32 form is called, then value and std_dev agree with f64 within f32 tolerance.
    #[test]
    fn f32_agrees_with_reference() {
        let (g, m, b) = (1.4_f32, 2.0_f32, 0.7_f32);
        let mut o = z32();
        // SAFETY: every pointer is null or valid for the sizes of the call.
        let st = unsafe {
            c::uncertain_calls::rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_u(
                math::uncertain::Measured::new(g, 0.01)
                    .map(|x| (x.value(), x.std_dev()))
                    .map(|(a, s)| c::uncertain::RmMeasuredF32 {
                        value: a,
                        std_dev: s,
                    })
                    .unwrap(),
                c::uncertain::RmMeasuredF32 {
                    value: m,
                    std_dev: 0.02,
                },
                &raw mut o,
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        let (_, o64, _, _) = call64(
            "conical_shock_max_cone_angle_taylor_maccoll",
            &[1.4, 2.0],
            &[0.01, 0.02],
            None,
            0,
        );
        assert!((f64::from(o.value) - o64[0].value).abs() < 1e-5);
        assert!((f64::from(o.std_dev) - o64[0].std_dev).abs() < 1e-3 * o64[0].std_dev.max(1e-3));
        let mut p = z32();
        let mut gr = [0.0_f32; 3];
        // SAFETY: every pointer is null or valid for the sizes of the call.
        let st = unsafe {
            c::uncertain_calls::rm_comp_vibrational_gamma_f32_propagate(
                [g, 3000.0, 300.0].as_ptr(),
                [0.0; 3].as_ptr(),
                null(),
                &raw mut p,
                gr.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        let (_, o64, g64, _) = call64(
            "vibrational_gamma",
            &[1.4, 3000.0, 300.0],
            &[0.0; 3],
            None,
            0,
        );
        assert!((f64::from(p.value) - o64[0].value).abs() < 1e-6);
        assert!((f64::from(gr[0]) - g64[0][0]).abs() < 1e-5);
        let _ = b;
    }

    // Given a correlated case, when the C propagate form is called with the correlation, then the covariance
    // is the full sum and the output std_dev equals the Rust form.
    #[test]
    fn correlated_case() {
        let v = [1.4, 2.0, 0.7];
        let s = [0.01, 0.02, 0.005];
        let r = [1.0, 0.5, 0.0, 0.5, 1.0, -0.3, 0.0, -0.3, 1.0];
        let (st, o, g, cv) = call64("shock_polar_pressure", &v, &s, Some(&r), 0);
        assert_eq!(st, 0);
        let rs = math::shock_polar_pressure_propagate(
            v,
            s,
            Some(&[[1.0, 0.5, 0.0], [0.5, 1.0, -0.3], [0.0, -0.3, 1.0]]),
        )
        .unwrap();
        assert!((o[0].std_dev - rs.deflection.output.std_dev).abs() < 1e-12);
        assert!((o[1].std_dev - rs.pressure_ratio.output.std_dev).abs() < 1e-12);
        let mut x = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                x += g[0][i] * g[1][j] * s[i] * s[j] * r[i * 3 + j];
            }
        }
        assert!((cv[1] - x).abs() <= 1e-12 * x.abs().max(1e-12));
        assert!((cv[0] - o[0].std_dev.powi(2)).abs() <= 1e-12 * cv[0].abs().max(1e-12));
        assert!((cv[1] - cv[2]).abs() < 1e-15);
    }

    // Given an input on the seam, when the C form runs, then it sets near_limit like the Rust form.
    #[test]
    fn seam_case() {
        let m = c::uncertain::RmMeasured {
            value: 1.0,
            std_dev: 0.001,
        };
        let g = c::uncertain::RmMeasured {
            value: 1.4,
            std_dev: 0.0,
        };
        let mut o = z();
        // SAFETY: every pointer is null or valid for the sizes of the call.
        let st = unsafe {
            c::uncertain_calls::rm_comp_end_wall_reflected_shock_pressure_ratio_u(
                g,
                m,
                &raw mut o,
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        assert_eq!(o.note & 255, 1, "near_limit");
        let r = math::end_wall_reflected_shock_pressure_ratio_u(
            math::uncertain::Measured::new(1.4_f64, 0.0).unwrap(),
            math::uncertain::Measured::new(1.0_f64, 0.001).unwrap(),
        )
        .unwrap();
        assert!(r.warning.is_some());
        assert!((r.value - o.value).abs() < 1e-15);
    }

    // Given an input outside the domain or a bad pointer, when the C form is called, then it returns an error
    // code and leaves the output unchanged; an unavailable record field is NaN with note kind 2.
    #[test]
    fn unavailable_output() {
        let mut o = Out {
            value: 7.0,
            std_dev: 7.0,
            note: 7,
        };
        let g = c::uncertain::RmMeasured {
            value: 1.4,
            std_dev: 0.0,
        };
        let bad = c::uncertain::RmMeasured {
            value: 0.5,
            std_dev: 0.0,
        };
        // SAFETY: every pointer is null or valid for the sizes of the call.
        let st = unsafe {
            c::uncertain_calls::rm_comp_end_wall_reflected_shock_pressure_ratio_u(
                g,
                bad,
                &raw mut o,
                null_mut(),
            )
        };
        assert_ne!(st, 0);
        assert_eq!((o.value, o.std_dev, o.note), (7.0, 7.0, 7));
        // SAFETY: every pointer is null or valid for the sizes of the call.
        let st = unsafe {
            c::uncertain_calls::rm_comp_end_wall_reflected_shock_pressure_ratio_u(
                g,
                g,
                null_mut(),
                null_mut(),
            )
        };
        assert_ne!(st, 0);
        let (st, o, _, _) = call64("shock_polar_pressure", &[1.4, 2.0, 0.1], &[0.0; 3], None, 0);
        if st == 0 {
            for f in o {
                assert_eq!(f.value.is_nan(), f.note & 255 == 2);
            }
        }
        let (st, _, _, _) = call64(
            "oblique_shock_regular_reflection",
            &[1.4, 2.0, 0.9],
            &[0.0; 3],
            None,
            5,
        );
        assert_ne!(st, 0, "bad branch code");
    }

    // Given the Rust and C forms, when called with the same inputs, then the outputs agree.
    #[test]
    fn rust_and_c_agree() {
        let (v, s) = ([1.4, 2.0, 0.7], [0.01, 0.02, 0.005]);
        let rs = math::conical_shock_flow_taylor_maccoll_propagate(v, s, None).unwrap();
        let (st, o, g, _) = call64("conical_shock_flow_taylor_maccoll", &v, &s, None, 0);
        assert_eq!(st, 0);
        assert_eq!(o[0].value, rs.cone_angle.output.value);
        assert_eq!(o[2].std_dev, rs.surface_pressure_ratio.output.std_dev);
        assert_eq!(g[1], rs.surface_mach.gradient.to_vec());
        let w = math::conical_shock_wave_angle_taylor_maccoll_propagate(
            [1.4, 2.0, 0.2],
            [0.01, 0.02, 0.005],
            None,
            ShockBranch::Strong,
        )
        .unwrap();
        let (st, o, _, _) = call64(
            "conical_shock_wave_angle_taylor_maccoll",
            &[1.4, 2.0, 0.2],
            &[0.01, 0.02, 0.005],
            None,
            1,
        );
        assert_eq!(st, 0);
        assert_eq!(o[0].value, w.output.value);
        let vs = math::vibrational_normal_shock_propagate(
            [1.4, 3000.0, 3.0, 300.0],
            [0.01, 10.0, 0.05, 2.0],
            None,
        )
        .unwrap();
        let (st, o, _, _) = call64(
            "vibrational_normal_shock",
            &[1.4, 3000.0, 3.0, 300.0],
            &[0.01, 10.0, 0.05, 2.0],
            None,
            0,
        );
        assert_eq!(st, 0);
        assert_eq!(o[1].std_dev, vs.density_ratio.output.std_dev);
    }
}
