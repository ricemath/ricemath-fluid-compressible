// The uncertain forms of the X28 functions (conical shock, shock polar, reflection, vibrational gas).
// Included by `uncertain_calls.rs`, so the helpers and the `forms!` macro of that file are in scope.
// The header is `ricemath_fluid_compressible_uncertain_x28.h`.

forms! { rm_comp_conical_shock_max_cone_angle_taylor_maccoll_u, rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_u, rm_comp_conical_shock_max_cone_angle_taylor_maccoll_propagate, rm_comp_conical_shock_max_cone_angle_taylor_maccoll_f32_propagate, conical_shock_max_cone_angle_taylor_maccoll_u, conical_shock_max_cone_angle_taylor_maccoll_propagate, 2, [gamma, mach] }
forms! { rm_comp_conical_shock_wave_angle_taylor_maccoll_u, rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_u, rm_comp_conical_shock_wave_angle_taylor_maccoll_propagate, rm_comp_conical_shock_wave_angle_taylor_maccoll_f32_propagate, conical_shock_wave_angle_taylor_maccoll_u, conical_shock_wave_angle_taylor_maccoll_propagate, 3, [gamma, mach, theta], branch => branch_from_code, "must be 0 (weak) or 1 (strong)" }
forms! { rm_comp_end_wall_reflected_shock_pressure_ratio_u, rm_comp_end_wall_reflected_shock_pressure_ratio_f32_u, rm_comp_end_wall_reflected_shock_pressure_ratio_propagate, rm_comp_end_wall_reflected_shock_pressure_ratio_f32_propagate, end_wall_reflected_shock_pressure_ratio_u, end_wall_reflected_shock_pressure_ratio_propagate, 2, [gamma, mach] }
forms! { rm_comp_vibrational_gamma_u, rm_comp_vibrational_gamma_f32_u, rm_comp_vibrational_gamma_propagate, rm_comp_vibrational_gamma_f32_propagate, vibrational_gamma_u, vibrational_gamma_propagate, 3, [gamma, theta_v, temperature] }
forms! { rm_comp_vibrational_isentropic_mach_u, rm_comp_vibrational_isentropic_mach_f32_u, rm_comp_vibrational_isentropic_mach_propagate, rm_comp_vibrational_isentropic_mach_f32_propagate, vibrational_isentropic_mach_u, vibrational_isentropic_mach_propagate, 4, [gamma, theta_v, total_temperature, temperature] }
forms! { rm_comp_vibrational_isentropic_pressure_ratio_u, rm_comp_vibrational_isentropic_pressure_ratio_f32_u, rm_comp_vibrational_isentropic_pressure_ratio_propagate, rm_comp_vibrational_isentropic_pressure_ratio_f32_propagate, vibrational_isentropic_pressure_ratio_u, vibrational_isentropic_pressure_ratio_propagate, 4, [gamma, theta_v, total_temperature, temperature] }

/// One field of a record output: value, deviation and note; an unavailable field is NaN with note 2.
fn field_of<T: Float>(f: &Result<Uncertain<T>, math::uncertain::Unavailable>, inputs: &[&str]) -> (T, T, i32) {
    match f {
        Ok(r) => out_of(r, inputs),
        Err(_) => (T::NAN, T::NAN, super::uncertain::RM_NOTE_UNAVAILABLE),
    }
}

/// The covariance of two outputs from their gradients: the full sum of g[i] h[j] u[i] u[j] r[i][j].
fn covariance<T: Float, const N: usize>(g: &[T; N], h: &[T; N], s: &[T; N], r: Option<&[[T; N]; N]>) -> T {
    let mut sum = 0.0_f64;
    for (i, (gi, si)) in g.iter().zip(s).enumerate() {
        for (j, (hj, sj)) in h.iter().zip(s).enumerate() {
            let rho = r.map_or(f64::from(u8::from(i == j)), |m| {
                m.get(i).and_then(|row| row.get(j)).map_or(0.0, |x| x.to_f64())
            });
            sum += gi.to_f64() * hj.to_f64() * si.to_f64() * sj.to_f64() * rho;
        }
    }
    T::from_f64(sum)
}

