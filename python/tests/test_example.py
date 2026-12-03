# Copyright (c) 2026 Kevin J. Rice
"""Check the documented example and coverage of the Python API table."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_fluid_compressible as package

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    following = document.split(marker, 1)[1].lstrip()
    assert following.startswith("```text\n")
    output, closing, _ = following.removeprefix("```text\n").partition("```")
    assert closing and output.strip()
    return output


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output matches both documents exactly."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == expected_output(c_document, "capi/examples/example.c")
    process = subprocess.run(
        args=[sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert process.stdout == expected
    assert not process.stderr


def test_api_table_covers_all_exports() -> None:
    """Given the public exports, when reading the API table, then every name appears."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = re.findall(r"^\| `([a-zA-Z_][a-zA-Z_0-9]*)`(?:\([^|]*\))? \|", api, re.MULTILINE)
    assert len(names) == len(set(names))
    assert set(names) == set(package.__all__)
