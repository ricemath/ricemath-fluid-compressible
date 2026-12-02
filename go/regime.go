package fluidcompressible

// Regime selects the dimensionless Mach solution below or above 1; no errors.
type Regime int

// RegimeSubsonic selects M <= 1 (dimensionless); no errors.
const RegimeSubsonic Regime = 0

// RegimeSupersonic selects M >= 1 (dimensionless); no errors.
const RegimeSupersonic Regime = 1

// String returns the dimensionless branch name, and panics for an invalid value.
func (r Regime) String() string { return [...]string{"subsonic", "supersonic"}[r] }

// ShockBranch selects the smaller or larger attached wave angle in radians; no errors.
type ShockBranch int

// ShockBranchWeak selects the smaller wave angle beta (radians); no errors.
const ShockBranchWeak ShockBranch = 0

// ShockBranchStrong selects the larger wave angle beta <= pi/2 (radians); no errors.
const ShockBranchStrong ShockBranch = 1

// String returns the wave-angle branch name, and panics for an invalid value.
func (b ShockBranch) String() string { return [...]string{"weak", "strong"}[b] }