/// A record form: `out` holds K outputs in the order of the plain `out` of the header; `out_grad`
/// (K by N, row-major, or NULL) and `out_cov` (K by K, row-major, or NULL) belong to `_propagate`.
macro_rules! records {
    ($u:ident, $uf:ident, $p:ident, $pf:ident, $cu:ident, $cp:ident, $n:literal, $k:literal, [$($arg:ident),+], [$($fld:ident),+] $(, $code:ident => $conv:ident, $reason:literal)?) => {
        records!(@u $u, f64, RmMeasured, RmMeasuredOut, $cu, $k, [$($arg),+], [$($fld),+] $(, $code => $conv, $reason)?);
        records!(@u $uf, f32, RmMeasuredF32, RmMeasuredOutF32, $cu, $k, [$($arg),+], [$($fld),+] $(, $code => $conv, $reason)?);
        records!(@p $p, f64, RmMeasuredOut, $cp, $n, $k, [$($arg),+], [$($fld),+] $(, $code => $conv, $reason)?);
        records!(@p $pf, f32, RmMeasuredOutF32, $cp, $n, $k, [$($arg),+], [$($fld),+] $(, $code => $conv, $reason)?);
    };
    (@u $name:ident, $t:ty, $m:ty, $mo:ty, $cu:ident, $k:literal, [$($arg:ident),+], [$($fld:ident),+] $(, $code:ident => $conv:ident, $reason:literal)?) => {
        #[doc = concat!("The uncertain form `", stringify!($name), "`: measured inputs in plain order, one measured output for each plain output.")]
        ///
        /// Writes all outputs only on success; an unavailable output is NaN with note kind 2.
        /// # Safety
        /// `out` is null or valid for K aligned writes; `detail` is null or valid for one aligned write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $m,)+ $($code: i32,)? out: *mut $mo, detail: *mut RmCompErrorDetail) -> i32 {
            let names: &[&'static str] = &[$(stringify!($arg),)+ $(stringify!($code),)? "out"];
            let inputs: &[&'static str] = &[$(stringify!($arg)),+];
            let result = (|| -> Result<[$mo; $k], Fault> {
                if out.is_null() {
                    return Err(null_fault(names, "out"));
                }
                $(let $code = $conv($code).ok_or_else(|| code_fault(names, stringify!($code), $reason))?;)?
                let r = run(names, || {
                    math::$cu($(measured::<$t>(stringify!($arg), $arg.value, $arg.std_dev)?,)+ $($code)?)
                })?;
                Ok([$(<$mo>::from(field_of(&r.$fld, inputs))),+])
            })();
            let written = result.map(|o| {
                for (i, v) in o.into_iter().enumerate() {
                    // SAFETY: `result` is `Ok` only after the null check of `out`; the caller guarantees K writes.
                    unsafe { out.wrapping_add(i).write(v) };
                }
            });
            finish(written, detail)
        }
    };
    (@p $name:ident, $t:ty, $mo:ty, $cp:ident, $n:literal, $k:literal, [$($arg:ident),+], [$($fld:ident),+] $(, $code:ident => $conv:ident, $reason:literal)?) => {
        #[doc = concat!("The lower-level form `", stringify!($name), "`: row-major values, deviations and correlation; K outputs, the K by N gradient and the K by K covariance.")]
        ///
        /// Writes the buffers only on success and returns the status code.
        /// # Safety
        /// `values` and `std_devs` are valid for N reads, `correlation` is null or valid for N*N reads,
        /// `out` is valid for K aligned writes, `out_grad` is null or valid for K*N writes, `out_cov` is
        /// null or valid for K*K writes, and `detail` is null or valid for one aligned write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(values: *const $t, std_devs: *const $t, correlation: *const $t, $($code: i32,)? out: *mut $mo, out_grad: *mut $t, out_cov: *mut $t, detail: *mut RmCompErrorDetail) -> i32 {
            let inputs: &[&'static str] = &[$(stringify!($arg)),+];
            let result = (|| -> Result<([$mo; $k], [[$t; $n]; $k], [[$t; $k]; $k]), Fault> {
                if values.is_null() {
                    return Err(null_fault(&[], "values"));
                }
                if std_devs.is_null() {
                    return Err(null_fault(&[], "std_devs"));
                }
                if out.is_null() {
                    return Err(null_fault(&[], "out"));
                }
                $(let $code = $conv($code).ok_or_else(|| code_fault(&[], stringify!($code), $reason))?;)?
                // SAFETY: the caller guarantees `$n` values at `values`.
                let v = unsafe { read_vec::<$t, $n>(values) };
                // SAFETY: the caller guarantees `$n` deviations at `std_devs`.
                let s = unsafe { read_vec::<$t, $n>(std_devs) };
                // SAFETY: the caller guarantees `$n * $n` correlations at a non-null `correlation`.
                let c = unsafe { read_matrix::<$t, $n>(correlation) };
                let p = run(inputs, || {
                    check_devs(inputs, &s)?;
                    math::$cp(v, s, c.as_ref() $(, $code)?)
                })?;
                let grads: [[$t; $n]; $k] = [$(p.$fld.gradient),+];
                let outs = [$(<$mo>::from(out_of(&p.$fld.output, inputs))),+];
                let cov: [[$t; $k]; $k] = grads.map(|ga| grads.map(|gb| covariance(&ga, &gb, &s, c.as_ref())));
                Ok((outs, grads, cov))
            })();
            let written = result.map(|(o, g, cv)| {
                for (i, x) in o.into_iter().enumerate() {
                    // SAFETY: `result` is `Ok` only after the null check of `out`; the caller guarantees K writes.
                    unsafe { out.wrapping_add(i).write(x) };
                }
                if !out_grad.is_null() {
                    for (i, row) in g.iter().enumerate() {
                        // SAFETY: the caller guarantees K*N writable values at a non-null `out_grad`.
                        unsafe { write_grad(out_grad.wrapping_add(i * $n), row) };
                    }
                }
                if !out_cov.is_null() {
                    for (i, row) in cv.iter().enumerate() {
                        // SAFETY: the caller guarantees K*K writable values at a non-null `out_cov`.
                        unsafe { write_grad(out_cov.wrapping_add(i * $k), row) };
                    }
                }
            });
            finish(written, detail)
        }
    };
}

records! { rm_comp_conical_shock_flow_taylor_maccoll_u, rm_comp_conical_shock_flow_taylor_maccoll_f32_u, rm_comp_conical_shock_flow_taylor_maccoll_propagate, rm_comp_conical_shock_flow_taylor_maccoll_f32_propagate, conical_shock_flow_taylor_maccoll_u, conical_shock_flow_taylor_maccoll_propagate, 3, 3, [gamma, mach, beta], [cone_angle, surface_mach, surface_pressure_ratio] }
records! { rm_comp_shock_polar_velocity_u, rm_comp_shock_polar_velocity_f32_u, rm_comp_shock_polar_velocity_propagate, rm_comp_shock_polar_velocity_f32_propagate, shock_polar_velocity_u, shock_polar_velocity_propagate, 3, 2, [gamma, mach, beta], [u, v] }
records! { rm_comp_shock_polar_pressure_u, rm_comp_shock_polar_pressure_f32_u, rm_comp_shock_polar_pressure_propagate, rm_comp_shock_polar_pressure_f32_propagate, shock_polar_pressure_u, shock_polar_pressure_propagate, 3, 2, [gamma, mach, beta], [deflection, pressure_ratio] }
records! { rm_comp_oblique_shock_regular_reflection_u, rm_comp_oblique_shock_regular_reflection_f32_u, rm_comp_oblique_shock_regular_reflection_propagate, rm_comp_oblique_shock_regular_reflection_f32_propagate, oblique_shock_regular_reflection_u, oblique_shock_regular_reflection_propagate, 3, 6, [gamma, mach, beta], [deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio], branch => branch_from_code, "must be 0 (weak) or 1 (strong)" }
records! { rm_comp_vibrational_normal_shock_u, rm_comp_vibrational_normal_shock_f32_u, rm_comp_vibrational_normal_shock_propagate, rm_comp_vibrational_normal_shock_f32_propagate, vibrational_normal_shock_u, vibrational_normal_shock_propagate, 4, 3, [gamma, theta_v, mach, temperature], [pressure_ratio, density_ratio, temperature_ratio] }
