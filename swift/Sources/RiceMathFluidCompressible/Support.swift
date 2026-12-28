// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Types, errors and helpers of the wrappers.
import CRiceMathFluidCompressible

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

func callMeasured(
    _ body: (UnsafeMutablePointer<rm_measured_out>,
             UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_comp_error_detail()
    let status = body(&out, &detail)
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return MeasuredOut(value: out.value, stdDev: out.std_dev, note: out.note)
}

func callMeasuredMulti(
    _ count: Int,
    _ body: (UnsafeMutablePointer<rm_measured_out>,
             UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> [MeasuredOut] {
    var out = [rm_measured_out](repeating: rm_measured_out(), count: count)
    var detail = rm_comp_error_detail()
    let status = out.withUnsafeMutableBufferPointer { body($0.baseAddress!, &detail) }
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return out.map { MeasuredOut(value: $0.value, stdDev: $0.std_dev, note: $0.note) }
}

typealias PropagateBody = (
    UnsafePointer<Double>, UnsafePointer<Double>, UnsafePointer<Double>?,
    UnsafeMutablePointer<rm_measured_out>, UnsafeMutablePointer<Double>,
    UnsafeMutablePointer<Double>?, UnsafeMutablePointer<rm_comp_error_detail>
) -> Int32

func callPropagate(
    inputs: Int, outputs: Int, covariance: Bool,
    _ values: [Double], _ stdDevs: [Double], _ correlation: [Double]?,
    _ body: PropagateBody
) throws -> Propagation {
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
    var out = [rm_measured_out](repeating: rm_measured_out(), count: outputs)
    var gradient = [Double](repeating: 0, count: outputs * inputs)
    var cov = [Double](repeating: 0, count: covariance ? outputs * outputs : 1)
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
    return Propagation(
        outputs: out.map { MeasuredOut(value: $0.value, stdDev: $0.std_dev, note: $0.note) },
        gradient: gradient, covariance: covariance ? cov : [])
}

func callMeasuredF32(
    _ body: (UnsafeMutablePointer<rm_measured_out_f32>,
             UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_comp_error_detail()
    let status = body(&out, &detail)
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return MeasuredOutF32(value: out.value, stdDev: out.std_dev, note: out.note)
}

func callMeasuredMultiF32(
    _ count: Int,
    _ body: (UnsafeMutablePointer<rm_measured_out_f32>,
             UnsafeMutablePointer<rm_comp_error_detail>) -> Int32
) throws -> [MeasuredOutF32] {
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: count)
    var detail = rm_comp_error_detail()
    let status = out.withUnsafeMutableBufferPointer { body($0.baseAddress!, &detail) }
    if status != 0 { throw FluidCompressibleError(code: status, detail: detail) }
    return out.map { MeasuredOutF32(value: $0.value, stdDev: $0.std_dev, note: $0.note) }
}

typealias PropagateBodyF32 = (
    UnsafePointer<Float>, UnsafePointer<Float>, UnsafePointer<Float>?,
    UnsafeMutablePointer<rm_measured_out_f32>, UnsafeMutablePointer<Float>,
    UnsafeMutablePointer<Float>?, UnsafeMutablePointer<rm_comp_error_detail>
) -> Int32

func callPropagateF32(
    inputs: Int, outputs: Int, covariance: Bool,
    _ values: [Float], _ stdDevs: [Float], _ correlation: [Float]?,
    _ body: PropagateBodyF32
) throws -> PropagationF32 {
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
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: outputs)
    var gradient = [Float](repeating: 0, count: outputs * inputs)
    var cov = [Float](repeating: 0, count: covariance ? outputs * outputs : 1)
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
    return PropagationF32(
        outputs: out.map { MeasuredOutF32(value: $0.value, stdDev: $0.std_dev, note: $0.note) },
        gradient: gradient, covariance: covariance ? cov : [])
}
