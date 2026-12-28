"""Write the R wrappers, help files and user page from the C header and functions.md.

Run from anywhere: python3 r/tools/generate.py
"""

import importlib.util
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
R = ROOT / "r"
_DOCS = importlib.util.spec_from_file_location(
    "nozzle_pipeline_docs", ROOT / "tools" / "nozzle_pipeline_docs.py"
)
assert _DOCS is not None
assert _DOCS.loader is not None
_MOD = importlib.util.module_from_spec(_DOCS)
_DOCS.loader.exec_module(_MOD)
NOZZLE_SPEC = _MOD.SPEC
REPO = "https://github.com/ricemath/ricemath-fluid-compressible"
MADE = "Made by r/tools/generate.py. Do not edit."
# Results of the X28 functions: the names of the numbers in the returned vector (one name: a
# plain number).
X28 = {
    "conical_shock_flow_taylor_maccoll": [
        "cone_angle",
        "surface_mach",
        "surface_pressure_ratio",
    ],
    "conical_shock_max_cone_angle_taylor_maccoll": ["max_cone_angle"],
    "conical_shock_wave_angle_taylor_maccoll": ["wave_angle"],
    "shock_polar_velocity": ["u", "v"],
    "shock_polar_pressure": ["deflection", "pressure_ratio"],
    "oblique_shock_regular_reflection": [
        "deflection",
        "intermediate_mach",
        "reflected_wave_angle",
        "wall_angle",
        "downstream_mach",
        "pressure_ratio",
    ],
    "end_wall_reflected_shock_pressure_ratio": ["pressure_ratio"],
    "vibrational_gamma": ["gamma"],
    "vibrational_isentropic_mach": ["mach"],
    "vibrational_isentropic_pressure_ratio": ["pressure_ratio"],
    "vibrational_normal_shock": [
        "pressure_ratio",
        "density_ratio",
        "temperature_ratio",
    ],
    # pipe flow with friction (no uncertainty form in the C library)
    "isothermal_choke_pressure_ratio": ["pressure_ratio"],
    "isothermal_mass_flux": ["mass_flux", "outlet_pressure", "choked"],
    "isothermal_outlet_pressure": ["outlet_pressure"],
    "isothermal_inlet_pressure": ["inlet_pressure"],
    "adiabatic_mass_flux": [
        "mass_flux",
        "mach_1",
        "mach_2",
        "temperature_2",
        "outlet_pressure",
        "choked",
    ],
    "volumetric_flow_at_reference": ["volumetric_flow"],
    # nozzle flow, compressor work and gas pipelines (no uncertainty form in the C library)
    "nozzle_discharge_mass_flow": ["mass_flow", "choked"],
    "nozzle_pressure_ratios": ["r1", "r2", "r3"],
    "nozzle_shock_location": [
        "shock_mach",
        "shock_area_ratio",
        "exit_mach",
        "total_pressure_ratio",
    ],
    "nozzle_regime": ["regime"],
    "pipeline_flow_all": [
        "weymouth",
        "panhandle_a",
        "panhandle_b",
        "spitzglass_high",
        "oliphant",
        "fritzsche",
        "muller",
        "igt",
    ],
    **{
        n: [n]
        for n in NOZZLE_SPEC
        if n
        not in (
            "nozzle_discharge_mass_flow",
            "nozzle_pressure_ratios",
            "nozzle_shock_location",
            "nozzle_regime",
            "pipeline_flow_all",
        )
    },
}
X28_ARGS = {
    "gamma": "the ratio of specific heats, finite and above 1",
    "mach": "the Mach number",
    "beta": "the wave angle in radians",
    "theta": "the cone angle in radians",
    "theta_v": "the vibrational temperature in kelvin",
    "temperature": "the static temperature in kelvin",
    "total_temperature": "the total temperature in kelvin",
    "branch": 'the shock branch: "weak" or "strong"',
    "loss": "the friction loss f L / D (no unit), finite and above 0",
    "p1": "the inlet pressure in pascal",
    "p2": "the outlet pressure in pascal",
    "t1": "the inlet temperature in kelvin",
    "gas_constant": "the gas constant in J/(kg K)",
    "mass_flux": "the mass flux in kg/(m^2 s)",
    "friction_factor": "the Darcy friction factor (no unit)",
    "length": "the pipe length in metres",
    "diameter": "the pipe inner diameter in metres",
    "mass_flow": "the mass flow in kg/s",
    "reference_pressure": "the reference pressure in pascal",
    "reference_temperature": "the reference temperature in kelvin",
}
CHOICES = {"regime": ("subsonic", "supersonic"), "branch": ("weak", "strong")}


