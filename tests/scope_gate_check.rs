//! Scenarios of the scope-page versus C-header gate check (`tools/check_scope_c_forms.py`).
/// Helper that checks whether a program starts.
pub mod tool_present;
use tool_present::tool_present;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const CHECK: &str = "tools/check_scope_c_forms.py";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(scope: &str, headers: &str) -> (bool, String) {
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", CHECK, "--scope", scope, "--headers", headers])
        .output()
        .expect("python3");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("scope_gate_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn real_header_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (ok, out) = run("docs/uncertainty-scope.md", "capi/include");
    assert!(ok, "{out}");
}

#[test]
fn removed_form_fails() {
    if !tool_present("python3", "--version") {
        return;
    }
    let d = temp_dir("removed");
    for e in fs::read_dir(root().join("capi/include")).unwrap() {
        let p = e.unwrap().path();
        let text = fs::read_to_string(&p).unwrap();
        let text = text.replace("rm_comp_vibrational_gamma_f32_u", "rm_comp_x_f32_u");
        let text = text.replace("rm_comp_vibrational_gamma_u", "rm_comp_x_u");
        let text = text.replace("rm_comp_vibrational_gamma_f32_propagate", "rm_comp_x_f32_p");
        let text = text.replace("rm_comp_vibrational_gamma_propagate", "rm_comp_x_p");
        fs::write(d.join(p.file_name().unwrap()), text).unwrap();
    }
    let (ok, out) = run("docs/uncertainty-scope.md", d.to_str().unwrap());
    assert!(!ok);
    assert!(out.contains("vibrational_gamma"), "{out}");
}

#[test]
fn out_is_skipped() {
    if !tool_present("python3", "--version") {
        return;
    }
    let d = temp_dir("out");
    let scope = d.join("scope.md");
    fs::write(
        &scope,
        "| `has_form_fn` | In scope | a | b |\n| `no_form_fn` | Out of scope: helper | a | b |\n",
    )
    .unwrap();
    let h = d.join("h");
    fs::create_dir_all(&h).unwrap();
    fs::write(h.join("a.h"), "int rm_comp_has_form_fn_u(void);\n").unwrap();
    let (ok, out) = run(scope.to_str().unwrap(), h.to_str().unwrap());
    assert!(ok, "{out}");
}

#[test]
fn gate_runs_the_check() {
    if !tool_present("python3", "--version") {
        return;
    }
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(
        gate.lines()
            .any(|l| l.trim() == "python3 -I tools/check_scope_c_forms.py")
    );
}
