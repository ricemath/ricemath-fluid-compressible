"""Write the Swift wrappers and the function table of swift/README.md from the C headers."""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = [
    "ricemath_fluid_compressible.h",
    "ricemath_fluid_compressible_nozzle_pipeline.h",
    "ricemath_fluid_compressible_pipe_flow.h",
    "ricemath_fluid_compressible_uncertain.h",
    "ricemath_fluid_compressible_uncertain_calls.h",
    "ricemath_fluid_compressible_uncertain_x28.h",
    "ricemath_fluid_compressible_x28.h",
]
SRC = ROOT / "swift/Sources/RiceMathFluidCompressible"
PAGE = ROOT / "swift/README.md"
SKIP_TSV = ROOT / "swift/not-in-this-package.tsv"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
UTILITIES = {
    "rm_comp_error_kind": "errorKind",
    "rm_comp_error_kind_name": "errorKindName",
    "rm_comp_status_name": "statusName",
    "rm_comp_version": "version",
    "rm_fluid_compressible_note_text": "noteText",
    "rm_fluid_compressible_u_status_name": "uncertainStatusName",
}
UTILITY_TEXT = {
    "errorKind": ("code", "the error kind of a status code"),
    "errorKindName": ("code", "the name of the error kind, text"),
    "statusName": ("status", "the name of a status code, text"),
    "version": ("", "the version of the C library, text"),
    "noteText": ("note", "the text of a note of an uncertain result"),
    "uncertainStatusName": ("status", "the name of a status of an uncertain call, text"),
}
# Count of values that a call writes, from the comments of the headers.
OUTPUTS = {
    "conical_shock_flow_taylor_maccoll": 3,
    "shock_polar_velocity": 2,
    "shock_polar_pressure": 2,
    "oblique_shock_regular_reflection": 6,
    "vibrational_normal_shock": 3,
    "nozzle_discharge_mass_flow": 2,
    "nozzle_pressure_ratios": 3,
    "nozzle_shock_location": 4,
    "isothermal_mass_flux": 3,
    "adiabatic_mass_flux": 6,
    "pipeline_flow_all": 8,
}
NO_UNIT = [
    "gamma",
    "mach",
    "mach2",
    "ratio",
    "k",
    "area_ratio",
    "ambient_pressure_ratio",
    "back_pressure_ratio",
    "loss",
    "friction_factor",
    "eta",
    "eta_p",
    "eta_s",
    "z",
    "thrust_coefficient",
    "coefficient",
    "pressure_ratio",
    "sg",
    "z_avg",
    "efficiency",
    "n",
    "value",
    "discharge_coefficient",
]
UNITS = {
    "beta": "rad",
    "theta": "rad",
    "nu": "rad",
    "turn": "rad",
    "p1": "Pa",
    "p2": "Pa",
    "p0": "Pa",
    "p": "Pa",
    "back_pressure": "Pa",
    "reference_pressure": "Pa",
    "p_std": "Pa",
    "viscosity": "Pa s",
    "t": "K",
    "t0": "K",
    "t1": "K",
    "t_avg": "K",
    "temperature": "K",
    "total_temperature": "K",
    "reference_temperature": "K",
    "theta_v": "K",
    "t_std": "K",
    "gas_constant": "J/(kg K)",
    "r": "J/(kg K)",
    "area": "m^2",
    "throat_area": "m^2",
    "length": "m",
    "diameter": "m",
    "mass_flow": "kg/s",
    "mdot": "kg/s",
    "mass_flux": "kg/(m^2 s)",
    "molar_flow": "mol/s",
    "molar_mass": "kg/mol",
    "work_per_mol": "J/mol",
    "characteristic_velocity": "m/s",
    "q": "m^3/s",
}
RESULTS = {
    "conical_shock_flow_taylor_maccoll": "cone angle (rad), surface Mach (no unit), "
    "cone pressure ratio (no unit)",
    "shock_polar_velocity": "u/V1 and v/V1 (no unit)",
    "shock_polar_pressure": "deflection (rad), p2/p1 (no unit)",
    "oblique_shock_regular_reflection": "deflection (rad), intermediate Mach (no unit), "
    "reflected wave angle (rad), wall angle (rad), downstream Mach (no unit), p3/p1 (no unit)",
    "vibrational_normal_shock": "pressure, density and temperature ratios (no unit)",
    "nozzle_discharge_mass_flow": "mass flow (kg/s), choked (1 or 0)",
    "nozzle_pressure_ratios": "three pressure ratios (no unit)",
    "nozzle_shock_location": "shock Mach, shock area ratio, exit Mach, "
    "total pressure ratio (no unit)",
    "isothermal_mass_flux": "mass flux (kg/(m^2 s)), outlet pressure (Pa), choked (1 or 0)",
    "adiabatic_mass_flux": "mass flux (kg/(m^2 s)), Mach 1, Mach 2 (no unit), T2 (K), "
    "outlet pressure (Pa), choked (1 or 0)",
    "pipeline_flow_all": "eight flows (m^3/s) in the order of the formula codes",
    "isothermal_outlet_pressure": "pressure (Pa)",
    "isothermal_inlet_pressure": "pressure (Pa)",
    "volumetric_flow_at_reference": "volume flow (m^3/s)",
    "nozzle_mass_flow": "mass flow (kg/s)",
    "nozzle_choked_mass_flow": "mass flow (kg/s)",
    "nozzle_throat_area_for_mass_flow": "area (m^2)",
    "nozzle_thrust": "thrust (N)",
    "nozzle_characteristic_velocity": "velocity (m/s)",
    "nozzle_specific_impulse": "time (s)",
    "nozzle_regime": "regime code, 0 to 4 (no unit)",
    "isothermal_work_compression": "work per mole (J/mol)",
    "isentropic_work_compression": "work per mole (J/mol)",
    "isentropic_t_rise_compression": "temperature rise (K)",
    "compression_power": "power (W)",
    "compression_power_mass": "power (W)",
    "pipeline_flow": "volume flow (m^3/s)",
    "pipeline_inlet_pressure": "pressure (Pa)",
    "pipeline_outlet_pressure": "pressure (Pa)",
    "pipeline_length": "length (m)",
    "pipeline_diameter": "diameter (m)",
}
INPUT_DEFAULTS = {
    "zAvg": "1",
    "efficiency": "1",
    "viscosity": "1e-5",
    "tStd": "288.7",
    "pStd": "101325",
}
PROTO = re.compile(r"(?:int32_t|const char \*)\s*(rm_\w+)\s*\(([^)]*)\)\s*;")
STRUCT = re.compile(r"typedef struct \{([^}]*)\} (rm_comp_pipeline_input(?:_f32)?);")