def header_functions() -> list[tuple[str, list[tuple[str, ...]]]]:
    """Return (name, [(c_type, argument)]) for each compute function, without out and detail."""
    text = (ROOT / "capi/include/ricemath_fluid_compressible.h").read_text()
    text += (ROOT / "capi/include/ricemath_fluid_compressible_x28.h").read_text()
    text += (ROOT / "capi/include/ricemath_fluid_compressible_pipe_flow.h").read_text()
    text += (ROOT / "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h").read_text()
    found = []
    pattern = r"^int32_t rm_comp_(\w+)\((.*), rm_comp_error_detail \*detail\);"
    for match in re.finditer(pattern, text, re.MULTILINE):
        args = [tuple(a.strip().rsplit(" ", 1)) for a in match[2].split(",")]
        args = [("input_struct", "input") if a[1] == "*input" else a for a in args]
        found.append((match[1], [a for a in args if not a[1].startswith("*")]))
    return found


def doc_sections() -> dict[str, tuple[str, str, str]]:
    """Map function name to its plain words, input lines and result line."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    docs = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name = block.split("\n", 1)[0].strip()
        plain = re.search(r"^\*\*In plain words:\*\*.*$", block, re.MULTILINE)
        inputs = re.search(r"^\*\*Inputs:\*\*\n((?:- .*\n)+)", block, re.MULTILINE)
        result = re.search(r"^\*\*Result:\*\* (.*)$", block, re.MULTILINE)
        if name in X28 and plain and result:
            docs[name] = (plain[0], "", result[1])
        elif plain and inputs and result:
            lines = inputs[1]
            for old in (
                "Regime::Subsonic",
                "Regime::Supersonic",
                "ShockBranch::Weak",
                "ShockBranch::Strong",
            ):
                lines = lines.replace(f"`{old}`", f'`"{old.split("::")[1].lower()}"`')
            docs[name] = (plain[0], lines.strip(), result[1])
    return docs


def c_source(functions: list[tuple[str, list[tuple[str, ...]]]]) -> str:
    """Return the text of src/wrappers.c."""
    out = [
        f"/* {MADE} */",
        "#include <R.h>",
        "#include <Rinternals.h>",
        "#include <R_ext/Rdynload.h>",
        "#include <string.h>",
        '#include "ricemath_fluid_compressible_x28.h"',
        '#include "ricemath_fluid_compressible_pipe_flow.h"',
        '#include "ricemath_fluid_compressible_nozzle_pipeline.h"',
        '#include "ricemath_fluid_compressible_uncertain_calls.h"',
        "",
        "/* list(value, code, argument position, kind name, reason) */",
        "static SEXP answer(double value, int32_t code, const rm_comp_error_detail *detail) {",
        "  char reason[sizeof detail->reason + 1];",
        "  SEXP list = PROTECT(Rf_allocVector(VECSXP, 5));",
        "  memcpy(reason, detail->reason, sizeof detail->reason);",
        "  reason[sizeof detail->reason] = '\\0';",
        "  SET_VECTOR_ELT(list, 0, Rf_ScalarReal(code == RM_COMP_OK ? value : NA_REAL));",
        "  SET_VECTOR_ELT(list, 1, Rf_ScalarInteger(rm_comp_error_kind(code)));",
        "  SET_VECTOR_ELT(list, 2, Rf_ScalarInteger((code >> 8) - 1));",
        "  SET_VECTOR_ELT(list, 3, Rf_mkString(rm_comp_error_kind_name(code)));",
        "  SET_VECTOR_ELT(list, 4, Rf_mkString(reason));",
        "  UNPROTECT(1);",
        "  return list;",
        "}",
        "",
        "/* list(values, kind, position, kind name, reason) for a result of n numbers */",
        (
            "static SEXP answer_x(const void *values, int n, int32_t "
            "code, const rm_comp_error_detail *detail,"
        ),
        "                     int single) {",
        "  SEXP list = PROTECT(answer(0.0, code, detail));",
        "  SEXP vector = PROTECT(Rf_allocVector(REALSXP, n));",
        "  for (int i = 0; i < n; i++)",
        "    REAL(vector)[i] = code != RM_COMP_OK ? NA_REAL",
        (
            "                      : single ? (double)((const float "
            "*)values)[i] : ((const double *)values)[i];"
        ),
        "  SET_VECTOR_ELT(list, 0, vector);",
        "  UNPROTECT(2);",
        "  return list;",
        "}",
        "",
        (
            "/* list(value, kind, position, kind name, reason, note, "
            "note text, gradient, std_dev, field) */"
        ),
        "static SEXP answer_u(double value, double std_dev, int32_t note, int32_t code,",
        "                     const rm_comp_error_detail *detail, const double *grad, int n) {",
        "  char reason[sizeof detail->reason + 1];",
        "  char field[sizeof detail->field + 1];",
        "  int32_t kind = rm_comp_error_kind(code);",
        "  SEXP list = PROTECT(Rf_allocVector(VECSXP, 10));",
        "  SEXP gradient = PROTECT(Rf_allocVector(REALSXP, n));",
        "  memcpy(reason, detail->reason, sizeof detail->reason);",
        "  reason[sizeof detail->reason] = '\\0';",
        "  memcpy(field, detail->field, sizeof detail->field);",
        "  field[sizeof detail->field] = '\\0';",
        "  for (int i = 0; i < n; i++) REAL(gradient)[i] = grad[i];",
        "  SET_VECTOR_ELT(list, 0, Rf_ScalarReal(code == RM_COMP_OK ? value : NA_REAL));",
        "  SET_VECTOR_ELT(list, 1, Rf_ScalarInteger(kind));",
        "  SET_VECTOR_ELT(list, 2, Rf_ScalarInteger((code >> 8) - 1));",
        (
            "  SET_VECTOR_ELT(list, 3, Rf_mkString(kind >= 7 ? "
            "rm_fluid_compressible_u_status_name(code)"
        ),
        "                                                : rm_comp_error_kind_name(code)));",
        "  SET_VECTOR_ELT(list, 4, Rf_mkString(reason));",
        "  SET_VECTOR_ELT(list, 5, Rf_ScalarInteger(note));",
        (
            "  SET_VECTOR_ELT(list, 6, Rf_mkString(note ? "
            'rm_fluid_compressible_note_text(note) : ""));'
        ),
        "  SET_VECTOR_ELT(list, 7, gradient);",
        "  SET_VECTOR_ELT(list, 8, Rf_ScalarReal(std_dev));",
        "  SET_VECTOR_ELT(list, 9, Rf_mkString(field));",
        "  UNPROTECT(2);",
        "  return list;",
        "}",
        "",
    ]
    entries = []
    for name, args in functions:
        single = name.endswith("_f32")
        kind = "float" if single else "double"
        params = ", ".join(f"SEXP {a}" for _, a in args)
        if name.removesuffix("_f32") in X28:
            count = len(X28[name.removesuffix("_f32")])
            passed = ", ".join(
                "&in"
                if t == "input_struct"
                else f"(int32_t)Rf_asInteger({a})"
                if t == "int32_t"
                else f"({kind})Rf_asReal({a})"
                for t, a in args
            )
            if any(t == "input_struct" for t, _ in args):
                struct = "rm_comp_pipeline_input_f32" if single else "rm_comp_pipeline_input"
                fields = [
                    "sg",
                    "t_avg",
                    "length",
                    "diameter",
                    "p1",
                    "p2",
                    "z_avg",
                    "efficiency",
                    "viscosity",
                    "t_std",
                    "p_std",
                ]
                out += [
                    f"static SEXP r_{name}({params}) {{",
                    f"  {kind} out[{count}] = {{0}};",
                    f"  {struct} in;",
                    "  rm_comp_error_detail detail;",
                    "  memset(&detail, 0, sizeof detail);",
                    (
                        "  if (!Rf_isReal(input) || Rf_length(input) != 11) "
                        'Rf_error("input: need 11 numbers");'
                    ),
                    *[f"  in.{f} = ({kind})REAL(input)[{i}];" for i, f in enumerate(fields)],
                    f"  int32_t code = rm_comp_{name}({passed}, out, &detail);",
                    f"  return answer_x(out, {count}, code, &detail, {1 if single else 0});",
                    "}",
                    "",
                ]
                entries.append((name, len(args)))
                continue
            if name.startswith("nozzle_regime"):
                out += [
                    f"static SEXP r_{name}({params}) {{",
                    "  int32_t out = 0;",
                    "  rm_comp_error_detail detail;",
                    "  memset(&detail, 0, sizeof detail);",
                    f"  int32_t code = rm_comp_{name}({passed}, &out, &detail);",
                    "  return answer((double)out, code, &detail);",
                    "}",
                    "",
                ]
                entries.append((name, len(args)))
                continue
            out += [
                f"static SEXP r_{name}({params}) {{",
                f"  {kind} out[{count}] = {{0}};",
                "  rm_comp_error_detail detail;",
                "  memset(&detail, 0, sizeof detail);",
                f"  int32_t code = rm_comp_{name}({passed}, out, &detail);",
                f"  return answer_x(out, {count}, code, &detail, {1 if single else 0});",
                "}",
                "",
            ]
            entries.append((name, len(args)))
            continue
        passed = ", ".join(
            f"(int32_t)Rf_asInteger({a})" if t == "int32_t" else f"({kind})Rf_asReal({a})"
            for t, a in args
        )
        out += [
            f"static SEXP r_{name}({params}) {{",
            f"  {kind} out = 0;",
            "  rm_comp_error_detail detail;",
            "  memset(&detail, 0, sizeof detail);",
            f"  int32_t code = rm_comp_{name}({passed}, &out, &detail);",
            "  return answer((double)out, code, &detail);",
            "}",
            "",
        ]
        entries.append((name, len(args)))
        codes = [a for t, a in args if t == "int32_t"]
        count = len(args) - len(codes)
        params = ", ".join(f"SEXP {a}" for a in ("values", "std_devs", "correlation", *codes))
        extra = "".join(f"(int32_t)Rf_asInteger({a}), " for a in codes)
        mtype = "rm_measured_out_f32" if single else "rm_measured_out"
        out += [
            f"static SEXP r_{name}_propagate({params}) {{",
            f"  {kind} v[{count}], s[{count}], r[{count * count}], g[{count}];",
            f"  double wide[{count}];",
            f"  {mtype} out;",
            "  rm_comp_error_detail detail;",
            f"  int use_r = Rf_length(correlation) == {count * count};",
            f"  for (int i = 0; i < {count}; i++) {{",
            f"    v[i] = ({kind})REAL(values)[i];",
            f"    s[i] = ({kind})REAL(std_devs)[i];",
            "    g[i] = 0;",
            "  }",
            (
                "  for (int i = 0; i < "
                f"{count * count}"
                "; i++) r[i] = use_r ? ("
                f"{kind}"
                ")REAL(correlation)[i] : 0;"
            ),
            "  memset(&detail, 0, sizeof detail);",
            "  memset(&out, 0, sizeof out);",
            (
                "  int32_t code = rm_comp_"
                f"{name}"
                "_propagate(v, s, use_r ? r : NULL, "
                f"{extra}"
                "&out, g, &detail);"
            ),
            f"  for (int i = 0; i < {count}; i++) wide[i] = (double)g[i];",
            (
                "  return answer_u((double)out.value, (double)out.std_dev, "
                "out.note, code, &detail, wide,"
                f" {count});"
            ),
            "}",
            "",
        ]
        entries.append((name + "_propagate", 3 + len(codes)))
    out += [
        "static SEXP r_version(void) { return Rf_mkString(rm_comp_version()); }",
        (
            "static SEXP r_error_kind(SEXP code) {"
            " return Rf_ScalarInteger(rm_comp_error_kind(Rf_asInteger(code))); }"
        ),
        (
            "static SEXP r_error_kind_name(SEXP code) {"
            " return Rf_mkString(rm_comp_error_kind_name(Rf_asInteger(code))); }"
        ),
        (
            "static SEXP r_status_name(SEXP status) {"
            " return Rf_mkString(rm_comp_status_name(Rf_asInteger(status))); }"
        ),
        "",
        "static const R_CallMethodDef calls[] = {",
    ]
    entries += [
        ("version", 0),
        ("error_kind", 1),
        ("error_kind_name", 1),
        ("status_name", 1),
    ]
    out += [f'  {{"r_{n}", (DL_FUNC)&r_{n}, {c}}},' for n, c in entries]
    out += [
        "  {NULL, NULL, 0}};",
        "",
        "void R_init_ricemathfluidcompressible(DllInfo *dll) {",
        "  R_registerRoutines(dll, NULL, calls, NULL, NULL);",
        "  R_useDynamicSymbols(dll, FALSE);",
        "}",
        "",
    ]
    return "\n".join(out)


def r_source(functions: list[tuple[str, list[tuple[str, ...]]]]) -> str:
    """Return the text of R/functions.R."""
    out = [f"# {MADE}", ""]
    for name, args in functions:
        names = [a for _, a in args]
        passed = [
            f'rm_choice({a}, "{a}", c("{CHOICES[a][0]}", "{CHOICES[a][1]}"))'
            if a in CHOICES
            else "rm_pipeline_input(input)"
            if a == "input"
            else f'rm_number({a}, "{a}")'
            for a in names
        ]
        quoted = ", ".join(f'"{a}"' for a in names)
        reals = [a for t, a in args if t != "int32_t"]
        codes = [a for t, a in args if t == "int32_t"]
        if name.removesuffix("_f32") in X28:
            labels = X28[name.removesuffix("_f32")]
            call = f"rm_result(.Call(r_{name}, {', '.join(passed)}), c({quoted}))"
            if len(labels) > 1:
                call = (
                    "stats::setNames("
                    f"{call}"
                    ", c("
                    f"{', '.join(chr(34) + n + chr(34) for n in labels)}"
                    "))"
                )
            out += [f"{name} <- function({', '.join(names)}) {{", f"  {call}", "}", ""]
            continue
        test = " || ".join(f"is.object({a}) || is.list({a})" for a in reals)
        code_list = ", ".join(
            f'rm_choice({a}, "{a}", c("{CHOICES[a][0]}", "{CHOICES[a][1]}"))' for a in codes
        )
        quoted_reals = ", ".join(f'"{a}"' for a in reals)
        out += [
            f"{name} <- function({', '.join(names)}) {{",
            f"  if ({test}) {{",
            (
                f"    return(rm_propagate(r_{name}_propagate, "
                f"c({quoted_reals}'), list('{', '.join(reals)}), list({code_list})))"
            ),
            "  }",
            f"  rm_result(.Call(r_{name}, {', '.join(passed)}), c({quoted}))",
            "}",
            "",
        ]
    return "\n".join(out)


def rd(text: str) -> str:
    """Escape text for a help file."""
    for char in ("\\", "%", "{", "}"):
        text = text.replace(char, "\\" + char)
    return text.replace("`", "")


def help_page(name: str, args: list[tuple[str, ...]], doc: tuple[str, str, str]) -> str:
    """Return the text of man/<name>.Rd."""
    plain, inputs, result = doc
    names = [a for _, a in args]
    items = []
    for line in inputs.splitlines():
        match = re.match(r"- `(\w+)` (.*)", line)
        items.append(f"\\item{{{match[1]}}}{{{rd(match[2].lstrip(': '))}}}")
    plain = rd(plain.replace("**In plain words:** ", ""))
    return "\n".join(
        [
            f"% {MADE}",
            f"\\name{{{name}}}",
            f"\\alias{{{name}}}",
            f"\\alias{{{name}_f32}}",
            f"\\title{{{name.replace('_', ' ')}}}",
            f"\\description{{{plain}}}",
            "\\usage{",
            f"{name}({', '.join(names)})",
            f"{name}_f32({', '.join(names)})",
            "}",
            "\\arguments{",
            *items,
            "}",
            f"\\value{{{rd(result)}}}",
            "",
        ]
    )


def user_page(
    functions: list[tuple[str, list[tuple[str, ...]]]],
    docs: dict[str, tuple[str, str, str]],
) -> str:
    """Return the text of r/README.md."""
    functions_md = (ROOT / "docs/pages/functions.md").read_text()
    languages = re.search(r"^\*\*Languages:\*\*.*$", functions_md, re.MULTILINE)[0]
    languages = languages.replace(
        f"[R (under construction)]({REPO}/blob/main/docs/pages/under-construction.md#r)",
        f"[R]({REPO}/blob/main/r/README.md)",
    )
    head = (R / "tools/page_head.md").read_text()
    out = [
        "# ricemath-fluid-compressible for R",
        "",
        languages,
        "",
        head.strip(),
        "",
        "## Functions",
        "",
    ]
    for name, args in functions:
        if name.endswith("_f32"):
            continue
        plain, inputs, result = docs[name]
        out += [
            f"### {name}",
            "",
            plain,
            "",
            f"`{name}({', '.join(a for _, a in args)})`",
            "",
        ]
        out += ["**Inputs:**", inputs, "", f"**Result:** {result}", ""]
    out += [(R / "tools/page_tail.md").read_text().strip(), ""]
    footer = (ROOT / "docs/pages/functions.md").read_text()
    out += [footer[footer.rindex("\n---\n") + 1 :].strip(), ""]
    return "\n".join(out)


def link_languages() -> None:
    """Point the R entry of each Languages line at r/README.md."""
    old = f"[R (under construction)]({REPO}/blob/main/docs/pages/under-construction.md#r)"
    new = f"[R]({REPO}/blob/main/r/README.md)"
    for pattern in (
        "README.md",
        "python/README.md",
        "wasm/js/README.md",
        "go/README.md",
        "docs/*.md",
        "docs/pages/*.md",
    ):
        for path in ROOT.glob(pattern):
            text = path.read_text()
            if old in text:
                path.write_text(text.replace(old, new))


def main() -> None:
    """Write every generated file."""
    link_languages()
    functions = header_functions()
    docs = doc_sections()
    (R / "src/wrappers.c").write_text(c_source(functions))
    (R / "R/functions.R").write_text(r_source(functions))
    for name, args in functions:
        if name in NOZZLE_SPEC:
            words, arg_docs, result, _ = NOZZLE_SPEC[name]
            lines = "\n".join(f"- `{a}` : {m} ({u})" for a, u, m in arg_docs)
            docs[name] = (
                f"**In plain words:** {words}",
                lines,
                result[0].upper() + result[1:],
            )
        elif name in X28:
            plain = docs[name][0]
            lines = "\n".join(f"- `{a}` : {X28_ARGS[a]}" for _, a in args)
            labels = ", ".join(X28[name])
            what = f"A named vector of numbers: {labels}." if len(X28[name]) > 1 else "A number."
            docs[name] = (plain, lines, what)
        if not name.endswith("_f32"):
            (R / f"man/{name}.Rd").write_text(help_page(name, args, docs[name]))
    extra = ["rm_version", "rm_error_kind", "rm_error_kind_name", "rm_status_name"]
    exports = [n for n, _ in functions] + extra
    namespace = [
        f"# {MADE}",
        "useDynLib(ricemathfluidcompressible, .registration = TRUE)",
    ]
    namespace += [f"export({n})" for n in exports]
    (R / "NAMESPACE").write_text("\n".join(namespace) + "\n")
    (R / "README.md").write_text(user_page(functions, docs))
    print(f"wrote {len(functions)} functions")


if __name__ == "__main__":
    for folder in ("src", "R", "man"):
        (R / folder).mkdir(exist_ok=True)
    main()
