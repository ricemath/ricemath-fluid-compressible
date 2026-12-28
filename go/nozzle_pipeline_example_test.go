package fluidcompressible_test

import (
	"fmt"

	fc "ricemath.com/fluid-compressible"
)

// The choked mass flow of a 1 cm^2 throat, then the Weymouth flow of a pipe.
func Example_nozzlePipeline() {
	mdot, err := fc.NozzleChokedMassFlow(1e-4, 1e6, 300.0, 1.4, 287.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f\n", mdot)
	q, err := fc.PipelineFlow(fc.PipelineWeymouth, fc.NewPipelineInput(0.693, 277.15, 160000.0, 0.34, 9.0e6, 2.0e6))
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.4f\n", q)
	// Output:
	// 0.233356
	// 34.8666
}
