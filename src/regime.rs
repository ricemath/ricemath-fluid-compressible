//! The branch choices of the inverse functions whose value has two answers.
//!
//! Design point C5 (`PLAN.md`): the caller chooses the branch; a function never guesses it.

/// The flow regime of an answer: the Mach number below or above 1.
///
/// Used by the inverse functions whose forward function has the same value at one subsonic
/// and one supersonic Mach number (for example the area ratio `A/A*`). At the value of
/// Mach 1 both branches give 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Regime {
    /// The answer is at most 1.
    Subsonic,
    /// The answer is at least 1.
    Supersonic,
}

/// The branch of the wave angle of an attached oblique shock at a given deflection.
///
/// At a deflection below the maximum deflection two wave angles give it. At the maximum
/// deflection both branches give the same wave angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShockBranch {
    /// The smaller wave angle (between the Mach angle and the wave angle of the maximum
    /// deflection). This is the shock that usually occurs on a wedge.
    Weak,
    /// The larger wave angle (between the wave angle of the maximum deflection and pi / 2).
    Strong,
}

#[cfg(test)]
mod tests {
    use super::{Regime, ShockBranch};

    #[test]
    fn branches_differ() {
        assert_ne!(Regime::Subsonic, Regime::Supersonic);
        assert_ne!(ShockBranch::Weak, ShockBranch::Strong);
    }
}
