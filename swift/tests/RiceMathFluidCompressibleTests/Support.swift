import Foundation
import XCTest

/// Paths of the repository, found from the place of this file.
enum Repo {
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static func text(_ path: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
    }
}

/// Read a number of a data file.
func number(_ text: String) -> Double {
    switch text {
    case "nan": return Double.nan
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    default: return Double(text)!
    }
}

/// Fail when two numbers differ by more than a relative tolerance.
func near(_ got: Double, _ want: Double, _ tolerance: Double, _ what: String,
          file: StaticString = #filePath, line: UInt = #line) {
    XCTAssertLessThanOrEqual(
        abs(got - want), tolerance * max(abs(want), 1e-300),
        "\(what): got \(got), want \(want)", file: file, line: line)
}
