# Copyright (c) 2026 Kevin J. Rice
"""Check four-thread result bits and preservation of the disabled GIL."""

import asyncio
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import TypedDict, Unpack

from .test_replay import read_lines, results_path
from .test_threads import outcome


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


THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when four threads run them, then each result has the serial bits."""
    lines, _ = read_lines(results_path())
    assert lines
    serial = [outcome(line) for line in lines]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        threaded = list(executor.map(outcome, lines))
    for line, want, got in zip(lines, serial, threaded, strict=True):
        assert got == want, f"{line}: serial {want}, threaded {got}"


def test_import_keeps_the_gil_off() -> None:
    """Given a free-threaded run with the GIL off, when the package imports, then it stays off."""
    probe = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "if check is None or check():\n"
        "    print('SKIP')\n"
        "else:\n"
        "    import pyrmathfluidcompressible\n"
        "    assert not sys._is_gil_enabled(), 'the import turned the GIL on'\n"
        "    print('OK')\n"
    )
    done = _run_command([sys.executable, "-c", probe], capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    assert done.stdout.strip() in {"OK", "SKIP"}
