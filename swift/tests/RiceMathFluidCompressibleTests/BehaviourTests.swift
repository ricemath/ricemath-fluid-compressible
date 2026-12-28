import Foundation
import XCTest
import RiceMathFluidCompressible

final class Box: @unchecked Sendable {
    private let lock = NSLock()
    private var bad = 0
    func add(_ count: Int) { lock.lock(); bad += count; lock.unlock() }
    var total: Int { lock.lock(); defer { lock.unlock() }; return bad }
}

final class BehaviourTests: XCTestCase {
    /// Given gamma 1.0, when a call runs, then it throws the input error with its field and position.
    func testErrorsHaveKindFieldAndPosition() throws {
        XCTAssertThrowsError(try isentropicTemperatureRatio(1.0, 2.0)) { error in
            let e = error as! FluidCompressibleError
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.position, 0)
            XCTAssertEqual(e.field, "gamma")
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertTrue(e.description.contains("gamma"))
        }
        XCTAssertThrowsError(try isentropicMachFromAreaRatio(1.4, 2.0, -1)) { error in
            let e = error as! FluidCompressibleError
            XCTAssertEqual(e.position, 2)
            XCTAssertEqual(e.field, "regime")
        }
        XCTAssertEqual(try isentropicTemperatureRatio(1.4, 0.0), 1.0)
        XCTAssertEqual(errorKind(257), .invalidInput)
        XCTAssertFalse(errorKindName(257).isEmpty)
        XCTAssertFalse(statusName(257).isEmpty)
        XCTAssertFalse(version().isEmpty)
    }

    /// Given Double and Float arguments, when a call runs, then each overload returns its own type.
    func testDoubleAndFloatOverloads() throws {
        let d: Double = try isentropicTemperatureRatio(1.4, 2.0)
        let f: Float = try isentropicTemperatureRatio(Float(1.4), Float(2.0))
        near(d, 1.8, 1e-12, "double")
        near(Double(f), 1.8, 1e-6, "float")
        XCTAssertThrowsError(try isentropicTemperatureRatio(Float(1.0), Float(2.0)))
    }

    /// Given values with a result of several numbers, when a call runs, then the array has its length.
    func testRecordsAndPipeline() throws {
        let ratios = try nozzlePressureRatios(2.0, 1.4)
        XCTAssertEqual(ratios.count, 3)
        XCTAssertEqual(try nozzleRegime(2.0, 0.5, 1.4), try nozzleRegime(2.0, 0.5, 1.4))
        let input = PipelineInput(sg: 0.693, tAvg: 277.15, length: 160_000, diameter: 0.34,
                                  p1: 9.0e6, p2: 2.0e6)
        let all = try pipelineFlowAll(input)
        XCTAssertEqual(all.count, 8)
        near(try pipelineFlow(PipelineFormula.weymouth, input), all[0], 1e-12, "weymouth")
        XCTAssertThrowsError(try pipelineFlow(PipelineFormula.weymouth, PipelineInput(
            sg: 0.693, tAvg: 277.15, length: 160_000, diameter: 0.34, p1: 2.0e6, p2: 9.0e6)))
        XCTAssertEqual(try conicalShockFlowTaylorMaccoll(1.4, 2.0, 0.7).count, 3)
    }

    /// Given a measured input, when a call runs, then the result has a standard deviation and a note.
    func testMeasuredAndPropagate() throws {
        let m = try isentropicTemperatureRatio(Measured(1.4), Measured(2.0, stdDev: 0.05))
        near(m.value, 1.8, 1e-12, "value")
        near(m.stdDev, 0.04, 1e-9, "std dev")
        XCTAssertEqual(m.noteKind, .none)
        let p = try isentropicTemperatureRatioPropagate(values: [1.4, 2.0], stdDevs: [0.0, 0.05])
        near(p.outputs[0].stdDev, 0.04, 1e-9, "propagate")
        near(p.gradient[1], 0.8, 1e-9, "gradient")
        XCTAssertThrowsError(try isentropicTemperatureRatio(Measured(1.4), Measured(2.0, stdDev: -1))) {
            XCTAssertEqual(($0 as! FluidCompressibleError).kind, .badStdDev)
        }
        XCTAssertThrowsError(
            try isentropicTemperatureRatioPropagate(values: [1.4], stdDevs: [0.0, 0.05]))
        let near1 = try isentropicTemperatureRatio(Measured(1.4, stdDev: 0.2), Measured(2.0))
        XCTAssertEqual(near1.noteKind, .nearLimit)
        XCTAssertFalse(near1.noteDescription.isEmpty)
    }

    /// Given four threads, when each makes many calls, then every result is right.
    func testFourThreads() {
        let box = Box()
        let group = DispatchGroup()
        for t in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                var bad = 0
                for i in 0..<2000 {
                    let mach = 0.5 + Double((i + t) % 20) * 0.1
                    let got = (try? isentropicTemperatureRatio(1.4, mach)) ?? -1
                    if abs(got - (1 + 0.2 * mach * mach)) > 1e-12 { bad += 1 }
                    if (try? isentropicTemperatureRatio(1.0, mach)) != nil { bad += 1 }
                }
                box.add(bad)
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(box.total, 0)
    }
}