@dataclass
class Param:
    """One parameter of a C prototype."""

    ctype: str
    name: str


@dataclass
class Func:
    """One C function."""

    cname: str
    params: list[Param]
    f32: bool
    kind: str
    base: str


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = snake.split("_")
    return head + "".join(part.capitalize() for part in rest)


def read_headers() -> str:
    """Return the text of all headers without comments."""
    text = "\n".join((ROOT / "capi/include" / name).read_text() for name in HEADERS)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def parse_param(text: str) -> Param:
    """Return a Param from the text of one C parameter."""
    text = text.strip()
    match = re.match(r"(.*?)(\w+)$", text)
    if not match:
        message = f"cannot read the parameter: {text}"
        raise ValueError(message)
    return Param(match.group(1).strip().replace(" *", "*"), match.group(2))


def classify(cname: str, params: list[Param]) -> tuple[str, str]:
    """Return the kind and the base name of a function."""
    if not params or params[-1].name != "detail":
        return "utility", cname
    stem = cname.removeprefix("rm_comp_")
    for suffix, kind in (("_propagate", "propagate"), ("_u", "measured")):
        if stem.endswith(suffix):
            return kind, stem.removesuffix(suffix).removesuffix("_f32")
    kind = "pipeline" if any("pipeline_input" in p.ctype for p in params) else "plain"
    return kind, stem.removesuffix("_f32")


def parse_functions(skip: set[str]) -> list[Func]:
    """Return the functions of the headers that are not in the skip set."""
    funcs: dict[str, Func] = {}
    for match in PROTO.finditer(read_headers()):
        cname, args = match.group(1), match.group(2)
        if cname in funcs or cname in skip:
            continue
        params = [] if args.strip() == "void" else [parse_param(a) for a in args.split(",")]
        kind, base = classify(cname, params)
        funcs[cname] = Func(cname, params, "_f32" in cname, kind, base)
    return list(funcs.values())


