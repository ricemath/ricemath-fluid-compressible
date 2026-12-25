//! Each C example of docs/c-api.md compiles, runs, and prints the text that the page shows.
#[cfg(test)]
/// Helper that checks whether a program starts.
pub mod tool_present;
#[cfg(test)]
mod tests {
    use crate::tool_present::tool_present;
    use std::path::PathBuf;
    use std::process::Command;

    const MARK: &str = "<!-- c-example -->";
    const WRAP_HEAD: &str = "#include <stdio.h>\n#include <stdint.h>\n#include <stdlib.h>\n#include \"ricemath_fluid_compressible.h\"\nint main(void) {\n";

    struct Example {
        code: String,
        expected: String,
    }

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn examples(page: &str) -> Vec<Example> {
        let lines: Vec<&str> = page.lines().collect();
        let mut found = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            if lines[i].trim() != MARK {
                i += 1;
                continue;
            }
            let indent = lines[i].len() - lines[i].trim_start().len();
            let block = |start: usize, fence: &str| -> (String, usize) {
                assert_eq!(
                    lines[start].trim(),
                    fence,
                    "line {} must open {fence}",
                    start + 1
                );
                let mut text = String::new();
                let mut j = start + 1;
                while lines[j].trim() != "```" {
                    text.push_str(lines[j].get(indent..).unwrap_or(""));
                    text.push('\n');
                    j += 1;
                }
                (text, j + 1)
            };
            let (code, next) = block(i + 1, "```c");
            let (expected, after) = block(next, "```text");
            found.push(Example { code, expected });
            i = after;
        }
        found
    }

    fn static_library() -> PathBuf {
        // Cargo builds the static library in target/<profile>; look in each folder above the test binary.
        let exe = std::env::current_exe().expect("test binary path");
        // The gate builds the release library; a plain test run may have only the debug one.
        let name = "libricemath_fluid_compressible_capi.a";
        exe.ancestors()
            .flat_map(|dir| {
                [
                    dir.join(name),
                    dir.join("release").join(name),
                    dir.join("debug").join(name),
                ]
            })
            .find(|lib| lib.exists())
            .unwrap_or_else(|| panic!("no static library above {}", exe.display()))
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    #[test]
    fn every_c_example_prints_what_the_page_shows() {
        if !tool_present("cc", "--version") {
            return;
        }
        // Given docs/c-api.md, when each example is compiled and run, then its output equals the block after it.
        let page = std::fs::read_to_string(root().join("docs/c-api.md")).expect("docs/c-api.md");
        let list = examples(&page);
        assert!(
            list.len() >= 52,
            "expected 2 programs and 50 function examples, found {}",
            list.len()
        );
        let work = std::env::temp_dir().join(format!("c-page-examples-{}", std::process::id()));
        std::fs::create_dir_all(&work).expect("work folder");
        let lib = static_library();
        for (n, example) in list.iter().enumerate() {
            let source = if example.code.contains("int main") {
                example.code.clone()
            } else {
                format!("{WRAP_HEAD}{}return 0;\n}}\n", example.code)
            };
            let c_file = work.join(format!("e{n}.c"));
            let exe = work.join(format!("e{n}"));
            std::fs::write(&c_file, source).expect("write source");
            let build = Command::new("cc")
                .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
                .arg(root().join("capi/include"))
                .arg(&c_file)
                .arg(&lib)
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&exe)
                .output()
                .expect("run cc");
            assert!(
                build.status.success(),
                "example {n} does not compile:\n{}\n{}",
                example.code,
                String::from_utf8_lossy(&build.stderr)
            );
            let run = Command::new(&exe).output().expect("run example");
            let printed = String::from_utf8_lossy(&run.stdout);
            assert_eq!(printed, example.expected, "example {n}:\n{}", example.code);
        }
        let _ = std::fs::remove_dir_all(&work);
    }
}
