package fluidcompressible

import "testing"

func TestRegimeAndShockBranch(t *testing.T) {
	if RegimeSubsonic == RegimeSupersonic || ShockBranchWeak == ShockBranchStrong {
		t.Fatal("branches must differ")
	}
	for got, want := range map[string]string{RegimeSubsonic.String(): "subsonic", RegimeSupersonic.String(): "supersonic", ShockBranchWeak.String(): "weak", ShockBranchStrong.String(): "strong"} {
		if got != want {
			t.Fatalf("got %s, want %s", got, want)
		}
	}
}
