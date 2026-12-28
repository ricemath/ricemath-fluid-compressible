# Copyright (c) 2026 Kevin J. Rice
"""Given / When / Then tests of the same-name uncertainty sections (offline).

Feature file: tests/features/compressible_uncertain_docs.feature. The library comes from
target/release (build with the gate's cargo command). The R example runs only when Rscript and an
installed package are available through R_LIBS.
"""

import asyncio
import importlib
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import TypedDict, Unpack

import pytest


class _CommandOptions(TypedDict, total=False):
    """Options used by the shell-free command runner."""

    cwd: Path | str
    env: dict[str, str]
    timeout: float
    check: bool
    capture_output: bool
    text: bool


def _run_command(
    command: list[str | Path], **options: Unpack[_CommandOptions]
) -> subprocess.CompletedProcess[str]:
    """Run an argument vector without a shell and collect decoded output."""

    async def execute() -> subprocess.CompletedProcess[str]:
        process = await asyncio.create_subprocess_exec(
            *command,
            cwd=options.get("cwd"),
            env=options.get("env"),
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        try:
            stdout, stderr = await asyncio.wait_for(
                process.communicate(), timeout=options.get("timeout")
            )
        except TimeoutError as error:
            process.kill()
            await process.communicate()
            raise subprocess.TimeoutExpired(command, options.get("timeout")) from error
        result = subprocess.CompletedProcess(
            command, process.returncode, stdout.decode(), stderr.decode()
        )
        if options.get("check"):
            result.check_returncode()
        return result

    return asyncio.run(execute())


ROOT = Path(__file__).resolve().parents[1]
LIB = ROOT / "target/release/libricemath_fluid_compressible_capi.so"
os.environ.setdefault("RICEMATH_FLUID_COMPRESSIBLE_LIB", str(LIB))
BASE = "ece8b461c09ca1f086d9504b307fbbde4f52f6b6"
PAGES = ("python/README.md", "docs/python.md", "r/README.md")
HEADING = "## Numbers with an uncertainty (optional)"


def text(path: str) -> str:
    """Read a repository file."""
    return (ROOT / path).read_text()


def test_plain_examples_precede_uncertainty_examples() -> None:
    """Scenario: Plain examples precede uncertainty examples."""
    for page in PAGES:
        body = text(page)
        assert HEADING in body, page
        head, section = body.split(HEADING, 1)
        section = section.split("\n## ", 1)[0]
        assert "uncertain" not in head.split("```", 2)[0].lower() or page == "docs/python.md"
        first_call = re.search(r"```(?:python|r)\n", head)
        assert first_call, page
        assert "uncertain" not in head[first_call.start() : first_call.start() + 1200].lower(), page
        assert "Plain calls do not change" in section, page
        assert "side by side" in section, page
        names = set(re.findall(r"isentropic_pressure_ratio\(", section))
        assert names == {"isentropic_pressure_ratio("}, page


def test_examples_and_binding_coverage_agree() -> None:
    """Scenario: Examples and binding coverage agree."""
    section = text("python/README.md").split(HEADING, 1)[1]
    code_match = re.search(r"```python\n(.*?)```", section, re.DOTALL)
    expected_match = re.search(r"```text\n(.*?)```", section, re.DOTALL)
    assert code_match
    assert expected_match
    code = code_match[1]
    expected = expected_match[1]
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    done = _run_command(
        [sys.executable, "-c", code],
        cwd=tempfile.gettempdir(),
        env=env,
        capture_output=True,
        text=True,
        timeout=50,
        check=False,
    )
    assert done.returncode == 0, done.stderr
    assert done.stdout == expected
    names = set(
        re.findall(r"^\| `(\w+)` \| In scope", text("docs/uncertainty-scope.md"), re.MULTILINE)
    )
    sys.path.insert(0, str(ROOT / "python"))
    functions = importlib.import_module("pyrmathfluidcompressible._functions").FUNCTIONS
    native = importlib.import_module("pyrmathfluidcompressible._native").load()
    bound = {n for n in functions if not n.endswith("_f32")}
    assert len(bound) == 50
    assert bound <= names
    for name in bound:
        for suffix in ("", "_f32"):
            assert hasattr(native, f"rm_comp_{name}{suffix}"), name
            assert hasattr(native, f"rm_comp_{name}{suffix}_propagate"), name
    r_source = text("r/R/functions.R")
    for name in bound:
        assert f"r_{name}_propagate" in r_source, name
        assert f"r_{name}_f32_propagate" in r_source, name


def test_r_example_output_matches_page() -> None:
    """Scenario: Examples and binding coverage agree (the R example, when R is installed)."""
    lines = text("r/README.md").splitlines()
    start = lines.index("<!-- uncertainty example -->") + 2
    end = start + lines[start:].index("```")
    code = "\n".join(lines[start:end])
    out_start = lines.index("<!-- uncertainty output -->") + 2
    expected = lines[out_start : out_start + lines[out_start:].index("```")]
    try:
        done = _run_command(
            ["Rscript", "-e", code],
            capture_output=True,
            text=True,
            timeout=50,
            check=False,
        )
    except FileNotFoundError:
        pytest.skip("Rscript is missing")
    if "no package called" in done.stderr:
        pytest.skip("the R package is not installed in R_LIBS")
    assert done.returncode == 0, done.stderr
    assert done.stdout.splitlines() == expected


def test_generated_pages_meet_repository_standards() -> None:
    """Scenario: Generated pages meet repository standards."""
    before = text("r/README.md")
    for command in (["r/tools/generate.py"], ["tools/check_pages.py"]):
        done = _run_command(
            [sys.executable, "-I", *command],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=50,
            check=False,
        )
        assert done.returncode == 0, done.stdout + done.stderr
    assert text("r/README.md") == before


def test_combined_changes_respect_owner_guardrails() -> None:
    """Scenario: Combined changes respect owner guardrails."""
    git = ["git", "-C", str(ROOT)]
    probe = _run_command([*git, "cat-file", "-e", BASE], capture_output=True, check=False)
    if probe.returncode != 0:
        pytest.skip("the base commit is not in this checkout")
    stat = _run_command(
        [*git, "diff", "--numstat", BASE], capture_output=True, text=True, check=True
    ).stdout.splitlines()
    added = sum(int(row.split("\t")[0]) for row in stat if not row.startswith("-"))
    new_files = _run_command(
        [*git, "diff", "--diff-filter=A", "--name-only", BASE],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.split()
    patch = _run_command(
        [*git, "diff", "-U0", BASE], capture_output=True, text=True, check=True
    ).stdout
    functions = len(re.findall(r"^\+\s*(?:def|fn|pub fn) ", patch, re.MULTILINE))
    assert added <= 3000
    assert len(new_files) <= 30
    assert functions <= 50
    changed = _run_command(
        [*git, "diff", "--name-only", BASE], capture_output=True, text=True, check=True
    ).stdout.split()
    assert not [p for p in changed if p.startswith(("src/", "capi/")) or "petri" in p.lower()]


def test_complete_repository_gate_passes() -> None:
    """Scenario: Complete repository gate passes (an external run does the real check)."""
    lines = text("tools/gate.sh").rstrip("\n").splitlines()
    assert "GATE GREEN" in lines[-1]
    assert "test_bdd_compressible_uncertain_docs" not in text("tools/gate.sh")
