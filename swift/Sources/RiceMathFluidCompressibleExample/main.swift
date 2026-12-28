import Foundation
import RiceMathFluidCompressible

func show(_ value: Double) -> String {
    String(format: "%.4f", value)
}

do {
    let temperature = try isentropicTemperatureRatio(1.4, 2.0)
    print("temperature ratio T0/T at Mach 2: \(show(temperature))")
    let pressure = try normalShockPressureRatio(1.4, 2.0)
    print("pressure ratio across a normal shock at Mach 2: \(show(pressure))")
    let after = try normalShockMach(1.4, 2.0)
    print("Mach number after the shock: \(show(after))")

    let measured = try isentropicTemperatureRatio(Measured(1.4), Measured(2.0, stdDev: 0.05))
    print("measured ratio: \(show(measured.value)) +/- \(show(measured.stdDev)), "
        + "note: \(measured.noteKind)")

    _ = try isentropicTemperatureRatio(1.0, 2.0)
} catch let error as FluidCompressibleError {
    print("error kind: \(error.kind), input: \(error.field), position: \(error.position)")
}
