import Foundation
import XCTest

/// Names of the C functions in a header text, read when the test runs.
func functionNames(inHeaders text: String) -> [String] {
    let stripped = text.replacingOccurrences(
        of: "/\\*.*?\\*/", with: "", options: .regularExpression)
    let pattern = try! NSRegularExpression(
        pattern: "(?:int32_t|char \\*)\\s*(rm_\\w+)\\s*\\(")
    let range = NSRange(stripped.startIndex..., in: stripped)
    var names: [String] = []
    for match in pattern.matches(in: stripped, range: range) {
        let name = String(stripped[Range(match.range(at: 1), in: stripped)!])
        if !names.contains(name) { names.append(name) }
    }
    return names
}

/// The names with no call in the source text and no line in the reason list.
func missingNames(_ names: [String], source: String, reasons: [String: String]) -> [String] {
    names.filter { !source.contains($0 + "(") && reasons[$0] == nil }
}

final class CoverageTests: XCTestCase {
    static let headers = [
        "ricemath_fluid_compressible.h", "ricemath_fluid_compressible_nozzle_pipeline.h",
        "ricemath_fluid_compressible_pipe_flow.h", "ricemath_fluid_compressible_uncertain.h",
        "ricemath_fluid_compressible_uncertain_calls.h",
        "ricemath_fluid_compressible_uncertain_x28.h", "ricemath_fluid_compressible_x28.h",
    ]

    static func headerNames() throws -> [String] {
        var text = ""
        for name in headers { text += try Repo.text("capi/include/" + name) + "\n" }
        return functionNames(inHeaders: text)
    }

    static func wrapperSource() throws -> String {
        let folder = Repo.root.appendingPathComponent("swift/Sources/RiceMathFluidCompressible")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        var text = ""
        for file in files.sorted() where file.hasSuffix(".swift") {
            text += try String(contentsOf: folder.appendingPathComponent(file), encoding: .utf8)
        }
        return text
    }

    static func reasons() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try Repo.text("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.isEmpty { continue }
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(cells.count, 2, "a line of not-in-this-package.tsv needs a reason")
            if cells.count == 2 { out[cells[0]] = cells[1] }
        }
        return out
    }

    /// Given the C headers, when the names are read, then each name has a call or a reason.
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the headers")
        let reasons = try Self.reasons()
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names an unknown function \(name)")
        }
        let missing = missingNames(names, source: try Self.wrapperSource(), reasons: reasons)
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
    }

    /// Given a function with no call and no reason, when the check runs, then it names the function.
    func testTheCheckNamesAMissingFunction() {
        let names = ["rm_comp_alpha", "rm_comp_beta", "rm_comp_gamma_batch"]
        let source = "x = rm_comp_alpha(1)"
        XCTAssertEqual(
            missingNames(names, source: source, reasons: [:]), ["rm_comp_beta", "rm_comp_gamma_batch"])
        XCTAssertEqual(
            missingNames(names, source: source, reasons: ["rm_comp_beta": "r"]), ["rm_comp_gamma_batch"])
    }

    /// Given a header text with a macro and a bulk call, when the names are read, then both forms are found.
    func testNamesOfBulkAndBatchCallsAreRead() {
        let text = "int32_t rm_comp_a_batch(double *x, int32_t n);\nconst char *rm_comp_version(void);\n"
            + "int32_t rm_comp_m##S(T x);\n/* int32_t rm_comp_hidden(void); */"
        XCTAssertEqual(functionNames(inHeaders: text), ["rm_comp_a_batch", "rm_comp_version"])
    }
}
