#!/usr/bin/env python3
"""Check .github/workflows/*.yml for common YAML/workflow line faults (stdlib only)."""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ONE_LINE_KEY_RE = re.compile(r"^(\s*(?:-\s+)?)(run|name):\s+(.*)$")
STEP_START_RE = re.compile(r"^(\s*)-\s+(.*)$")
KEY_RE = re.compile(r"^(\s*)([A-Za-z0-9_-]+):\s*(.*)$")


def _check_one_line_key(path: Path, lineno: int, line: str) -> str | None:
    """Return an error if a one-line run:/name: value has ': ' or trailing ':'."""
    m_one = ONE_LINE_KEY_RE.match(line)
    if not m_one:
        return None
    key = m_one.group(2)
    val = m_one.group(3).strip()
    if (
        val
        and not val.startswith(("'", '"', "|", ">", "#"))
        and (": " in val or val.endswith(":"))
    ):
        return (
            f"{path}:{lineno}: one-line {key}: value must be quoted or a "
            f"block scalar when it contains ': ' or ends with ':'"
        )
    return None


@dataclass
class _StepTracker:
    """Track step-level uses: vs shell:/run: state within a steps: block."""

    path: Path
    in_steps: bool = False
    steps_indent: int = -1
    step_indent: int = -1
    step_has_uses: bool = False
    step_has_run_or_shell: tuple[int, str] | None = None
    step_uses_line: int = 0

    def reset_step(self, step_indent: int = -1) -> None:
        self.step_indent = step_indent
        self.step_has_uses = False
        self.step_has_run_or_shell = None

    def flush(self, errors: list[str]) -> None:
        if self.step_has_uses and self.step_has_run_or_shell is not None:
            err_line, err_key = self.step_has_run_or_shell
            errors.append(
                f"{self.path}:{err_line}: step with uses: (line {self.step_uses_line}) "
                f"must not also have {err_key}:"
            )

    def record_key(self, lineno: int, key: str) -> None:
        if key == "uses":
            self.step_has_uses = True
            self.step_uses_line = lineno
        elif key in ("shell", "run"):
            self.step_has_run_or_shell = (lineno, key)

    def process_line(self, lineno: int, line: str, indent: int, errors: list[str]) -> None:
        if self.in_steps and indent <= self.steps_indent and not line.lstrip(" ").startswith("- "):
            self.flush(errors)
            self.in_steps = False
            self.steps_indent = -1
            self.reset_step()

        if not self.in_steps:
            m_key = KEY_RE.match(line)
            if m_key and m_key.group(2) == "steps":
                self.in_steps = True
                self.steps_indent = indent
                self.reset_step()
            return

        m_step = STEP_START_RE.match(line)
        if m_step and self.step_indent in (-1, indent):
            self.flush(errors)
            self.reset_step(step_indent=indent)
            m_rest = KEY_RE.match(" " * (indent + 2) + m_step.group(2))
            if m_rest:
                self.record_key(lineno, m_rest.group(2))
            return

        if self.step_indent != -1 and indent == self.step_indent + 2:
            m_key = KEY_RE.match(line)
            if m_key:
                self.record_key(lineno, m_key.group(2))


def check_file(path: Path) -> list[str]:
    """Return a list of error messages for a single workflow YAML file."""
    errors: list[str] = []
    tracker = _StepTracker(path=path)

    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue

        err = _check_one_line_key(path, lineno, line)
        if err is not None:
            errors.append(err)

        indent = len(line) - len(line.lstrip(" "))
        tracker.process_line(lineno, line, indent, errors)

    if tracker.in_steps:
        tracker.flush(errors)

    return errors


def main(argv: list[str]) -> int:
    """Validate workflow files passed on the command line or all .github/workflows/*.yml."""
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
