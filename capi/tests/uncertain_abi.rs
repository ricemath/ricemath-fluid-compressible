//! The optional uncertainty C ABI: layouts, notes, error translation and commit; C99 and C++ headers.
#[cfg(test)]
/// Helper that checks whether a program starts.
pub mod tool_present;
#[cfg(test)]
mod tests {
    use crate::tool_present::tool_present;
    use core::ffi::CStr;
    use core::mem::{align_of, offset_of, size_of};
    use ricemath_fluid_compressible::Error;
    use ricemath_fluid_compressible::uncertain::{Measured, Unavailable, UncertainError};
    use ricemath_fluid_compressible_capi::uncertain::{
        RM_COMP_BAD_CORRELATION, RM_COMP_BAD_STD_DEV, RM_COMP_UNAVAILABLE, RM_NOTE_NEAR_LIMIT,
        RM_NOTE_UNAVAILABLE, RmMeasured, RmMeasuredF32, RmMeasuredOut, RmMeasuredOutF32, commit,
        encode_note, fault_of_uncertain, measured, rm_fluid_compressible_note_text,
        rm_fluid_compressible_u_status_name, unavailable_out, validate_std_devs,
    };
    use std::path::PathBuf;
    use std::process::Command;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }
    fn text(p: *const core::ffi::c_char) -> String {
        // SAFETY: the library returns static NUL-terminated text.
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
    fn field(d: &ricemath_fluid_compressible_capi::RmCompErrorDetail) -> String {
        text(d.field.as_ptr())
    }

    #[test]
    fn plain_header_is_byte_for_byte_unchanged() {
        let bytes =
            std::fs::read(root().join("include/ricemath_fluid_compressible.h")).expect("ok");
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in &bytes {
            h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
        assert_eq!((bytes.len(), h), (15619, 0x4cfe_e1f6_8a23_fe9c));
        let new =
            std::fs::read_to_string(root().join("include/ricemath_fluid_compressible_uncertain.h"))
                .expect("ok");
        assert!(new.contains("#include \"ricemath_fluid_compressible.h\""));
        assert_eq!(
            text(rm_fluid_compressible_u_status_name(1)),
            "invalid_input"
        );
    }

    #[test]
    fn measured_layouts_are_frozen() {
        assert_eq!(
            (
                size_of::<RmMeasured>(),
                align_of::<RmMeasured>(),
                offset_of!(RmMeasured, std_dev)
            ),
            (16, 8, 8)
        );
        assert_eq!(
            (
                size_of::<RmMeasuredOut>(),
                offset_of!(RmMeasuredOut, std_dev),
                offset_of!(RmMeasuredOut, note)
            ),
            (24, 8, 16)
        );
        assert_eq!(
            (
                size_of::<RmMeasuredF32>(),
                offset_of!(RmMeasuredF32, std_dev)
            ),
            (8, 4)
        );
        assert_eq!(
            (
                size_of::<RmMeasuredOutF32>(),
                offset_of!(RmMeasuredOutF32, std_dev),
                offset_of!(RmMeasuredOutF32, note)
            ),
            (12, 4, 8)
        );
    }

    #[test]
    fn notes_encode_and_describe() {
        assert_eq!(encode_note(RM_NOTE_NEAR_LIMIT, Some(0)), 1 + 256);
        assert_eq!(encode_note(RM_NOTE_NEAR_LIMIT, Some(2)), 1 + 768);
        assert_eq!(encode_note(RM_NOTE_UNAVAILABLE, Some(1)), 2 + 512);
        assert_eq!(encode_note(RM_NOTE_UNAVAILABLE, None), 2);
        assert!(text(rm_fluid_compressible_note_text(0)).contains("no note"));
        assert!(text(rm_fluid_compressible_note_text(1 + 768)).contains("near_limit"));
        assert!(text(rm_fluid_compressible_note_text(2 + 256)).contains("unavailable"));
        let u = unavailable_out(Some(1));
        assert!(u.value.is_nan() && u.std_dev.is_nan() && u.note == 2 + 512);
    }

    #[test]
    fn errors_translate_without_committing() {
        let inputs = ["gamma", "mach"];
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            let e = validate_std_devs(&["gamma", "mach"], &[0.0, bad]).expect_err("must fail");
            let d = fault_of_uncertain(&e, &inputs).detail();
            assert_eq!(d.code, RM_COMP_BAD_STD_DEV + 256 * 2);
            assert_eq!(field(&d), "std_dev");
        }
        assert!(validate_std_devs(&["gamma"], &[0.0]).is_ok());
        assert_eq!(
            measured("mach", 2.0_f64, -1.0).expect_err("must fail"),
            UncertainError::BadStdDev { input: "mach" }
        );
        assert_eq!(
            measured("mach", 2.0_f64, 0.5).expect("ok"),
            Measured::new(2.0, 0.5).expect("ok")
        );
        let plain = UncertainError::Plain(Error::InvalidInput {
            name: "mach",
            reason: "bad",
        });
        assert_eq!(fault_of_uncertain(&plain, &inputs).detail().code, 1 + 512);
        let c = UncertainError::BadCorrelation {
            reason: "not symmetric",
        };
        assert_eq!(
            fault_of_uncertain(&c, &inputs).detail().code,
            RM_COMP_BAD_CORRELATION
        );
        let n = UncertainError::Unavailable(Unavailable { reason: "slope" });
        assert_eq!(
            fault_of_uncertain(&n, &inputs).detail().code,
            RM_COMP_UNAVAILABLE
        );
        let kinds = [
            1,
            2,
            3,
            4,
            5,
            6,
            RM_COMP_BAD_STD_DEV,
            RM_COMP_BAD_CORRELATION,
            RM_COMP_UNAVAILABLE,
        ];
        for (i, a) in kinds.iter().enumerate() {
            assert!(!kinds[i + 1..].contains(a));
        }

        let mut out = RmMeasuredOut {
            value: 7.0,
            std_dev: 8.0,
            note: 9,
        };
        let failed =
            validate_std_devs(&["mach"], &[-1.0]).map_err(|e| fault_of_uncertain(&e, &["mach"]));
        // SAFETY: `out` is one valid aligned value.
        let status = unsafe { commit(failed, &raw mut out, |()| unavailable_out(None)) };
        assert_eq!(status, RM_COMP_BAD_STD_DEV + 256);
        assert_eq!(
            out,
            RmMeasuredOut {
                value: 7.0,
                std_dev: 8.0,
                note: 9
            }
        );
        // SAFETY: `out` is one valid aligned value.
        let status = unsafe {
            commit(Ok(()), &raw mut out, |()| RmMeasuredOut {
                value: 1.0,
                std_dev: 2.0,
                note: 0,
            })
        };
        assert_eq!((status, out.note), (0, 0));
        // SAFETY: a null out is allowed.
        let null = unsafe { commit(Ok(()), core::ptr::null_mut::<RmMeasuredOut>(), |()| out) };
        assert_eq!(null, 4);
    }

    fn static_library() -> PathBuf {
        let status = Command::new(env!("CARGO"))
            .args(["build", "--offline", "--locked", "-q", "--manifest-path"])
            .arg(root().join("Cargo.toml"))
            .status()
            .expect("ok");
        assert!(status.success());
        let target = std::env::var_os("CARGO_TARGET_DIR")
            .map_or_else(|| root().join("../target"), PathBuf::from);
        target.join("debug/libricemath_fluid_compressible_capi.a")
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    #[test]
    fn c99_and_cpp_headers_compile_in_both_orders() {
        let cc = tool_present("cc", "--version");
        let cpp = tool_present("c++", "--version");
        if !(cc && cpp) {
            return;
        }
        let lib = static_library();
        let dir = std::env::temp_dir().join(format!("uncertain-abi-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("ok");
        let inc = root().join("include");
        let tests = root().join("tests/uncertain_abi");
        for define in ["-DFIRST_OURS", "-DSECOND_FIRST"] {
            let exe = dir.join("layout");
            let b = Command::new("cc")
                .args([
                    "-std=c99",
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-pedantic",
                    define,
                    "-I",
                ])
                .arg(&inc)
                .arg("-I")
                .arg(&tests)
                .arg(tests.join("layout.c"))
                .arg(&lib)
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&exe)
                .output()
                .expect("ok");
            assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
            let r = Command::new(&exe).output().expect("ok");
            assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stdout));
            let exe = dir.join("order");
            let b = Command::new("c++")
                .args(["-std=c++11", "-Wall", "-Wextra", "-Werror", define, "-I"])
                .arg(&inc)
                .arg("-I")
                .arg(&tests)
                .arg(tests.join("include_order.cpp"))
                .arg("-o")
                .arg(&exe)
                .output()
                .expect("ok");
            assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
            assert!(Command::new(&exe).status().expect("ok").success());
        }
    }
}
