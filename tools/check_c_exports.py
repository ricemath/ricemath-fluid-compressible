"""Check that the C header(s) and the exported C functions of a static library list the same names.

Usage: python3 -I tools/check_c_exports.py <static-library> <header> [<header> ...]

Exports: `nm -g --defined-only <library>`, each symbol of type T whose name starts with rm_
(on macOS one leading underscore is removed first).
Declarations: the headers with comments, preprocessor lines and typedef statements removed; a name
that starts with rm_ and is directly followed by `(` at file level (outside braces and parentheses)
and is not a definition with a body or a static function.

Prints each name in one list only and exits 1. Also exits 1 when a list is empty or nm is missing.
Standard library only.
"""

import asyncio
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import TypedDict, Unpack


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


NAME_CALL = re.compile(r"\b(rm_\w+)\s*\(")


def exported_names(library: str, platform: str | None = None) -> set[str]:
    """Return the set of rm_ function names defined in the static library (type T)."""
    if shutil.which("nm") is None:
        msg = "nm is not installed"
        raise RuntimeError(msg)
    result = _run_command(
        ["nm", "-g", "--defined-only", library],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        msg = f"nm failed on {library}: {result.stderr.strip()}"
        raise RuntimeError(msg)
    if platform is None:
        platform = sys.platform
    names = set()
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith("rm_"):
            names.add(name)
    return names


def strip_comments_and_preprocessor(text: str) -> str:
    """Remove comments, line continuations, and preprocessor lines from C header text."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", " ", text)
    text = re.sub(r"\\\n", " ", text)
    kept = ["" if line.lstrip().startswith("#") else line for line in text.split("\n")]
    text = "\n".join(kept)
    # The C++ linkage block `extern "C" {` is not a declaration scope: remove it and its closing brace.
    text, opened = re.subn(r'extern\s+"C"\s*\{', " ", text)
    if opened:
        closing = text.rfind("}")
        if closing >= 0:
            text = text[:closing] + " " + text[closing + 1 :]
    return text


def _statement_start(text: str, pos: int) -> int:
    """Index where the statement that contains pos starts (after the last ; { or })."""
    start = 0
    for ch in ";{}":
        start = max(start, text.rfind(ch, 0, pos) + 1)
    return start


def _matching_close(text: str, open_index: int) -> int | None:
    """Index of the parenthesis that closes the one at open_index, or None."""
    depth = 0
    for index in range(open_index, len(text)):
        if text[index] == "(":
            depth += 1
        elif text[index] == ")":
            depth -= 1
            if depth == 0:
                return index
    return None


def _is_declaration(clean: str, match: re.Match[str]) -> bool:
    """Return True when the rm_ call at match is a file-level declaration, not a typedef, static
    function or definition.
    """
    pos = match.start()
    prefix = clean[:pos]
    if prefix.count("(") != prefix.count(")") or prefix.count("{") != prefix.count("}"):
        return False
    tokens = re.findall(r"\w+", clean[_statement_start(clean, pos) : pos])
    if "typedef" in tokens or "static" in tokens:
        return False
    end = _matching_close(clean, match.end() - 1)
    if end is None:
        return False
    return not clean[end + 1 :].lstrip().startswith("{")


def declared_names(text: str) -> set[str]:
    """Return the set of rm_ names declared at file level in header text."""
    clean = strip_comments_and_preprocessor(text)
    return {match.group(1) for match in NAME_CALL.finditer(clean) if _is_declaration(clean, match)}


def header_names(paths: list[str]) -> set[str]:
    """Return header names."""
    names = set()
    for path in paths:
        with Path(path).open(encoding="utf-8") as handle:
            names |= declared_names(handle.read())
    return names


def main(argv: list[str]) -> int:
    """Run the generator or checker."""
    if len(argv) < 3:
        print(
            "usage: check_c_exports.py <static-library> <header> [<header> ...]",
            file=sys.stderr,
        )
        return 2
    library, headers = argv[1], argv[2:]
    try:
        exported = exported_names(library)
    except (RuntimeError, OSError) as error:
        print(f"check_c_exports: {error}", file=sys.stderr)
        return 1
    declared = header_names(headers)
    if not exported:
        print(
            f"check_c_exports: no rm_ function is exported by {library}",
            file=sys.stderr,
        )
        return 1
    if not declared:
        print(
            "check_c_exports: no rm_ declaration is found in the headers",
            file=sys.stderr,
        )
        return 1
    problems = 0
    for name in sorted(exported - declared):
        print(f"{name}: exported, not in the header")
        problems += 1
    for name in sorted(declared - exported):
        print(f"{name}: in the header, not exported")
        problems += 1
    if problems:
        return 1
    print(f"header equals exports: {len(exported)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
