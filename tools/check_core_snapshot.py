"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails, and the message names the file. Standard library only.
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_want(snap: Path) -> dict[str, str]:
    """Return the wanted digest of each path named in SNAPSHOT."""
    want: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            want[parts[2]] = parts[1]
    return want


def scan(folder: Path, want: dict[str, str]) -> tuple[list[str], set[str]]:
    """Walk the folder; report links and extra files, and return the regular files seen."""
    problems: list[str] = []
    seen: set[str] = set()
    for dirpath, dirnames, filenames in os.walk(folder, followlinks=False):
        for name in dirnames + filenames:
            full = Path(dirpath) / name
            rel = full.relative_to(folder).as_posix()
            if full.is_symlink():
                problems.append(f"{rel}: is a link")
            elif full.is_file() and rel != "SNAPSHOT":
                seen.add(rel)
                if rel not in want:
                    problems.append(f"{rel}: extra file")
    return problems, seen


def check(folder: Path) -> list[str]:
    """Return one problem line for each file that differs from SNAPSHOT."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    want = read_want(snap)
    problems, seen = scan(folder, want)
    for rel, digest in sorted(want.items()):
        full = folder / rel
        if rel not in seen:
            if not full.is_symlink():
                problems.append(f"{rel}: missing file")
            continue
        if hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed file")
    return problems


def run(folder: Path) -> int:
    """Check a folder and print each problem; return the exit code."""
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    return 1 if problems else 0


def self_test() -> int:
    """Check that each kind of change to a copy below target/ is found."""
    work = ROOT / "target" / "core-snapshot-self-test"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    try:
        def fresh() -> Path:
            dst = work / "copy"
            if dst.exists():
                shutil.rmtree(dst)
            shutil.copytree(DEFAULT, dst)
            return dst

        assert not check(fresh()), "an unchanged copy must pass"
        d = fresh()
        with (d / "src" / "measured.rs").open("ab") as f:
            f.write(b" ")
        r = check(d)
        assert r, r
        assert "src/measured.rs" in r[0], r
        d = fresh()
        (d / "src" / "extra.rs").write_text("x", encoding="utf-8")
        assert any("src/extra.rs" in x for x in check(d))
        d = fresh()
        (d / "src" / "rules.rs").unlink()
        assert any("src/rules.rs" in x for x in check(d))
        d = fresh()
        (d / "src" / "rules.rs").unlink()
        (d / "src" / "rules.rs").symlink_to("lib.rs")
        assert any("src/rules.rs" in x for x in check(d))
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(run(Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT))
