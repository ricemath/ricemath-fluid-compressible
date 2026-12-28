import Foundation
import XCTest
@testable import RiceMathFluidCompressible

final class ReplayTests: XCTestCase {
    /// Replay one value file; return the names of the functions and the count of rows.
    func replay(_ path: String, single: Bool) throws -> (Set<String>, Int) {
        var seen = Set<String>()
        var rows = 0
        let eps = single ? pow(2.0, -23.0) : pow(2.0, -52.0)
        for line in try Repo.text(path).split(separator: "\n", omittingEmptySubsequences: true) {
            if line.hasPrefix("#") || line.hasPrefix("function") { continue }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            var args: [Double] = []
            for i in [1, 3, 4] where f[i] != "-" {
                args.append(single ? Double(Float(number(f[i]))) : number(f[i]))
            }
            let code: Int32? = f[2] == "-" ? nil : (f[2] == "supersonic" || f[2] == "strong" ? 1 : 0)
            let outcome: Result<Double, Error>
            if single {
                guard let call = scalarCallsF32[f[0]] else { XCTFail("no call for \(f[0])"); continue }
                outcome = Result { Double(try call(args.map { Float($0) }, code)) }
            } else {
                guard let call = scalarCalls[f[0]] else { XCTFail("no call for \(f[0])"); continue }
                outcome = Result { try call(args, code) }
            }
            checkRow(f, outcome, eps: eps, line: String(line))
            seen.insert(f[0])
            rows += 1
        }
        return (seen, rows)
    }

    func checkRow(_ f: [String], _ outcome: Result<Double, Error>, eps: Double, line: String) {
        switch outcome {
        case .success(let got):
            XCTAssertEqual(f[5], "-", "missing error: \(line)")
            let oracle = number(f[6])
            let bound = number(f[9]) * eps * number(f[8])
            XCTAssertTrue(got.isFinite && abs(got - oracle) <= bound,
                          "oracle mismatch: \(line) got \(got) bound \(bound)")
            if f[10] != "-" {
                let cross = number(f[10])
                XCTAssertLessThanOrEqual(abs(got - cross), bound + abs(cross - oracle),
                                         "cross mismatch: \(line)")
            }
        case .failure(let error):
            guard let error = error as? FluidCompressibleError else {
                XCTFail("wrong error type: \(line)"); return
            }
            XCTAssertNotEqual(f[5], "-", "unexpected error: \(line): \(error)")
            if f[5].hasPrefix("InvalidInput:") {
                XCTAssertEqual(error.kind, .invalidInput, "wrong kind: \(line)")
                XCTAssertEqual(error.field, String(f[5].dropFirst(13)), "wrong field: \(line)")
            } else {
                XCTAssertEqual(error.kind, .noValue, "wrong kind: \(line)")
            }
        }
    }

    func nozzleRows(_ tag: String) throws -> [[Double]] {
        var rows: [[Double]] = []
        for line in try Repo.text("tests/data/nozzle_reference.tsv").split(separator: "\n") {
            let cells = line.split(separator: "\t").map(String.init)
            if cells.first == tag { rows.append(cells.dropFirst().map { Double($0)! }) }
        }
        XCTAssertFalse(rows.isEmpty, "no rows for \(tag)")
        return rows
    }

    /// Replay the rows of the nozzle data; return the names of the functions.
    func replayNozzle() throws -> Set<String> {
        for r in try nozzleRows("critical") { near(try nozzleCriticalPressureRatio(r[0]), r[1], 1e-11, "critical") }
        for r in try nozzleRows("choked_param") { near(try nozzleChokedFlowParameter(r[0]), r[1], 1e-11, "choked") }
        for r in try nozzleRows("param") { near(try nozzleMassFlowParameter(r[1], r[0]), r[2], 1e-11, "param") }
        for r in try nozzleRows("cf") {
            near(try nozzleThrustCoefficient(r[1], r[2], r[0]), r[3], r[1] < 1.01 ? 1e-8 : 1e-11, "cf")
        }
        for r in try nozzleRows("cstar") {
            near(try nozzleCharacteristicVelocity(r[0], r[1], r[2]), r[3], 1e-11, "c*")
        }
        for r in try nozzleRows("isp") { near(try nozzleSpecificImpulse(r[0], r[1]), r[2], 1e-11, "isp") }
        near(try nozzleThrust(0.001, 1e6, 1.5), 1500.0, 1e-15, "thrust")
        return ["nozzle_critical_pressure_ratio", "nozzle_choked_flow_parameter",
                "nozzle_mass_flow_parameter", "nozzle_thrust_coefficient",
                "nozzle_characteristic_velocity", "nozzle_specific_impulse", "nozzle_thrust"]
    }

    /// Given the data that the Java tests replay, when each row runs, then it is inside the tolerance.
    func testReplayFixturesAndNozzleData() throws {
        let (names64, rows64) = try replay("tests/fixtures/values.tsv", single: false)
        let (names32, rows32) = try replay("tests/fixtures/values_f32.tsv", single: true)
        XCTAssertGreaterThan(rows64, 6000, "incomplete replay")
        XCTAssertGreaterThan(rows32, 6000, "incomplete replay")
        XCTAssertEqual(names64, names32)
        print("replay f64: \(rows64) rows, \(names64.count) functions")
        print("replay f32: \(rows32) rows, \(names32.count) functions")
        let nozzle = try replayNozzle()
        let replayed = names64.union(nozzle)
        let headerNames = try CoverageTests.headerNames()
        let plain = Set(headerNames.map { $0.replacingOccurrences(of: "rm_comp_", with: "") }
            .filter { !$0.hasSuffix("_u") && !$0.hasSuffix("_propagate") && !$0.hasSuffix("_f32") })
        for name in plain.subtracting(replayed).sorted() {
            print("no replay data: \(name) (reason: no row in the value files or the nozzle data; "
                  + "the other tests call it)")
        }
        XCTAssertFalse(replayed.isEmpty)
    }
}
