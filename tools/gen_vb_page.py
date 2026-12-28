"""Write vb/README.md: the function table and details come from functions.md and the C# sources.

Run: python3 -I tools/gen_vb_page.py [--check]
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_pages import crate_functions, norm, plain_words  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "vb/README.md"
BEGIN = "<!-- BEGIN FUNCTION TABLE: written by tools/gen_vb_page.py, do not edit -->"
END = "<!-- END FUNCTION TABLE -->"


def pascal(name: str) -> str:
    """Return the C# name of a snake_case C name."""
    return "".join(p[:1].upper() + p[1:] for p in name.split("_"))


def csharp_names() -> set[str]:
    """Return the public static method names of the C# class."""
    names: set[str] = set()
    for path in sorted((ROOT / "csharp/src").glob("*.cs")):
        names |= set(re.findall(r"public static [\w\[\],?<>]+ (\w+)\(", path.read_text()))
    return names


def region() -> str:
    """Write the text between the two marker comments."""
    funcs = crate_functions((ROOT / "src/lib.rs").read_text())
    words = plain_words((ROOT / "docs/pages/functions.md").read_text())
    have = {norm(n): n for n in csharp_names()}
    rows, details, missing = [], [], []
    for fn in funcs:
        name = have.get(norm(fn))
        if name is None or norm(fn) not in words:
            missing.append(fn)
            continue
        rows.append(f"| `{name}` | `{fn}` |")
        details.append(f"### {name}\n\n{words[norm(fn)]}\n")
    table = "| Function | C function |\n| --- | --- |\n" + "\n".join(rows)
    skip = f"Not in this language: {', '.join(missing)}\n\n" if missing else ""
    return f"{BEGIN}\n\n{table}\n\n## Function details\n\n" + "\n".join(details) + f"\n{skip}{END}"


def main(argv: list[str]) -> int:
    """Rewrite the region of the page, or check that it is current."""
    text = PAGE.read_text()
    start, stop = text.find(BEGIN), text.find(END)
    if start < 0 or stop < 0:
        print("ERROR: the page has no function table markers")
        return 1
    new = text[:start] + region() + text[stop + len(END):]
    if "--check" in argv:
        if new != text:
            print("ERROR: vb/README.md is not current: run tools/gen_vb_page.py")
            return 1
        return 0
    PAGE.write_text(new)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
