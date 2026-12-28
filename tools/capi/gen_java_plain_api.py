"""Write tests/data/java_plain_api.txt: the public static signatures of the plain Java binding.

The rows come from the file as it was before the measured overloads were added (git revision given
as the first argument, default b8ee4c98^). The Java compatibility test compares them with the
current binding. Standard library only.
"""

import asyncio
import re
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


REV = sys.argv[1] if len(sys.argv) > 1 else "b8ee4c98^"
PATH = "java/src/main/java/com/ricemath/fluidcompressible/FluidCompressible.java"
text = _run_command(
    ["git", "show", f"{REV}:{PATH}"], check=True, capture_output=True, text=True
).stdout
rows = []
for m in re.finditer(
    (
        "public static "
        "(double|float|int|long|boolean|String|void|FluidCompressible"
        "Exception\\.Kind) (\\w+)\\(([^)]*)\\)"
    ),
    text,
):
    params = ",".join(p.strip().rsplit(" ", 1)[0] for p in m.group(3).split(",") if p.strip())
    rows.append(f"{m.group(1).rsplit('.', 1)[-1]} {m.group(2)}({params})")
Path("tests/data/java_plain_api.txt").write_text("".join(r + "\n" for r in sorted(rows)))
