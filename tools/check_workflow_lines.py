#!/usr/bin/env python3
"""Check .github/workflows/*.yml for common YAML/workflow line faults (stdlib only)."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ONE_LINE_KEY_RE = re.compile(r"^(\s*(?:-\s+)?)(run|name):\s+(.*)$")
STEP_START_RE = re.compile(r"^(\s*)-\s+(.*)$")
KEY_RE = re.compile(r"^(\s*)([A-Za-z0-9_-]+):\s*(.*)$")


def check_file(path: Path) -> list[str]:
    """Return a list of error messages for a single workflow YAML file."""
    errors: list[str] = []
    lines = path.read_text(encoding="utf-8").splitlines()

    in_steps = False
    steps_indent = -1
    step_indent = -1
    step_has_uses = False
    step_has_run_or_shell: tuple[int, str] | None = None
    step_uses_line = 0

    def flush_step() -> None:
        if step_has_uses and step_has_run_or_shell is not None:
            err_line, err_key = step_has_run_or_shell
            errors.append(
                f"{path}:{err_line}: step with uses: (line {step_uses_line}) "
                f"must not also have {err_key}:"
            )

    for lineno, line in enumerate(lines, start=1):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue

        indent = len(line) - len(line.lstrip(" "))

        # Rule (a): one-line run: or name: value with ': ' or trailing ':'
        m_one = ONE_LINE_KEY_RE.match(line)
        if m_one:
            key = m_one.group(2)
            val = m_one.group(3).strip()
            if val and not val.startswith(("'", '"', "|", ">", "#")):
                if ": " in val or val.endswith(":"):
                    errors.append(
                        f"{path}:{lineno}: one-line {key}: value must be quoted or a "
                        f"block scalar when it contains ': ' or ends with ':'"
                    )

        # Rule (b): step with uses: must not also have shell: or run:
        if in_steps and indent <= steps_indent and not line.lstrip(" ").startswith("- "):
            flush_step()
            in_steps = False
            steps_indent = -1
            step_indent = -1
            step_has_uses = False
            step_has_run_or_shell = None

        if not in_steps:
            m_key = KEY_RE.match(line)
            if m_key and m_key.group(2) == "steps":
                in_steps = True
                steps_indent = indent
                step_indent = -1
                step_has_uses = False
                step_has_run_or_shell = None
            continue

        m_step = STEP_START_RE.match(line)
        if m_step and (step_indent == -1 or indent == step_indent):
            flush_step()
            step_indent = indent
            step_has_uses = False
            step_has_run_or_shell = None
            rest = m_step.group(2)
            m_rest = KEY_RE.match(" " * (indent + 2) + rest)
            if m_rest:
                k = m_rest.group(2)
                if k == "uses":
                    step_has_uses = True
                    step_uses_line = lineno
                elif k in ("shell", "run"):
                    step_has_run_or_shell = (lineno, k)
            continue

        if step_indent != -1 and indent == step_indent + 2:
            m_key = KEY_RE.match(line)
            if m_key:
                k = m_key.group(2)
                if k == "uses":
                    step_has_uses = True
                    step_uses_line = lineno
                elif k in ("shell", "run"):
                    step_has_run_or_shell = (lineno, k)

    if in_steps:
        flush_step()

    return errors


def main(argv: list[str]) -> int:
    paths = [Path(a) for a in argv] if argv else sorted(Path(".github/workflows").glob("*.yml"))
    if not paths:
        print("check_workflow_lines: no workflow files found", file=sys.stderr)
        return 1

    all_errors: list[str] = []
    for path in paths:
        all_errors.extend(check_file(path))

    if all_errors:
        for err in all_errors:
            print(err, file=sys.stderr)
        return 1

    print(f"check_workflow_lines: {len(paths)} workflow file(s) OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