def read_skip() -> dict[str, str]:
    """Return the functions that this package does not wrap, with their reasons."""
    out: dict[str, str] = {}
    if SKIP_TSV.is_file():
        for line in SKIP_TSV.read_text().splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                out[name] = reason
    return out


def real_type(func: Func) -> str:
    """Return the Swift real type of a function."""
    return "Float" if func.f32 else "Double"


def swift_params(func: Func, *, measured: bool) -> list[tuple[str, str, str]]:
    """Return (swift name, swift type, C argument) for the inputs of a function."""
    real = real_type(func)
    suffix = "F32" if func.f32 else ""
    out = []
    for p in func.params:
        name = camel(p.name)
        if p.name in {"out", "detail"}:
            continue
        if p.ctype in {"double", "float"}:
            if measured:
                out.append((name, "Measured" + suffix, name + ".c"))
            else:
                out.append((name, real, name))
        elif p.ctype in {"rm_measured", "rm_measured_f32"}:
            out.append((name, "Measured" + suffix, name + ".c"))
        elif p.ctype == "int32_t":
            out.append((name, "Int32", name))
        elif "pipeline_input" in p.ctype:
            out.append((name, "PipelineInputF32" if func.f32 else "PipelineInput", "p"))
        else:
            message = f"{func.cname}: no wrapper for {p.ctype}; list it in the skip file"
            raise ValueError(message)
    return out


def out_count(func: Func) -> int:
    """Return the count of values that a call writes."""
    return OUTPUTS.get(func.base, 1)


def sig(items: list[tuple[str, str, str]]) -> str:
    """Return the Swift parameter list."""
    return ", ".join(f"_ {n}: {t}" for n, t, _ in items)


def wrap_input(func: Func, call: str) -> str:
    """Wrap a call so that the C struct pointer p exists."""
    if any("pipeline_input" in p.ctype for p in func.params):
        return f"try withUnsafePointer(to: input.c) {{ p in {call} }}"
    return call


def emit_plain(func: Func) -> str:
    """Return the Swift text of a plain or pipeline function."""
    items = swift_params(func, measured=False)
    out = next(p for p in func.params if p.name == "out")
    real = real_type(func)
    args = ", ".join(c for _, _, c in items)
    args = args + ", " if args else ""
    count = out_count(func)
    cexp = f"{func.cname}({args}$0, $1)"
    if out.ctype == "int32_t*":
        ret, call = "Int32", f"try callInt {{ {cexp} }}"
    elif count > 1:
        ret = f"[{real}]"
        call = f"try callMulti({real}.self, {count}) {{ {cexp} }}"
    else:
        ret, call = real, f"try callScalar({real}.self) {{ {cexp} }}"
    name = camel(func.base)
    body = wrap_input(func, call)
    return f"public func {name}({sig(items)}) throws -> {ret} {{\n    {body}\n}}\n"


def emit_measured(func: Func) -> str:
    """Return the Swift text of an uncertain call with measured inputs."""
    items = swift_params(func, measured=True)
    suffix = "F32" if func.f32 else ""
    args = ", ".join(c for _, _, c in items)
    cexp = f"{func.cname}({args}, $0, $1)"
    count = out_count(func)
    if count > 1:
        ret = f"[MeasuredOut{suffix}]"
        call = f"try callMeasuredMulti{suffix}({count}) {{ {cexp} }}"
    else:
        ret = f"MeasuredOut{suffix}"
        call = f"try callMeasured{suffix} {{ {cexp} }}"
    return f"public func {camel(func.base)}({sig(items)}) throws -> {ret} {{\n    {call}\n}}\n"


