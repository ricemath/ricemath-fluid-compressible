package fluidcompressible_test

import (
	"errors"
	"fmt"

	fluidcompressible "github.com/ricemath/ricemath-fluid-compressible-rust/go"
)

func ExampleIsentropicTemperatureRatio() {
	// docs:start
	ratio, err := fluidcompressible.IsentropicTemperatureRatio(1.4, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("T0/T: %.10g\n", ratio)
	// docs:end

	// Output:
	// T0/T: 1
}

func ExampleFannoTemperatureRatio() {
	ratio, err := fluidcompressible.FannoTemperatureRatio(1.4, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("T/T*: %.10g\n", ratio)
	// Output:
	// T/T*: 1.2
}

func ExampleFannoMachFromFrictionParameter() {
	ratio, err := fluidcompressible.FannoMachFromFrictionParameter(1.4, 7142857142857111.0, fluidcompressible.RegimeSubsonic)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Mach (subsonic): %.10g\n", ratio)
	// Output:
	// Mach (subsonic): 1e-08
}

func ExampleNormalShockMach() {
	ratio, err := fluidcompressible.NormalShockMach(1.4, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("M2: %.10g\n", ratio)
	// Output:
	// M2: 1
}

func Example_errors() {
	// docs:start
	_, inputErr := fluidcompressible.IsentropicTemperatureRatio(1.0, 2.0)
	fmt.Printf("invalid input: %t\n", errors.Is(inputErr, fluidcompressible.ErrInvalidInput))
	var detail *fluidcompressible.InvalidInputError
	if errors.As(inputErr, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", inputErr)
	// docs:end

	// Output:
	// invalid input: true
	// argument: gamma; reason: must be finite and greater than 1
	// error: invalid input gamma: must be finite and greater than 1
}
