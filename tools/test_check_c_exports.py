"""Unit tests of the header reader in tools/check_c_exports.py (standard library, unittest).

Run: python3 -I tools/test_check_c_exports.py
"""

import asyncio
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import TypedDict, Unpack

sys.path.insert(0, str(Path(__file__).resolve().parent))

import check_c_exports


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


class HeaderReaderTest(unittest.TestCase):
    """Represent HeaderReaderTest."""

    def names(self, text: str) -> set[str]:
        """Return names."""
        return check_c_exports.declared_names(text)

    def test_name_in_comment_is_not_a_declaration(self) -> None:
        """Check name in comment is not a declaration."""
        text = "/* rm_comp_ghost(double x) is only a comment */\n// rm_comp_also_ghost(void);\n"
        assert self.names(text) == set()

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        """Check callback parameter is not a declaration."""
        text = (
            "int32_t rm_comp_real(double x, int32_t (*rm_cb_param)(double), double *out);\n"
            "int32_t rm_comp_with_callback(void (*on_done)(rm_comp_error_detail *detail));\n"
        )
        assert self.names(text) == {"rm_comp_real", "rm_comp_with_callback"}

    def test_declaration_over_three_lines_is_one_name(self) -> None:
        """Check declaration over three lines is one name."""
        text = "int32_t rm_comp_long_name(\n    double gamma,\n    double mach);\n"
        assert self.names(text) == {"rm_comp_long_name"}

    def test_macro_is_not_a_declaration(self) -> None:
        """Check macro is not a declaration."""
        text = (
            "#define RM_COMP_MACRO(x) rm_comp_from_macro(x)\n"
            "#define RM_LONG(x) \\\n"
            "    rm_comp_from_continued_macro(x)\n"
            "int32_t rm_comp_declared(double x);\n"
        )
        assert self.names(text) == {"rm_comp_declared"}

    def test_typedef_is_not_a_declaration(self) -> None:
        """Check typedef is not a declaration."""
        text = (
            "typedef int32_t (*rm_comp_fn_ptr)(double);\n"
            "typedef void rm_comp_typedef_fn(int32_t);\n"
            "typedef struct { int32_t (*rm_comp_field)(double); } rm_comp_struct;\n"
        )
        assert self.names(text) == set()

    def test_static_inline_function_is_not_a_declaration(self) -> None:
        """Check static inline function is not a declaration."""
        text = (
            "static inline int32_t rm_comp_inline(double x) { return (int32_t)x; }\n"
            "static int32_t rm_comp_static(double x);\n"
            "int32_t rm_comp_plain(double x);\n"
        )
        assert self.names(text) == {"rm_comp_plain"}

    def test_extern_c_block_is_read_as_file_level(self) -> None:
        """Check extern c block is read as file level."""
        text = (
            "#ifdef __cplusplus\n"
            'extern "C" {\n'
            "#endif\n"
            "int32_t rm_comp_inside(double x);\n"
            "#ifdef __cplusplus\n"
            "}\n"
            "#endif\n"
        )
        assert self.names(text) == {"rm_comp_inside"}

    def test_name_without_rm_prefix_is_ignored(self) -> None:
        """Check name without rm prefix is ignored."""
        text = "int32_t other_function(double x);\n"
        assert self.names(text) == set()


class CommandLineTest(unittest.TestCase):
    """Runs the script on the real library, when it is built, and on a copy of a header."""

    ROOT = Path(__file__).resolve().parents[1]
    LIBRARY = ROOT / ("target") / ("release") / ("libricemath_fluid_compressible_capi.a")
    HEADERS = (
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible.h")),
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_uncertain.h")),
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_uncertain_calls.h")),
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_x28.h")),
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_nozzle_pipeline.h")),
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_pipe_flow.h")),
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_uncertain_x28.h")),
    )

    def run_check(self, headers: list[Path] | tuple[Path, ...]) -> subprocess.CompletedProcess[str]:
        """Return run check."""
        return _run_command(
            [
                sys.executable,
                "-I",
                (self.ROOT / ("tools") / ("check_c_exports.py")),
                self.LIBRARY,
                *headers,
            ],
            capture_output=True,
            text=True,
            check=False,
        )

    @unittest.skipUnless(Path(LIBRARY).exists(), "the release library is not built")
    def test_real_headers_equal_exports(self) -> None:
        """Check real headers equal exports."""
        result = self.run_check(self.HEADERS)
        assert result.returncode == 0, result.stdout + result.stderr

    @unittest.skipUnless(Path(LIBRARY).exists(), "the release library is not built")
    def test_one_removed_declaration_exits_1(self) -> None:
        """Check one removed declaration exits 1."""
        source = self.ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_x28.h")
        with source.open(encoding="utf-8") as handle:
            lines = handle.readlines()
        kept = [line for line in lines if "rm_comp_vibrational_normal_shock(double" not in line]
        assert len(lines) - len(kept) == 1
        with tempfile.TemporaryDirectory() as directory:
            copy = Path(directory) / "x28_copy.h"
            with copy.open("w", encoding="utf-8") as handle:
                handle.writelines(kept)
            headers = [h for h in self.HEADERS if not str(h).endswith("x28.h")] + [copy]
            result = self.run_check(headers)
        assert result.returncode == 1
        assert "rm_comp_vibrational_normal_shock: exported, not in the header" in result.stdout


if __name__ == "__main__":
    unittest.main()
