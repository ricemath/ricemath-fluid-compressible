//go:build cgo

package fluidcompressiblecgo

import "testing"

func TestAgreement(t *testing.T) {
    if _, err := IsentropicTemperatureRatio(1.4, 1); err != nil { t.Fatal(err) }
}
