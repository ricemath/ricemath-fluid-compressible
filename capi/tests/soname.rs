//! Linux: the shared library has the SONAME `lib<name>.so`, so a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_fluid_compressible_capi.so";

/// The shared library of this build: the first folder above the test program (or `target/debug`) that holds it.
/// Returns an empty path when no build is found; the caller's assertion then names the problem.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut folders: Vec<PathBuf> = exe.ancestors().skip(1).map(Path::to_path_buf).collect();
    folders.push(manifest.join("../target/debug"));
    folders.push(manifest.join("../target/release"));
    folders
        .into_iter()
        .map(|folder| folder.join(SHORT))
        .find(|lib| lib.is_file())
        .unwrap_or_default()
}

/// NEEDED and SONAME entries of `file` as reported by `readelf -d`; `None` when readelf fails.
fn needed_and_soname(file: &Path) -> Option<(Vec<String>, Vec<String>)> {
    let out = Command::new("readelf").arg("-d").arg(file).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut needed = Vec::new();
    let mut soname = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.split("(NEEDED)").nth(1) {
            needed.push(bracket(rest));
        } else if let Some(rest) = line.split("(SONAME)").nth(1) {
            soname.push(bracket(rest));
        }
    }
    Some((needed, soname))
}

fn bracket(rest: &str) -> String {
    rest.split('[')
        .nth(1)
        .and_then(|s| s.split(']').next())
        .unwrap_or("")
        .to_string()
}

#[test]
fn soname_is_the_short_name() {
    let lib = shared_library();
    assert!(lib.is_file(), "{SHORT} is missing: build the cdylib first");
    let (_, soname) =
        needed_and_soname(&lib).unwrap_or_else(|| (Vec::new(), vec!["readelf failed".to_string()]));
    assert_eq!(
        soname,
        vec![SHORT.to_string()],
        "SONAME of {}",
        lib.display()
    );
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = shared_library();
    assert!(lib.is_file(), "{SHORT} is missing: build the cdylib first");
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("main.c");
    let wrote = std::fs::write(&src, "int main(void) { return 0; }\n");
    assert!(wrote.is_ok(), "could not write {}", src.display());
    let prog = dir.join("prog");
    let lib_dir = lib
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let status = Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg(format!("-Wl,-rpath,{lib_dir}"))
        .arg("-o")
        .arg(&prog)
        .status();
    let built = status.is_ok_and(|s| s.success());
    assert!(built, "cc failed");
    let parsed = needed_and_soname(&prog);
    let _ = std::fs::remove_dir_all(&dir);
    let needed = parsed.map(|(n, _)| n).unwrap_or_default();
    assert!(needed.contains(&SHORT.to_string()), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
