// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathFluidCompressible",
    products: [
        .library(name: "RiceMathFluidCompressible", targets: ["RiceMathFluidCompressible"]),
        .executable(
            name: "RiceMathFluidCompressibleExample",
            targets: ["RiceMathFluidCompressibleExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFluidCompressible", path: "Sources/CRiceMathFluidCompressible"),
        .target(
            name: "RiceMathFluidCompressible",
            dependencies: ["CRiceMathFluidCompressible"]),
        .executableTarget(
            name: "RiceMathFluidCompressibleExample",
            dependencies: ["RiceMathFluidCompressible"]),
        .testTarget(
            name: "RiceMathFluidCompressibleTests",
            dependencies: ["RiceMathFluidCompressible"],
            path: "tests/RiceMathFluidCompressibleTests"),
    ],
    swiftLanguageModes: [.v6]
)
