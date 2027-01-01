# Copyright (c) 2026 Kevin J. Rice
"""Check the worked examples page: each Python block prints the result the page gives for it."""

import re
import runpy
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs" / "pages" / "examples.md"

SECTION = re.compile(r"^## (.*)$", re.MULTILINE)
PYTHON_BLOCK = re.compile(r"^```python\n(.*?)^```$", re.MULTILINE | re.DOTALL)
RUST_BLOCK = re.compile(r"^```rust\n", re.MULTILINE)
RESULT_LINE = re.compile(r"^(?:Printed|Result): `(.*)`$", re.MULTILINE)


def parse_examples(text: str) -> list[tuple[str, str | None, str | None, bool]]:
    """Return (heading, python code, result text, has rust block) for each example of the page."""
    starts = [m for m in SECTION.finditer(text)]
    examples = []
    for index, found in enumerate(starts):
        end = starts[index + 1].start() if index + 1 < len(starts) else len(text)
        body = text[found.end() : end]
        python = PYTHON_BLOCK.search(body)
        result = RESULT_LINE.search(body)
        examples.append(
            (
                found.group(1),
                python.group(1) if python else None,
                result.group(1) if result else None,
                RUST_BLOCK.search(body) is not None,
            )
        )
    return examples


def check_examples(text: str) -> list[str]:
    """Return one failure message per example that breaks the rules, naming its heading."""
    examples = parse_examples(text)
    if not examples:
        return ["the page has no example (no `## ` heading)"]
    problems = []
    for heading, code, result, has_rust in examples:
        if code is None:
            problems.append(f"{heading}: no Python block")
        elif result is None:
            problems.append(
                f"{heading}: no Printed or Result line for the Python block"
            )
        if has_rust and code is None:
            problems.append(f"{heading}: a Rust block and no Python block")
    return problems


def test_page_examples_have_python_blocks_and_results() -> None:
    """Given the worked examples page, when read, then each example has a Python block and a result."""
    if not (ROOT / "docs").is_dir():
        print("docs/ is not in this tree: the worked examples page is not checked")
        return
    assert PAGE.is_file(), "docs/pages/examples.md is missing"
    text = PAGE.read_text(encoding="utf-8")
    assert check_examples(text) == []


def test_each_python_block_prints_the_page_result(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given each example of the page, when its Python block runs, then the printed text equals the result."""
    if not (ROOT / "docs").is_dir():
        print("docs/ is not in this tree: the worked examples page is not run")
        return
    assert PAGE.is_file(), "docs/pages/examples.md is missing"
    examples = parse_examples(PAGE.read_text(encoding="utf-8"))
    assert examples, "the page has no example (no `## ` heading)"
    for number, (heading, code, result, _) in enumerate(examples):
        assert code is not None, f"{heading}: no Python block"
        assert result is not None, f"{heading}: no Printed or Result line"
        script = tmp_path / f"example_{number}.py"
        script.write_text(code, encoding="utf-8")
        capsys.readouterr()
        runpy.run_path(str(script))
        printed = capsys.readouterr().out
        assert printed == result + "\n", (
            f"{heading}: printed {printed!r}, page gives {result!r}"
        )


def test_a_rust_only_example_is_reported_with_its_heading() -> None:
    """Given an example with a Rust block and no Python block, when checked, then its heading is named."""
    text = "# Title\n\n## Find a thing\n\n```rust\nlet x = 1;\n```\n\nResult: `x = 1`\n"
    problems = check_examples(text)
    assert problems == [
        "Find a thing: no Python block",
        "Find a thing: a Rust block and no Python block",
    ]


def test_a_page_without_examples_fails() -> None:
    """Given a page with no example, when checked, then the check reports it."""
    assert check_examples("# Worked examples\n\nNo example here.\n") == [
        "the page has no example (no `## ` heading)"
    ]
