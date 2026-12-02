package fluidcompressible

// Regime selects the dimensionless Mach solution below or above 1; no errors.
type Regime int

const (
	// RegimeSubsonic selects M <= 1 (dimensionless); no errors.
	RegimeSubsonic Regime = iota
	// RegimeSupersonic selects M >= 1 (dimensionless); no errors.
	RegimeSupersonic
)

// String returns the dimensionless branch name, or an empty string for an invalid value.
func (r Regime) String() string {
	return map[Regime]string{RegimeSubsonic: "subsonic", RegimeSupersonic: "supersonic"}[r]
}

// ShockBranch selects the smaller or larger attached wave angle in radians; no errors.
type ShockBranch int

const (
	// ShockBranchWeak selects the smaller wave angle beta (radians); no errors.
	ShockBranchWeak ShockBranch = iota
	// ShockBranchStrong selects the larger wave angle beta <= pi/2 (radians); no errors.
	ShockBranchStrong
)

// String returns the wave-angle branch name, or an empty string for an invalid value.
func (b ShockBranch) String() string {
	return map[ShockBranch]string{ShockBranchWeak: "weak", ShockBranchStrong: "strong"}[b]
}
