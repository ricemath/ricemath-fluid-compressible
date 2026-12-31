//! tools/lint.sh in a temporary git repository with two language folders and a false linter on a
//! small PATH of its own: the test needs no real lint tool.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The root of the repository, or `None` (with a message) when the folder tools/ is not there,
/// as in the unpacked crate file.
fn script() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("lint_script: no tools/ folder (packaged crate): test skipped");
        return None;
    }
    let script = root.join("tools/lint.sh");
    assert!(script.is_file(), "tools/lint.sh is missing");
    Some(script)
}

struct Sandbox {
    dir: PathBuf,
    bin: PathBuf,
}

impl Sandbox {
    fn new(name: &str, script: &Path, with_cobc: bool) -> Sandbox {
        let dir = std::env::temp_dir().join(format!("lint_script_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let bin = dir.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(dir.join("home")).unwrap();
        for tool in [
            "git", "sh", "mktemp", "grep", "sort", "cut", "cat", "rm", "touch", "sed", "dirname",
            "printf", "test", "env",
        ] {
            for place in ["/usr/bin", "/bin"] {
                let real = Path::new(place).join(tool);
                if real.exists() {
                    let _ = symlink(&real, bin.join(tool));
                    break;
                }
            }
        }
        let fake = "#!/bin/sh\nif [ -e \"$FAKE_FINDING\" ]; then echo 'fake finding' >&2; exit 1; fi\nexit 0\n";
        let mut tools = vec!["cc", "c++"];
        if with_cobc {
            tools.push("cobc");
        }
        for tool in tools {
            let path = bin.join(tool);
            fs::write(&path, fake).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::create_dir_all(dir.join("repo/tools")).unwrap();
        fs::copy(script, dir.join("repo/tools/lint.sh")).unwrap();
        let sandbox = Sandbox { dir, bin };
        for (path, text) in [
            ("repo/capi/a.c", "int a;\n"),
            ("repo/cobol/b.cob", "       IDENTIFICATION DIVISION.\n"),
        ] {
            let file = sandbox.dir.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        sandbox.git(&["init", "-q"]);
        sandbox.git(&["add", "-A"]);
        sandbox.git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "first",
        ]);
        // A new repository has no shared branch: make this commit the shared one.
        sandbox.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        sandbox
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new(self.bin.join("git"))
            .args(args)
            .current_dir(self.dir.join("repo"))
            .env("HOME", self.dir.join("home"))
            .env("PATH", &self.bin)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    }

    /// Runs the script; returns (exit code, output of both streams).
    fn run(&self, args: &[&str], finding: bool) -> (i32, String) {
        let marker = self.dir.join("finding");
        if finding {
            fs::write(&marker, "x").unwrap();
        } else {
            let _ = fs::remove_file(&marker);
        }
        let out = Command::new(self.bin.join("sh"))
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(self.dir.join("repo"))
            .env_clear()
            .env("HOME", self.dir.join("home"))
            .env("PATH", &self.bin)
            .env("FAKE_FINDING", &marker)
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.code().unwrap_or(-1), text)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn clean_branch_names_no_language() {
    let Some(script) = script() else { return };
    let sandbox = Sandbox::new("clean", &script, true);
    let (code, text) = sandbox.run(&[], false);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("is done"), "{text}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(script) = script() else { return };
    let sandbox = Sandbox::new("new", &script, true);
    fs::write(
        sandbox.dir.join("repo/cobol/c.cob"),
        "       IDENTIFICATION DIVISION.\n",
    )
    .unwrap();
    let (code, text) = sandbox.run(&[], false);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: cobol is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some(script) = script() else { return };
    let sandbox = Sandbox::new("finding", &script, true);
    let (code, text) = sandbox.run(&["cobol"], true);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: cobol has findings"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn missing_tool_is_an_error() {
    let Some(script) = script() else { return };
    let sandbox = Sandbox::new("missing", &script, false);
    let (code, text) = sandbox.run(&["cobol"], false);
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("cobc"), "{text}");
}
