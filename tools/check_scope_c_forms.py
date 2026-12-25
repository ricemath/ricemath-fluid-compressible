"""Gate check: each In scope function of the scope page has a C _u or _propagate form.

Usage: python3 -I tools/check_scope_c_forms.py [--scope FILE] [--headers DIR]
Reads the scope page and the C headers only. A row marked "Out of scope" is skipped.
Prints "missing C form: <name>" for each function with no form; exit 1 if any, else 0.
Standard library only.
"""

import argparse
import re
import sys
from pathlib import Path

ROW = re.compile(r"^\|\s*`([a-z][a-z0-9_]*)`\s*\|\s*(In scope|Out of scope)\b", re.MULTILINE)


def in_scope(scope_text: str) -> list[str]:
    """Return the names of rows marked In scope."""
    return sorted({m.group(1) for m in ROW.finditer(scope_text) if m.group(2) == "In scope"})


def strip_comments(text: str) -> str:
    """Remove C block and line comments."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", " ", text)


def missing(scope: str | Path, headers: str | Path) -> list[str]:
    """Return in-scope names with no _u and no _propagate form in the headers."""
    text = "\n".join(strip_comments(p.read_text()) for p in sorted(Path(headers).glob("*.h")))
    return [
        name
        for name in in_scope(Path(scope).read_text())
        if not re.search(rf"\brm_comp_{name}(?:_f32)?_(?:u|propagate)\s*\(", text)
    ]


def main() -> int:
    """Run the check; return the exit code."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--scope", default="docs/uncertainty-scope.md")
    ap.add_argument("--headers", default="capi/include")
    a = ap.parse_args()
    if not in_scope(Path(a.scope).read_text()):
        print("scope page lists no In scope function", file=sys.stderr)
        return 1
    names = missing(a.scope, a.headers)
    for n in names:
        print(f"missing C form: {n}")
    return 1 if names else 0


if __name__ == "__main__":
    sys.exit(main())
