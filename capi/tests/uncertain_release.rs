//! Given / When / Then tests of the optional uncertainty headers in the C release archive and in
//! `docs/c-api.md`. Scenarios: `tests/features/compressible_uncertain_release.feature`.
#[cfg(test)]
/// Helper that checks whether a program starts.
pub mod tool_present;
#[cfg(test)]
mod tests {
    use crate::tool_present::tool_present;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(rel: &str) -> String {
        std::fs::read_to_string(root().join(rel)).expect("file is readable")
    }

    fn static_library() -> PathBuf {
        let exe = std::env::current_exe().expect("test binary path");
        let name = "libricemath_fluid_compressible_capi.a";
        exe.ancestors()
            .flat_map(|d| {
                [
                    d.join(name),
                    d.join("release").join(name),
                    d.join("debug").join(name),
                ]
            })
            .find(|lib| lib.exists())
            .unwrap_or_else(|| panic!("no static library above {}", exe.display()))
    }

    fn workflow_headers() -> Vec<String> {
        // The workflow copies every capi/include/*.h, so the archive names are the directory list.
        let mut names: Vec<String> = std::fs::read_dir(root().join("capi/include"))
            .expect("capi/include")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .filter(|n| {
                Path::new(n)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("h"))
            })
            .collect();
        names.sort();
        names
    }

    fn compile_and_run(include: &Path, source: &Path, lib: &Path, out: &Path) {
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(include)
            .arg(source)
            .arg(lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(out)
            .output()
            .expect("run cc");
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(out).output().expect("run program");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stdout)
        );
    }

    // Given the workflow file list, when the archive include folder is staged from it, then it holds
    // the plain and the optional headers, a plain-only consumer builds without uncertainty types and
    // the measured consumer links and runs against the library.
    #[test]
    fn ship_the_optional_header() {
        let work = std::env::temp_dir().join(format!("capi-release-{}", std::process::id()));
        let include = work.join("pkg/include");
        std::fs::create_dir_all(&include).expect("folder");
        let names = workflow_headers();
        assert_eq!(names.len(), 7, "{names:?}");
        for n in &names {
            std::fs::copy(root().join("capi/include").join(n), include.join(n))
                .expect("copy header");
        }
        std::fs::copy(
            root().join("capi/include/ricemath_fluid_compressible_x28.h"),
            include.join("ricemath_fluid_compressible_x28.h"),
        )
        .expect("copy x28");
        let plain = read("capi/include/ricemath_fluid_compressible.h");
        assert!(
            !plain.contains("rm_measured"),
            "plain header must not need uncertainty types"
        );
        if !tool_present("cc", "--version") {
            return;
        }
        let lib = static_library();
        let plain_src = work.join("plain.c");
        std::fs::write(
            &plain_src,
            "#include <stdio.h>\n#include \"ricemath_fluid_compressible.h\"\nint main(void){double r=0.0;\nreturn rm_comp_isentropic_pressure_ratio(1.4,2.0,&r,NULL)==RM_COMP_OK?0:1;}\n",
        )
        .expect("write");
        compile_and_run(&include, &plain_src, &lib, &work.join("plain"));
        compile_and_run(
            &include,
            &root().join("capi/tests/uncertain_smoke.c"),
            &lib,
            &work.join("measured"),
        );
        let wf = read(".github/workflows/c-release.yml");
        assert!(wf.contains("uncertain_smoke.c") && wf.contains("capi/include/*.h"));
        let _ = std::fs::remove_dir_all(&work);
    }

    // Given docs/c-api.md, when its sections are listed, then the plain sections come first and the
    // uncertainty section is later, with plain and measured calls in the same input order.
    #[test]
    fn keep_the_plain_c_introduction_first() {
        let page = read("docs/c-api.md");
        let pos = |h: &str| page.find(h).unwrap_or_else(|| panic!("missing {h}"));
        let sec = pos("\n## Numbers with an uncertainty\n");
        for h in [
            "\n## Install\n",
            "\n## Quick start\n",
            "\n## Prebuilt archives\n",
            "\n## Functions\n",
            "\n## Errors\n",
        ] {
            assert!(pos(h) < sec, "{h} must come first");
        }
        assert!(page.starts_with(page.split("\n## Install").next().unwrap()));
        let text = &page[sec..];
        let plain =
            "int32_t rm_comp_isentropic_pressure_ratio(double gamma, double mach, double *out,";
        let measured = "int32_t rm_comp_isentropic_pressure_ratio_u(rm_measured gamma, rm_measured mach, rm_measured_out *out,";
        assert!(text.find(plain).unwrap() < text.find(measured).unwrap());
        let calls = read("capi/include/ricemath_fluid_compressible_uncertain_calls.h");
        assert!(calls.contains(measured));
    }

    // Given the header and the documented example, when the text is checked, then both tell callers to
    // read note after status 0 and the document separates warnings, unavailable outputs and errors.
    #[test]
    fn demonstrate_reading_successful_output_notes() {
        let header = read("capi/include/ricemath_fluid_compressible_uncertain.h");
        assert!(header.contains("A call with a note returns status 0"));
        assert!(
            header.contains("inspect note") || header.contains("read note"),
            "header must say to read note"
        );
        let page = read("docs/c-api.md");
        let sec = &page[page.find("\n## Numbers with an uncertainty\n").unwrap()..];
        for t in [
            "Read the note after status 0",
            "Always read `out->note`",
            "RM_NOTE_NEAR_LIMIT",
            "RM_NOTE_UNAVAILABLE",
            "NaN",
            "RM_COMP_UNAVAILABLE",
            "RM_COMP_BAD_STD_DEV",
            "warning on input",
        ] {
            assert!(sec.contains(t), "section lacks {t}");
        }
    }

    // Given the exported _propagate declarations, when the last subsection is read, then it names
    // every argument, the array order, row-major shapes, NULL options and the trailing detail.
    #[test]
    fn document_linked_input_propagation_last() {
        let page = read("docs/c-api.md");
        let sec = &page[page.find("\n## Numbers with an uncertainty\n").unwrap()..];
        let sec = sec.split("\n## Release notes").next().unwrap();
        let last = sec.rsplit("\n### ").next().unwrap();
        assert!(
            last.starts_with("Linked inputs"),
            "propagate must be the last subsection"
        );
        for t in [
            "row-major N by N",
            "`NULL`",
            "out_grad",
            "exact input",
            "`detail`, last",
            "order of the plain call",
        ] {
            assert!(last.contains(t), "last subsection lacks {t}");
        }
        let calls = read("capi/include/ricemath_fluid_compressible_uncertain_calls.h");
        assert!(calls.contains("const double *values, const double *std_devs, const double *correlation, rm_measured_out *out, double *out_grad, rm_comp_error_detail *detail);"));
    }
}
