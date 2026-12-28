"""Fail when user-facing text names work items of the build.

Standard library only. Checks the pages a user reads and the citation fields of spec/:
`plan row`, a task name that starts with COMPRESSIBLE-, and `Row ` or `task ` before such a name.
Code blocks, cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/ and docs/sources/
are not read. Run `python3 -I tools/check_user_text.py --self-test` for the self-test.
"""

import re
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes under docs/*.md that no page links to: not user text, so not checked. Each has a reason.
WORK_NOTES = {
    "docs/worker-notes/demand-086bde8ffb2f4049864c6ccbb578dd14.md": "run notes of one factory run; no page links to it",
}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bCOMPRESSIBLE(?:-[A-Z0-9]+){3,}")
TASK_WORD = re.compile(r"\b(?:Row|[Tt]ask) +`?COMPRESSIBLE-[A-Z0-9-]+")
CITATION = re.compile(r"^\s*-?\s*(source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(//!|///)")


def problems(line: str) -> list[str]:
    """Return problems."""
    found = []
    if PLAN_ROW.search(line):
        found.append("`plan row` is not allowed in user text")
    if TASK_NAME.search(line):
        found.append("task name is not allowed in user text")
    if TASK_WORD.search(line):
        found.append("`Row ` or `task ` before a task name is not allowed in user text")
    return found


def scan_lines(lines: list[str], name: str, keep: Callable[[str], bool] | None=None) -> list[str]:
    """Return scan lines."""
    bad = []
    in_code = False
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if in_code or (keep is not None and not keep(line)):
            continue
        for reason in problems(line):
            bad.append(f"{name}:{number}: {reason}")
    return bad


def targets() -> list[Path]:
    """Return targets."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    files += [
        p
        for folder in ("docs/pages", "docs/guide", "docs/validation")
        for p in sorted((ROOT / folder).rglob("*"))
    ]
    return [f for f in files if f.is_file() and rel(f) not in WORK_NOTES]


def rel(path: Path) -> str:
    """Return rel."""
    return path.relative_to(ROOT).as_posix()


def check_repo() -> list[str]:
    """Return check repo."""
    bad = []
    for path in targets():
        if path.suffix in (".md", ".html", ".txt", ".rst", ".yaml"):
            lines = path.read_text(encoding="utf-8").splitlines()
            bad += scan_lines(lines, rel(path))
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        lines = path.read_text(encoding="utf-8").splitlines()
        bad += scan_lines(
            lines, rel(path), lambda line: CITATION.match(line) is not None
        )
    for path in sorted((ROOT / "src").rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        bad += scan_lines(
            lines, rel(path), lambda line: DOC_COMMENT.match(line) is not None
        )
    return bad


def self_test() -> None:
    """Return self test."""
    assert problems("see the plan row FLUID-3"), "plan row must fail"
    assert problems("Task `COMPRESSIBLE-PIPE-FLOW-WITH-FRICTION-RS`"), (
        "task name must fail"
    )
    assert problems("the task COMPRESSIBLE-PIPE-FLOW-WITH-FRICTION-RS"), (
        "task word must fail"
    )
    assert problems("the Row COMPRESSIBLE-PIPE-FLOW"), "Row word must fail"
    assert not problems("RM-IF-OK names a COBOL routine"), "a COBOL name must pass"
    assert not problems("NACA Report 1135 (public domain; not on this machine)"), (
        "clean citation must pass"
    )
    print("check_user_text: self-test passed")


def main() -> int:
    """Run the generator or checker."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    bad = check_repo()
    for line in bad:
        print(line, file=sys.stderr)
    if bad:
        print(f"check_user_text: {len(bad)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