def emit_propagate(func: Func, inputs: int) -> str:
    """Return the Swift text of a propagate call."""
    real = real_type(func)
    suffix = "F32" if func.f32 else ""
    codes = [p for p in func.params if p.ctype == "int32_t"]
    has_cov = any(p.name == "out_cov" for p in func.params)
    count = out_count(func)
    parts = [f"values: [{real}]", f"stdDevs: [{real}]", f"correlation: [{real}]? = nil"]
    cargs = ["v", "s", "c"]
    for p in codes:
        parts.append(f"{camel(p.name)}: Int32")
        cargs.append(camel(p.name))
    cargs += ["o", "g"] + (["cv"] if has_cov else []) + ["d"]
    call = (
        f"try callPropagate{suffix}(inputs: {inputs}, outputs: {count}, covariance: "
        f"{'true' if has_cov else 'false'}, values, stdDevs, correlation) "
        f"{{ v, s, c, o, g, cv, d in {func.cname}({', '.join(cargs)}) }}"
    )
    name = camel(func.base) + "Propagate"
    return (
        f"public func {name}({', '.join(parts)}) throws -> Propagation{suffix} {{\n    {call}\n}}\n"
    )


SUPPORT = r"""import CRiceMathFluidCompressible

/// The kind of an error. The values are the low 8 bits of a C status.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case badStdDev = 7
    case badCorrelation = 8
    case unavailable = 9
}

/// An error of a call: the kind, the input that caused it and the text of the C library.
public struct FluidCompressibleError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    public let code: Int32
    public let position: Int
    public let field: String
    public let reason: String
    public let detailMask: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double

    public var description: String {
        "\(kind): \(field.isEmpty ? "(no field)" : field): \(reason)"
    }

    init(code: Int32, detail: rm_comp_error_detail) {
        self.code = code
        kind = ErrorKind(rawValue: code & 0xff) ?? .unknownError
        position = Int(code >> 8) - 1
        field = textOf(detail.field)
        reason = textOf(detail.reason)
        detailMask = detail.set
        expected = detail.expected
        found = detail.found
        index = detail.index
        expectedValue = detail.expected_value
        foundValue = detail.found_value
    }

    init(badLength field: String, expected: Int, found: Int) {
        code = Int32(ErrorKind.invalidInput.rawValue)
        kind = .invalidInput
        position = -1
        self.field = field
        reason = "the length is \(found), it must be \(expected)"
        detailMask = 0
        self.expected = UInt64(expected)
        self.found = UInt64(found)
        index = 0
        expectedValue = 0
        foundValue = 0
    }
}

func textOf<T>(_ chars: T) -> String {
    withUnsafeBytes(of: chars) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func callScalar<T: BinaryFloatingPoint>(
    _ type: T.Type,
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> T {
    var out = T(0)
    var detail = rm_comp_error_detail()
    let status = body(&out, &detail)
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return out
}

func callInt(
    _ body: (UnsafeMutablePointer<Int32>, UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> Int32 {
    var out: Int32 = 0
    var detail = rm_comp_error_detail()
    let status = body(&out, &detail)
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return out
}

func callMulti<T: BinaryFloatingPoint>(
    _ type: T.Type,
    _ count: Int,
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> [T] {
    var out = [T](repeating: T(0), count: max(count, 8))
    var detail = rm_comp_error_detail()
    let status = out.withUnsafeMutableBufferPointer { body($0.baseAddress!, &detail) }
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return Array(out.prefix(count))
}

/// A number with its standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A number with its standard deviation, single precision.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// Note kinds of an uncertain result.
public enum NoteKind: Int32, Sendable {
    case none = 0
    case nearLimit = 1
    case unavailable = 2
}

/// A result with its standard deviation and its note.
public struct MeasuredOut: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Int32
    public var noteKind: NoteKind { NoteKind(rawValue: note & 0xff) ?? .none }
    public var noteInput: Int? { note >> 8 == 0 ? nil : Int(note >> 8) - 1 }
    public var noteDescription: String { noteText(note) }
}

/// A result with its standard deviation and its note, single precision.
public struct MeasuredOutF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Int32
    public var noteKind: NoteKind { NoteKind(rawValue: note & 0xff) ?? .none }
    public var noteInput: Int? { note >> 8 == 0 ? nil : Int(note >> 8) - 1 }
    public var noteDescription: String { noteText(note) }
}

/// Outputs of a propagate call. The gradient has one row for each output.
public struct Propagation: Sendable, Equatable {
    public let outputs: [MeasuredOut]
    public let gradient: [Double]
    public let covariance: [Double]
}

/// Outputs of a propagate call, single precision.
public struct PropagationF32: Sendable, Equatable {
    public let outputs: [MeasuredOutF32]
    public let gradient: [Float]
    public let covariance: [Float]
}

/// Codes of the regime argument.
public enum Regime {
    public static let subsonic: Int32 = 0
    public static let supersonic: Int32 = 1
}

/// Codes of the shock branch argument.
public enum Branch {
    public static let weak: Int32 = 0
    public static let strong: Int32 = 1
}

/// Codes of the pipeline formulas.
public enum PipelineFormula {
    public static let weymouth: Int32 = 0
    public static let panhandleA: Int32 = 1
    public static let panhandleB: Int32 = 2
    public static let spitzglassHigh: Int32 = 3
    public static let oliphant: Int32 = 4
    public static let fritzsche: Int32 = 5
    public static let muller: Int32 = 6
    public static let igt: Int32 = 7
}

/// The kind of the error in a status code.
public func errorKind(_ code: Int32) -> ErrorKind {
    ErrorKind(rawValue: rm_comp_error_kind(code)) ?? .unknownError
}

/// The name of the error kind in a status code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_comp_error_kind_name(code))
}

/// The name of a status code.
public func statusName(_ status: Int32) -> String {
    String(cString: rm_comp_status_name(status))
}

/// The version of the C library.
public func version() -> String {
    String(cString: rm_comp_version())
}

/// The text of a note of an uncertain result.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_fluid_compressible_note_text(note))
}

/// The name of a status of an uncertain call.
public func uncertainStatusName(_ status: Int32) -> String {
    String(cString: rm_fluid_compressible_u_status_name(status))
}
"""

