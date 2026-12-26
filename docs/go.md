# Pure Go package

`go/` ports all 50 public functions of the Rust crate to package `fluidcompressible`. It computes one-dimensional flow of a perfect gas with constant `gamma`.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Module, floating types, errors, branches and fixture reader | done |
| 2 | Isentropic ratios and inverse functions | done |
| 3 | Normal shock ratios and inverse functions | done |
| 4 | Oblique shock angles and wave-angle solver | done |
| 5 | Prandtl-Meyer expansion and Mach angle | done |
| 6 | Fanno ratios and inverse functions | done |
| 7 | Rayleigh ratios and inverse functions; all public functions ported | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/fluid-compressible`; the package name is `fluidcompressible`. It uses the standard library only, with no third-party module. The pure Go package needs no Rust toolchain or C compiler.

Install it with `go get ricemath.com/fluid-compressible@v0.1.2`. To build it from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible
cd ricemath-fluid-compressible/go
go test ./...
```

See [go/README.md](../go/README.md) for the package overview and [go/INSTALL.md](../go/INSTALL.md) for more ways to install.

## API

Each computing function returns `(T, error)`, where `T` satisfies the type set `Float`: `~float32 | ~float64`. Both built-in types and named types with those underlying types work. Floating arguments and the result use the same type. Untyped decimal arguments infer `float64`; use `[float32]` or typed inputs for `float32` calculations.

Arguments follow the Rust order: `gamma` first where present, then the numeric arguments, then the caller's `Regime` or `ShockBranch` where required. `MachAngle` takes only `mach`; `PrandtlMeyerMaxAngle` takes only `gamma`. The branch is explicit; pass one of the named constants below.

