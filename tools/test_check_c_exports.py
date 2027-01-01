"""Unit tests of the header reader in tools/check_c_exports.py (standard library, unittest).

Run: python3 -I tools/test_check_c_exports.py
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import check_c_exports
from check_c_exports import _run_command


class HeaderReaderTest(unittest.TestCase):
    """Represent HeaderReaderTest."""

    def test_header_declarations(self) -> None:
        """Check all supported declaration forms and ignored C constructs."""
        cases = (
            (
                "name_in_comment_is_not_a_declaration",
                "/* rm_comp_ghost(double x) is only a comment */\n// rm_comp_also_ghost(void);\n",
                set(),
            ),
            (
                "callback_parameter_is_not_a_declaration",
                (
                    "int32_t rm_comp_real(double x, int32_t (*rm_cb_param)(double), double *out);\n"
                    "int32_t rm_comp_with_callback(void "
                    "(*on_done)(rm_comp_error_detail *detail));\n"
                ),
                {"rm_comp_real", "rm_comp_with_callback"},
            ),
            (
                "declaration_over_three_lines_is_one_name",
                "int32_t rm_comp_long_name(\n    double gamma,\n    double mach);\n",
                {"rm_comp_long_name"},
            ),
            (
                "macro_is_not_a_declaration",
                (
                    "#define RM_COMP_MACRO(x) rm_comp_from_macro(x)\n"
                    "#define RM_LONG(x) \\\n"
                    "    rm_comp_from_continued_macro(x)\n"
                    "int32_t rm_comp_declared(double x);\n"
                ),
                {"rm_comp_declared"},
            ),
            (
                "typedef_is_not_a_declaration",
                (
                    "typedef int32_t (*rm_comp_fn_ptr)(double);\n"
                    "typedef void rm_comp_typedef_fn(int32_t);\n"
                    "typedef struct { int32_t (*rm_comp_field)(double); } rm_comp_struct;\n"
                ),
                set(),
            ),
            (
                "static_inline_function_is_not_a_declaration",
                (
                    "static inline int32_t rm_comp_inline(double x) { return (int32_t)x; }\n"
                    "static int32_t rm_comp_static(double x);\n"
                    "int32_t rm_comp_plain(double x);\n"
                ),
                {"rm_comp_plain"},
            ),
            (
                "extern_c_block_is_read_as_file_level",
                (
                    "#ifdef __cplusplus\n"
                    'extern "C" {\n'
                    "#endif\n"
                    "int32_t rm_comp_inside(double x);\n"
                    "#ifdef __cplusplus\n"
                    "}\n"
                    "#endif\n"
                ),
                {"rm_comp_inside"},
            ),
            (
                "name_without_rm_prefix_is_ignored",
                "int32_t other_function(double x);\n",
                set(),
            ),
        )
        for name, text, expected in cases:
            with self.subTest(case=name):
                assert check_c_exports.declared_names(text) == expected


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
        (ROOT / ("capi") / ("include") / ("ricemath_fluid_compressible_number_forms.h")),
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
            check=False,
        )

    def test_number_forms_header_is_checked(self) -> None:
        """Given generated number forms, check their declarations even without a built library."""
        names = check_c_exports.header_names([str(header) for header in self.HEADERS])
        for form in ("ratio", "i64"):
            assert f"rm_comp_volumetric_flow_at_reference_{form}" in names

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