SUPPORT_PRECISION = r"""
func callMeasured@S(
    _ body: (UnsafeMutablePointer<rm_measured_out@C>,
             UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> MeasuredOut@S {
    var out = rm_measured_out@C()
    var detail = rm_comp_error_detail()
    let status = body(&out, &detail)
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return MeasuredOut@S(value: out.value, stdDev: out.std_dev, note: out.note)
}

func callMeasuredMulti@S(
    _ count: Int,
    _ body: (UnsafeMutablePointer<rm_measured_out@C>,
             UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> [MeasuredOut@S] {
    var out = [rm_measured_out@C](repeating: rm_measured_out@C(), count: count)
    var detail = rm_comp_error_detail()
    let status = out.withUnsafeMutableBufferPointer { body($0.baseAddress!, &detail) }
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return out.map { MeasuredOut@S(value: $0.value, stdDev: $0.std_dev, note: $0.note) }
}

typealias PropagateBody@S = (
    UnsafePointer<@R>, UnsafePointer<@R>, UnsafePointer<@R>?,
    UnsafeMutablePointer<rm_measured_out@C>, UnsafeMutablePointer<@R>,
    UnsafeMutablePointer<@R>?, UnsafeMutablePointer<rm_comp_error_detail>
) -> Int32

func callPropagate@S(
    inputs: Int, outputs: Int, covariance: Bool,
    _ values: [@R], _ stdDevs: [@R], _ correlation: [@R]?,
    _ body: PropagateBody@S
) throws -> Propagation@S {
    if values.count != inputs {
        throw FluidCompressibleError(badLength: "values", expected: inputs, found: values.count)
    }
    if stdDevs.count != inputs {
        throw FluidCompressibleError(badLength: "std_devs", expected: inputs, found: stdDevs.count)
    }
    if let matrix = correlation, matrix.count != inputs * inputs {
        throw FluidCompressibleError(
            badLength: "correlation", expected: inputs * inputs, found: matrix.count)
    }
    var out = [rm_measured_out@C](repeating: rm_measured_out@C(), count: outputs)
    var gradient = [@R](repeating: 0, count: outputs * inputs)
    var cov = [@R](repeating: 0, count: covariance ? outputs * outputs : 1)
    var detail = rm_comp_error_detail()
    let matrix = correlation ?? [0]
    let status = values.withUnsafeBufferPointer { vp in
        stdDevs.withUnsafeBufferPointer { sp in
            matrix.withUnsafeBufferPointer { cp in
                out.withUnsafeMutableBufferPointer { op in
                    gradient.withUnsafeMutableBufferPointer { gp in
                        cov.withUnsafeMutableBufferPointer { kp in
                            body(
                                vp.baseAddress!, sp.baseAddress!,
                                correlation == nil ? nil : cp.baseAddress,
                                op.baseAddress!, gp.baseAddress!,
                                covariance ? kp.baseAddress : nil, &detail)
                        }
                    }
                }
            }
        }
    }
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return Propagation@S(
        outputs: out.map { MeasuredOut@S(value: $0.value, stdDev: $0.std_dev, note: $0.note) },
        gradient: gradient, covariance: covariance ? cov : [])
}
"""


