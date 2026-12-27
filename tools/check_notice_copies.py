"""Check that every packaged copy of NOTICE is the root NOTICE (standard-library check).

The wheel, the npm package and the C archive each carry NOTICE with the licence texts of the
compiled-in crates. This script checks that each build step copies NOTICE, that the npm package
lists it in its files, and that the C release compares it with the root file. When a packaged
copy already exists on disk, it must equal the root file byte for byte.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def check() -> list[str]:
    """Return a list of problems; an empty list means every copy is in place."""
    problems = []
    npm_script = (ROOT / "wasm/build-npm.sh").read_text(encoding="utf-8")
    if "NOTICE wasm/js/" not in npm_script:
        problems.append("wasm/build-npm.sh does not copy NOTICE into wasm/js/")
    package = json.loads((ROOT / "wasm/js/package.json").read_text(encoding="utf-8"))
    if "NOTICE" not in package.get("files", []):
        problems.append("wasm/js/package.json files does not list NOTICE")
    release = (ROOT / ".github/workflows/c-release.yml").read_text(encoding="utf-8")
    if 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"' not in release:
        problems.append("c-release.yml does not copy NOTICE into the C package")
    if 'cmp NOTICE "$package/NOTICE"' not in release:
        problems.append("c-release.yml does not compare the C package NOTICE with the root file")
    root_notice = (ROOT / "NOTICE").read_bytes()
    for copy in ("wasm/js/NOTICE", "python/NOTICE"):
        path = ROOT / copy
        if path.is_file() and path.read_bytes() != root_notice:
            problems.append(f"{copy} differs from the root NOTICE; rebuild the package")
    return problems


def main() -> int:
    """Print each problem and return 1 when there is any."""
    problems = check()
    for problem in problems:
        print(f"check_notice_copies: {problem}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
