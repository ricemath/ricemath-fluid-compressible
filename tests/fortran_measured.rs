//! Runs the Fortran measured-generic check (`fortran/test/measured.f90`), which reads
//! `tests/data/uncertain_reference.tsv`. The test is skipped when the program is not built
//! (Fortran tools are optional, as in the gate; the gate runs `fpm test`).
use std::path::Path;
use std::process::Command;

#[test]
fn fortran_measured_matches_reference_table() {
    let Ok(dir) = std::fs::read_dir("fortran/build") else {
        eprintln!("SKIPPED: Fortran tests not built");
        return;
    };
    let mut bin = None;
    for d in dir.flatten() {
        let p = d.path().join("test/measured");
        if Path::new(&p).exists() {
            bin = Some(p);
        }
    }
    let Some(bin) = bin else {
        eprintln!("SKIPPED: Fortran measured check not built");
        return;
    };
    let out = Command::new(bin.canonicalize().unwrap())
        .current_dir("fortran")
        .env("LD_LIBRARY_PATH", "../target/release")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("measured: ok"), "{text}");
}
