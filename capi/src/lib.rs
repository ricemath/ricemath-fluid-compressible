#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use std::ffi::CStr;
    use ricemath_fluid_compressible::{isentropic::*, isentropic_inverse::*};

    fn last() -> RmCompError {
        let mut record = ZERO;
        // SAFETY: record is writable and correctly aligned.
        assert_eq!(unsafe { rm_comp_last_error(&mut record) }, RM_COMP_OK);
        record
    }

    macro_rules! parity {
        ($ty:ty, $export:ident, $core:ident, $input:expr $(, $code:expr, $regime:expr)?) => {{
            let mut out: $ty = -123.0;
            let expected = $core(1.4 as $ty, $input as $ty $(, $regime)?).unwrap();
            // SAFETY: out is writable and correctly aligned.
            assert_eq!(unsafe { $export(1.4, $input, $($code,)? &mut out) }, RM_COMP_OK);
            assert_eq!(out.to_bits(), expected.to_bits());
            assert_eq!(last(), ZERO);
        }};
    }

    #[test]
    fn exact_core_bits() {
        parity!(f64, rm_comp_isentropic_temperature_ratio, isentropic_temperature_ratio, 2.0);
        parity!(f64, rm_comp_isentropic_pressure_ratio, isentropic_pressure_ratio, 2.0);
        parity!(f64, rm_comp_isentropic_density_ratio, isentropic_density_ratio, 2.0);
        parity!(f64, rm_comp_isentropic_area_ratio, isentropic_area_ratio, 2.0);
        parity!(f64, rm_comp_isentropic_mach_from_temperature_ratio, isentropic_mach_from_temperature_ratio, 1.8);
        parity!(f64, rm_comp_isentropic_mach_from_pressure_ratio, isentropic_mach_from_pressure_ratio, 7.824449066867263);
        parity!(f64, rm_comp_isentropic_mach_from_density_ratio, isentropic_mach_from_density_ratio, 4.0);
        parity!(f64, rm_comp_isentropic_mach_from_area_ratio, isentropic_mach_from_area_ratio, 1.6875, 0, Regime::Subsonic);
        parity!(f64, rm_comp_isentropic_mach_from_area_ratio, isentropic_mach_from_area_ratio, 1.6875, 1, Regime::Supersonic);
        parity!(f32, rm_comp_isentropic_temperature_ratio_f32, isentropic_temperature_ratio, 2.0);
        parity!(f32, rm_comp_isentropic_pressure_ratio_f32, isentropic_pressure_ratio, 2.0);
        parity!(f32, rm_comp_isentropic_density_ratio_f32, isentropic_density_ratio, 2.0);
        parity!(f32, rm_comp_isentropic_area_ratio_f32, isentropic_area_ratio, 2.0);
        parity!(f32, rm_comp_isentropic_mach_from_temperature_ratio_f32, isentropic_mach_from_temperature_ratio, 1.8);
        parity!(f32, rm_comp_isentropic_mach_from_pressure_ratio_f32, isentropic_mach_from_pressure_ratio, 7.824449066867263);
        parity!(f32, rm_comp_isentropic_mach_from_density_ratio_f32, isentropic_mach_from_density_ratio, 4.0);
        parity!(f32, rm_comp_isentropic_mach_from_area_ratio_f32, isentropic_mach_from_area_ratio, 1.6875, 0, Regime::Subsonic);
        parity!(f32, rm_comp_isentropic_mach_from_area_ratio_f32, isentropic_mach_from_area_ratio, 1.6875, 1, Regime::Supersonic);
    }

    macro_rules! errors {
        ($ty:ty, $pressure:ident, $temperature:ident, $area:ident) => {{
            let mut out: $ty = -123.0;
            // SAFETY: out is writable; null pointers are explicitly supported.
            unsafe {
                assert_eq!($pressure(1.0, 2.0, &mut out), RM_COMP_INVALID_INPUT);
                assert_eq!(last(), error_record(&isentropic_pressure_ratio(1.0 as $ty, 2.0).unwrap_err()));
                assert_eq!($temperature(1.4, 0.5, &mut out), RM_COMP_NO_VALUE);
                assert_eq!(last(), error_record(&isentropic_mach_from_temperature_ratio(1.4 as $ty, 0.5).unwrap_err()));
                assert_eq!($area(1.0, 1.6875, 2, &mut out), RM_COMP_INVALID_INPUT);
                assert_eq!(last(), error_record(&Error::InvalidInput { name: "regime", reason: "must be 0 (subsonic) or 1 (supersonic)" }));
                assert_eq!($area(1.0, 1.6875, 2, core::ptr::null_mut()), RM_COMP_NULL_POINTER);
                let record = last();
                assert_eq!(record.status, RM_COMP_NULL_POINTER);
                assert_eq!(&record.name[..4], &[111, 117, 116, 0]);
                assert_eq!(record.reason, [0; 96]);
                assert_eq!(rm_comp_last_error(core::ptr::null_mut()), RM_COMP_NULL_POINTER);
                assert_eq!(last(), record);
                assert_eq!(out, -123.0);
                assert_eq!($pressure(1.4, 2.0, &mut out), RM_COMP_OK);
                assert_eq!(last(), ZERO);
            }
        }};
    }

    #[test]
    fn error_contracts() {
        errors!(f64, rm_comp_isentropic_pressure_ratio, rm_comp_isentropic_mach_from_temperature_ratio, rm_comp_isentropic_mach_from_area_ratio);
        errors!(f32, rm_comp_isentropic_pressure_ratio_f32, rm_comp_isentropic_mach_from_temperature_ratio_f32, rm_comp_isentropic_mach_from_area_ratio_f32);
    }

    #[test]
    fn codes_version_and_layout() {
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"no_convergence"), (4, c"null_pointer"), (5, c"panic"), (6, c"unknown_error"), (99, c"unknown")] {
            // SAFETY: status names are static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_comp_status_name(code)) }, name);
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_comp_version()) }.to_bytes(), ricemath_fluid_compressible::VERSION.as_bytes());
        assert_eq!(error_status(&Error::NoConvergence { reason: "r" }), 3);
        assert_eq!(size_of::<RmCompError>(), 128);
        assert_eq!((offset_of!(RmCompError, status), offset_of!(RmCompError, name), offset_of!(RmCompError, reason)), (0, 4, 32));
        assert_eq!(regime_from_code(0), Some(Regime::Subsonic));
        assert_eq!(regime_from_code(1), Some(Regime::Supersonic));
        assert_eq!(regime_from_code(-1), None);
        assert_eq!(branch_from_code(0), Some(ShockBranch::Weak));
        assert_eq!(branch_from_code(1), Some(ShockBranch::Strong));
        assert_eq!(branch_from_code(2), None);
    }
}