def emit_support() -> str:
    """Return the text of Support.swift."""
    text = BANNER + "// Types, errors and helpers of the wrappers.\n" + SUPPORT
    for suffix, ctype, real in (("", "", "Double"), ("F32", "_f32", "Float")):
        text += SUPPORT_PRECISION.replace("@S", suffix).replace("@C", ctype).replace("@R", real)
    return text


def emit_inputs(text: str) -> str:
    """Return the Swift pipeline input structs from the header."""
    out = ""
    for match in STRUCT.finditer(text):
        fields = [f.strip().split()[-1] for f in match.group(1).split(";") if f.strip()]
        f32 = match.group(2).endswith("_f32")
        real, name = ("Float", "PipelineInputF32") if f32 else ("Double", "PipelineInput")
        swift = [camel(f) for f in fields]
        out += "/// The input of the pipeline functions, in SI units.\n"
        out += f"public struct {name}: Sendable {{\n"
        out += "".join(f"    public var {n}: {real}\n" for n in swift)
        first = swift[:6]
        rest = swift[6:]
        lines = [f"{n}: {real}" for n in first]
        lines += [f"{n}: {real} = {INPUT_DEFAULTS[n]}" for n in rest]
        out += "    public init(" + ", ".join(lines) + ") {\n"
        out += "".join(f"        self.{n} = {n}\n" for n in swift)
        out += "    }\n"
        cargs = ", ".join(f"{c}: {n}" for c, n in zip(fields, swift, strict=True))
        cname = match.group(2)
        out += f"    var c: {cname} {{ {cname}({cargs}) }}\n}}\n\n"
    return out


def emit_dispatch(funcs: list[Func]) -> str:
    """Return the text of Dispatch.swift: scalar calls by their C name."""
    text = BANNER + "// Calls by name, for tests and tools.\n\n"
    for f32 in (False, True):
        real = "Float" if f32 else "Double"
        label = "F32" if f32 else ""
        kind = f"@Sendable ([{real}], Int32?) throws -> {real}"
        text += f"let scalarCalls{label}: [String: {kind}] = [\n"
        for func in funcs:
            if func.kind != "plain" or func.f32 != f32 or out_count(func) != 1:
                continue
            if any(p.ctype == "int32_t*" for p in func.params):
                continue
            reals = [p for p in func.params if p.ctype in {"double", "float"}]
            code = any(p.ctype == "int32_t" for p in func.params)
            args = ", ".join(f"a[{i}]" for i in range(len(reals)))
            if code:
                args += ", code!"
            text += f'    "{func.base}": {{ a, code in try {camel(func.base)}({args}) }},\n'
        text += "]\n\n"
    return text


def emit_sources(funcs: list[Func], header_text: str) -> dict[str, str]:
    """Return the text of each generated Swift file."""
    plain_count = {
        f.base: sum(1 for p in f.params if p.ctype in {"double", "float"})
        for f in funcs
        if f.kind == "plain"
    }
    functions = BANNER + "import CRiceMathFluidCompressible\n\n" + emit_inputs(header_text)
    uncertain = BANNER + "import CRiceMathFluidCompressible\n\n"
    for func in funcs:
        if func.kind in {"plain", "pipeline"}:
            functions += emit_plain(func) + "\n"
        elif func.kind == "measured":
            uncertain += emit_measured(func) + "\n"
        elif func.kind == "propagate":
            uncertain += emit_propagate(func, plain_count[func.base]) + "\n"
    return {
        "Support.swift": emit_support(),
        "Functions.swift": functions,
        "Uncertain.swift": uncertain,
        "Dispatch.swift": emit_dispatch(funcs),
    }


