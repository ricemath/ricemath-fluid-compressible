package fluidcompressible

// Regime selects the dimensionless Mach solution below or above 1; no errors.
type Regime int

const (
	// RegimeSubsonic selects M <= 1 (dimensionless); no errors.
	RegimeSubsonic Regime = iota
	// RegimeSupersonic selects M >= 1 (dimensionless); no errors.
	RegimeSupersonic
)

// String returns the dimensionless branch name, or "unknown" for an invalid value.
func (r Regime) String() string {
	switch r {
	case RegimeSubsonic:
		return "subsonic"
	case RegimeSupersonic:
		return "supersonic"
	}
	return "unknown"
}

// ShockBranch selects the smaller or larger attached wave angle in radians; no errors.
type ShockBranch int

const (
	// ShockBranchWeak selects the smaller wave angle beta (radians); no errors.
	ShockBranchWeak ShockBranch = iota
	// ShockBranchStrong selects the larger wave angle beta <= pi/2 (radians); no errors.
	ShockBranchStrong
)

// String returns the wave-angle branch name, or "unknown" for an invalid value.
func (b ShockBranch) String() string {
	switch b {
	case ShockBranchWeak:
		return "weak"
	case ShockBranchStrong:
		return "strong"
	}
	return "unknown"
}