Ratios, Mach numbers and `gamma` have no unit. Angles (`beta`, `theta`, `nu`, `turn` and angle results) are in radians. The Fanno parameter `4 f L* / D` uses the Fanning friction factor `f`; the Darcy factor is `4 f`. A star denotes the sonic state of the same Fanno or Rayleigh flow; for isentropic area, `A*` is the critical area. Index `0` denotes stagnation, `1` upstream and `2` downstream. See the [Rust function index](../README.md#function-index) and [specs](../spec/) for each quantity, argument and domain.

| Rust function | Go function |
| --- | --- |
| `fanno_density_ratio` | `FannoDensityRatio` |
| `fanno_friction_parameter` | `FannoFrictionParameter` |
| `fanno_pressure_ratio` | `FannoPressureRatio` |
| `fanno_temperature_ratio` | `FannoTemperatureRatio` |
| `fanno_total_pressure_ratio` | `FannoTotalPressureRatio` |
| `fanno_velocity_ratio` | `FannoVelocityRatio` |
| `fanno_mach_from_friction_parameter` | `FannoMachFromFrictionParameter` |
| `fanno_mach_from_pressure_ratio` | `FannoMachFromPressureRatio` |
| `fanno_mach_from_temperature_ratio` | `FannoMachFromTemperatureRatio` |
| `fanno_mach_from_total_pressure_ratio` | `FannoMachFromTotalPressureRatio` |
| `isentropic_area_ratio` | `IsentropicAreaRatio` |
| `isentropic_density_ratio` | `IsentropicDensityRatio` |
| `isentropic_pressure_ratio` | `IsentropicPressureRatio` |
| `isentropic_temperature_ratio` | `IsentropicTemperatureRatio` |
| `isentropic_mach_from_area_ratio` | `IsentropicMachFromAreaRatio` |
| `isentropic_mach_from_density_ratio` | `IsentropicMachFromDensityRatio` |
| `isentropic_mach_from_pressure_ratio` | `IsentropicMachFromPressureRatio` |
| `isentropic_mach_from_temperature_ratio` | `IsentropicMachFromTemperatureRatio` |
| `normal_shock_density_ratio` | `NormalShockDensityRatio` |
| `normal_shock_mach` | `NormalShockMach` |
| `normal_shock_pitot_ratio` | `NormalShockPitotRatio` |
| `normal_shock_pressure_ratio` | `NormalShockPressureRatio` |
| `normal_shock_temperature_ratio` | `NormalShockTemperatureRatio` |
| `normal_shock_total_pressure_ratio` | `NormalShockTotalPressureRatio` |
| `normal_shock_mach_from_density_ratio` | `NormalShockMachFromDensityRatio` |
| `normal_shock_mach_from_downstream_mach` | `NormalShockMachFromDownstreamMach` |
| `normal_shock_mach_from_pressure_ratio` | `NormalShockMachFromPressureRatio` |
| `normal_shock_mach_from_temperature_ratio` | `NormalShockMachFromTemperatureRatio` |
| `normal_shock_mach_from_total_pressure_ratio` | `NormalShockMachFromTotalPressureRatio` |
| `oblique_shock_deflection` | `ObliqueShockDeflection` |
| `oblique_shock_downstream_mach` | `ObliqueShockDownstreamMach` |
| `oblique_shock_max_deflection` | `ObliqueShockMaxDeflection` |
| `oblique_shock_max_deflection_wave_angle` | `ObliqueShockMaxDeflectionWaveAngle` |
| `oblique_shock_sonic_deflection` | `ObliqueShockSonicDeflection` |
| `oblique_shock_sonic_wave_angle` | `ObliqueShockSonicWaveAngle` |
| `oblique_shock_wave_angle` | `ObliqueShockWaveAngle` |
| `expansion_fan_mach` | `ExpansionFanMach` |
| `mach_angle` | `MachAngle` |
| `prandtl_meyer_angle` | `PrandtlMeyerAngle` |
| `prandtl_meyer_mach` | `PrandtlMeyerMach` |
| `prandtl_meyer_max_angle` | `PrandtlMeyerMaxAngle` |
| `rayleigh_density_ratio` | `RayleighDensityRatio` |
| `rayleigh_pressure_ratio` | `RayleighPressureRatio` |
| `rayleigh_temperature_ratio` | `RayleighTemperatureRatio` |
| `rayleigh_total_pressure_ratio` | `RayleighTotalPressureRatio` |
| `rayleigh_total_temperature_ratio` | `RayleighTotalTemperatureRatio` |
| `rayleigh_velocity_ratio` | `RayleighVelocityRatio` |
| `rayleigh_mach_from_pressure_ratio` | `RayleighMachFromPressureRatio` |
| `rayleigh_mach_from_total_pressure_ratio` | `RayleighMachFromTotalPressureRatio` |
| `rayleigh_mach_from_total_temperature_ratio` | `RayleighMachFromTotalTemperatureRatio` |

| Rust type, variant or constant | Go name |
| --- | --- |
| `Float` (`f32`, `f64`) | `Float` (`float32`, `float64`) |
| `Regime` | `Regime` |
| `Regime::Subsonic` | `RegimeSubsonic` |
| `Regime::Supersonic` | `RegimeSupersonic` |
| `ShockBranch` | `ShockBranch` |
| `ShockBranch::Weak` | `ShockBranchWeak` |
| `ShockBranch::Strong` | `ShockBranchStrong` |
| `Error` | `error` with one of the three concrete pointer types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError` with `Name`, `Reason`; `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError` with `Reason`; `ErrNoValue` |
| `Error::NoConvergence { reason }` | `*NoConvergenceError` with `Reason`; `ErrNoConvergence` |
| Crate version | `Version` |

`Regime.String()` returns `subsonic` or `supersonic`; `ShockBranch.String()` returns `weak` or `strong`. Use only the named branch constants: these methods panic for an invalid integer value.

## Nozzle flow, pipeline formulas and compressor work

These 31 functions are in `nozzle.go`, `pipeline_formulas.go` and `compression_work.go`. They work for `float32` and `float64`. Each one returns the value and an error. The plain call comes first:

```go
mdot, err := fc.NozzleChokedMassFlow(1e-4, 1e6, 300.0, 1.4, 287.0) // 0.233356 kg/s
q, err := fc.PipelineFlow(fc.PipelineWeymouth, fc.NewPipelineInput(0.693, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6)) // 34.8666 m^3/s
```

The gate runs this example (`Example_nozzlePipeline`). Units are SI: Pa, K, m, m^2, J/(kg K), kg/s. `k` is the ratio of specific heats.

- Nozzle: `NozzleMassFlowParameter`, `NozzleChokedFlowParameter`, `NozzleMassFlow`, `NozzleChokedMassFlow`, `NozzleThroatAreaForMassFlow`, `NozzleCriticalPressureRatio`, `NozzleDischargeMassFlow` (result `DischargeFlow` with `MassFlow` and `Choked`), `NozzleRatios` (result `NozzlePressureRatios` with `R1`, `R2`, `R3`), `NozzleRegimeOf` (result `NozzleRegime`), `NozzleShockLocation` (result `NozzleShock`), `NozzleThrustCoefficient`, `NozzleThrust`, `NozzleCharacteristicVelocity`, `NozzleSpecificImpulse`.
- Pipeline: `PipelineFlow`, `PipelineFlowAll` (the eight flows in an array), `PipelineInletPressure`, `PipelineOutletPressure`, `PipelineLength`, `PipelineDiameter`. The input is `PipelineInput`; `NewPipelineInput` sets the defaults (288.7 K, 101325 Pa, `z` 1, efficiency 1, viscosity 1e-5 Pa s).
- Compressor work: `IsothermalWorkCompression`, `IsentropicWorkCompression`, `IsentropicTRiseCompression`, `PolytropicExponent`, `PolytropicEfficiencyFromExponent`, `IsentropicEfficiencyFromPolytropic`, `PolytropicEfficiencyFromIsentropic`, `CompressionPower`, `CompressionPowerMass`.

Errors: `InvalidInputError` names the first bad input. `NoValueError` means the inputs are valid but there is no result (for example `NozzleShockLocation` when the regime is not `NozzleShockInside`). The `_u` forms of the Rust crate are not in Go yet.

## Errors

A successful call returns a value and `nil`. An error returns zero and an error; check the error before using the numeric result. Inputs must be finite, and `gamma` must exceed 1. Checks run in argument order, with `gamma` first. Each function's Go comment gives its additional domain restrictions.

| Sentinel for `errors.Is` | Concrete type for `errors.As` | Meaning |
| --- | --- | --- |
| `ErrInvalidInput` | `*InvalidInputError` | An argument is outside its domain; `Name` identifies it and `Reason` explains why |
| `ErrNoValue` | `*NoValueError` | Valid inputs have no finite result on the chosen branch; `Reason` explains why |
| `ErrNoConvergence` | `*NoConvergenceError` | The solver reached its step limit; `Reason` identifies the iteration |

Use `errors.Is(err, fluidcompressible.ErrInvalidInput)` to test the kind, including through a wrapping error. Use `var detail *fluidcompressible.InvalidInputError` and `errors.As(err, &detail)` to read its fields. The same pattern works for the other two types. The [example](#example) demonstrates both operations.

The concrete types' `Error()` texts match Rust `Display`:

```text
invalid input {name}: {reason}
no value: {reason}
no convergence: {reason}
```

The braces stand for the fields' text. The sentinels themselves have the texts `invalid input`, `no value` and `no convergence`.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental functions use different algorithms from Rust's `libm`, and Go computes the `float32` transcendental operations in `float64` before rounding to `float32`. Go results can therefore differ from Rust results in the last bits: they are not guaranteed to be bit-identical to Rust.

The Go tests hold every result within the tolerance of its generated fixture row, using the same bounds as the Rust tests: `|result - oracle| <= k * eps * scale`. Here `eps` is `2^-52` for `float64` and `2^-23` for `float32`; the row supplies `k` and `scale`. These are fixture tolerances, not a promise of identical bits.

Products that feed a sum are written `T(x*y) + z`, with an explicit conversion that rounds the product before addition. This prevents any architecture from fusing the operations into an FMA (fused multiply-add).

## Tests

The Go tests replay `tests/fixtures/values.tsv` (6653 `float64` rows) and `tests/fixtures/values_f32.tsv` (6609 `float32` rows). They check oracle bounds, error kinds and argument names, the independent float64 comparison where present, monotonicity, identities and inverse round trips. These fixtures are shared with Rust and generated by `tools/oracle/gen_fixtures.py`; Go tests need no Python packages.

Run `nice -n 10 tools/gate.sh` from the repository root.

The Go steps use the following commands (`go/` is the working directory for Go commands; the formatter commands below run from the repository root):

```sh
gofumpt -l go
goimports -l go
```

Both formatter lists must be empty. In `go/`:

```sh
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` uses `go/.golangci.yml`. The gate skips unavailable optional tools with a `SKIPPED:` line. Without a C compiler it runs tests and benchmarks with `CGO_ENABLED=0` and reports that the race detector is skipped.

The gate also cross builds with `CGO_ENABLED=0`:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os=${pair%/*}; arch=${pair#*/}
  CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

`linux/s390x` checks the big-endian target. Cross builds check compilation; they do not execute tests on those targets. The Go steps use `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`. A successful full gate ends with `GATE GREEN`.

## Example

[go/example_test.go](../go/example_test.go) contains five executable examples. Their inputs come from the first successful row of each function in `values.tsv`; the error example uses its first error row. Each `Output` block is checked by `go test`, with numeric values printed to 10 significant digits.

For a small program, import `"errors"`, `"fmt"` and `"ricemath.com/fluid-compressible"`.

Put the following two snippets in `main`. They are the marked code of `ExampleIsentropicTemperatureRatio` and `Example_errors`, respectively. `TestDocsGoHoldsTheExample` checks both snippets and their combined output; `TestDocsGoNamesEveryFunction` checks every function name in the API table.

```go
ratio, err := fluidcompressible.IsentropicTemperatureRatio(1.4, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("T0/T: %.10g\n", ratio)
```

```go
_, inputErr := fluidcompressible.IsentropicTemperatureRatio(1.0, 2.0)
fmt.Printf("invalid input: %t\n", errors.Is(inputErr, fluidcompressible.ErrInvalidInput))
var detail *fluidcompressible.InvalidInputError
if errors.As(inputErr, &detail) {
	fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", inputErr)
```

<!-- expected output of go/example_test.go -->
```text
T0/T: 1
invalid input: true
argument: gamma; reason: must be finite and greater than 1
error: invalid input gamma: must be finite and greater than 1
```

Run the examples and document checks from `go/`: `go test -race -run 'Example|Docs' -v ./...`.

## Uncertainty

Every function listed in `docs/uncertainty-scope.md` has a `U` form that takes
`Measured` values in the plain order and a `Propagate` form that takes slices
and a correlation matrix. This includes the functions that cross a formula seam
(total pressure ratio of a normal shock, the Rayleigh total temperature ratio,
the Prandtl-Meyer functions), the inverses that take a regime or a branch, and the
functions with several outputs (shock polar, regular reflection, vibrational
shock, cone flow). A regime or a branch is a plain argument after the measured
values. The plain calls do not change: the plain and the uncertain call side by
side, and the plain result bits stay the same. A function with several outputs
returns one `Field` for each output; a `Field` with `Err` set holds NaN.

```go
t, err := fluidcompressible.IsentropicTemperatureRatio(1.4, 2.0)
u, err := fluidcompressible.IsentropicTemperatureRatioU(
	fluidcompressible.Measured[float64]{Value: 1.4, StdDev: 0.01},
	fluidcompressible.Measured[float64]{Value: 2.0, StdDev: 0.02},
)
// u.Value has the same bits as t; u.StdDev is the propagated standard deviation.
```

A `near_limit` warning is visible in `u.Warning` with a nil error. An output that
has no correct standard deviation returns an `*UnavailableError`; use `errors.As`.

## cgo package

The optional package `ricemath.com/fluid-compressible/cgo`
returns the Rust results through the C library. Build the static library from the
repository root before building a cgo consumer:

```sh
cargo build --release -p ricemath-fluid-compressible-capi
```

It requires cgo and a C compiler. The package links the release static library in
`target/release/` and the system libraries `dl`, `pthread`, and `m` with the supplied
Linux linker flags. Keep the repository layout when using a local module replacement.

```go
import (
    fluidcompressible "ricemath.com/fluid-compressible"
    fluidcompressiblecgo "ricemath.com/fluid-compressible/cgo"
)

// All 50 computing functions have float64 and float32 entry points.
y, err := fluidcompressiblecgo.IsentropicTemperatureRatio(1.4, 2)
y32, err32 := fluidcompressiblecgo.IsentropicTemperatureRatioF32(1.4, 2)
_ = fluidcompressible.RegimeSubsonic // Branch types and typed errors use the pure Go package.
```

Functions use the pure Go names for `float64`; the `F32` suffix selects `float32`.
Use `fluidcompressible.Regime` and `fluidcompressible.ShockBranch` with branch
functions, and `errors.As` or `errors.Is` with the pure Go error types and sentinels.
Every C call has its own output and error record, including concurrent calls.
Invalid branch codes are rejected by the C API before numeric inputs are checked;
the pure Go API requires callers to supply a valid branch constant.
With `CGO_ENABLED=0`, the package contains only its package documentation and
exports no computing functions. The pure Go package supports the cross builds.

One run on CPU model **Intel(R) Xeon(R) CPU @ 2.80GHz**, using the first successful
fixture row for each function:

```sh
cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/
```

| Benchmark | ns/op |
| --- | ---: |
| RayleighPressureRatioGo | 2682 |
| RayleighPressureRatioCgo | 23516 |
| IsentropicTemperatureRatioGo | 3298 |
| IsentropicTemperatureRatioCgo | 24383 |

These single-iteration measurements include cold-call overhead and are not steady
state throughput estimates. Use the pure Go package by default for easy deployment,
cross builds, and lower call overhead. Choose cgo when the exact Rust result bits
for the same precision and inputs are required. Agreement tests replay both
precision fixture files against the oracle; equal bits are not required between
the two implementations.