def plain_words() -> dict[str, str]:
    """Return the In plain words paragraphs of docs/pages/functions.md by normal name."""
    out: dict[str, str] = {}
    current = None
    for line in FUNCTIONS_MD.read_text().splitlines():
        head = re.match(r"#{2,6}\s+`?([A-Za-z_][A-Za-z0-9_]*)", line)
        if head:
            current = head.group(1)
        elif current and line.startswith("**In plain words:**"):
            out[current.lower().replace("_", "")] = line.strip()
            current = None
    return out


def unit_of(name: str) -> str:
    """Return the unit text of an input."""
    if name in UNITS:
        return UNITS[name]
    if name in NO_UNIT:
        return "no unit"
    if name in {"regime", "branch", "formula"}:
        return "code"
    if name == "input":
        return "SI units"
    message = f"no unit for the input {name}"
    raise KeyError(message)


def result_of(base: str, out_ctype: str) -> str:
    """Return the result text of a function."""
    if base in RESULTS:
        return RESULTS[base]
    if out_ctype == "int32_t*":
        return "code (no unit)"
    if "angle" in base or "deflection" in base:
        return "angle (rad)"
    return "no unit"


def forms_of(group: list[Func]) -> str:
    """Return the forms that a function has."""
    forms = ["`Double`"]
    if any(f.f32 for f in group):
        forms.append("`Float`")
    if any(f.kind == "measured" for f in group):
        forms += ["`Measured`", "`MeasuredF32`", "`...Propagate`"]
    return ", ".join(forms)


def table_rows(funcs: list[Func]) -> list[str]:
    """Return the function table lines of the page."""
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        if func.kind != "utility":
            groups.setdefault(func.base, []).append(func)
    lines = [
        "| Swift call | Forms | Inputs | Result |",
        "| --- | --- | --- | --- |",
    ]
    for base, group in groups.items():
        first = next(f for f in group if f.kind in {"plain", "pipeline"})
        items = [
            (n, c)
            for n, c in ((p.name, p.ctype) for p in first.params if p.name not in {"out", "detail"})
        ]
        call = ", ".join(camel(n) for n, _ in items)
        inputs = ", ".join(f"`{camel(n)}` ({unit_of(n)})" for n, _ in items) or "none"
        out = next(p for p in first.params if p.name == "out")
        result = result_of(base, out.ctype)
        lines.append(f"| `{camel(base)}({call})` | {forms_of(group)} | {inputs} | {result} |")
    for cname, name in UTILITIES.items():
        arg, text = UTILITY_TEXT[name]
        lines.append(f"| `{name}({arg})` | `{cname}` | {arg or 'none'} | {text} |")
    return lines


def page_block(funcs: list[Func]) -> str:
    """Return the text between the two markers of the page."""
    words = plain_words()
    lines = [*table_rows(funcs), ""]
    seen: set[str] = set()
    for func in funcs:
        if func.f32 or func.kind == "utility":
            continue
        suffix = {"measured": "_u", "propagate": "_propagate"}.get(func.kind, "")
        name = func.base + suffix
        key = name.replace("_", "")
        if name not in seen and key in words:
            seen.add(name)
            lines += [f"### {camel(name)}", "", words[key], ""]
    return "\n".join(lines)


def render_page(funcs: list[Func]) -> str:
    """Return the page with a new text between the markers."""
    text = PAGE.read_text()
    head, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not rest or not tail:
        message = "swift/README.md has no function markers"
        raise ValueError(message)
    return f"{head}{BEGIN}\n{page_block(funcs)}\n{END}{tail}"


def run(*, check: bool) -> int:
    """Write or check the generated files."""
    skip = read_skip()
    funcs = parse_functions(set(skip))
    header_text = read_headers()
    files = {SRC / name: text for name, text in emit_sources(funcs, header_text).items()}
    if PAGE.is_file() and BEGIN in PAGE.read_text():
        files[PAGE] = render_page(funcs)
    bad = 0
    for path, text in files.items():
        if check:
            if not path.is_file() or path.read_text() != text:
                print(f"gen_swift: {path.relative_to(ROOT)} differs from the generator output")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(run(check="--check" in sys.argv[1:]))
