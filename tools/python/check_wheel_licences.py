"""Check that every wheel in a folder carries the licence files of the repository root.

Each wheel must hold `*.dist-info/licenses/<name>` for LICENSE-MIT, LICENSE-APACHE and NOTICE, and
each copy must equal the root file after line ends are made the same (Windows can change them).
Usage: check_wheel_licences.py FOLDER. Standard library only. Exit 1 on any problem.
"""

import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF and CR line ends made LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def problems_in(wheel: Path, root: Path = ROOT) -> list[str]:
    """Return the problems of one wheel; an empty list means it carries every licence file."""
    found = []
    with zipfile.ZipFile(wheel) as archive:
        for name in FILES:
            wanted = normal((root / name).read_bytes())
            members = [m for m in archive.namelist() if m.endswith(".dist-info/licenses/" + name)]
            if not members:
                found.append(f"{wheel.name}: no *.dist-info/licenses/{name}")
                continue
            found.extend(
                f"{wheel.name}: {member} differs from the root {name}"
                for member in members
                if normal(archive.read(member)) != wanted
            )
    return found


def main(argv: list[str]) -> int:
    """Check each .whl in the folder argv[1]; print each problem; return 1 when there is any."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl in {argv[1]}", file=sys.stderr)
        return 1
    problems = [p for wheel in wheels for p in problems_in(wheel)]
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
