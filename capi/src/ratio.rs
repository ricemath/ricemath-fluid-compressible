//! Helpers of the `_ratio` and `_i64` forms in `number_forms.rs`.
use crate::{Error, RmCompErrorDetail, fault_of, finish, invoke};
use ricemath_fluid_compressible::{ExactNumber, Fraction};

/// An exact ratio `num / den` (the C type `rm_ratio`). `den` is not 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RmRatio {
    /// The numerator.
    pub num: i64,
    /// The denominator.
    pub den: i64,
}

/// The pair of a ratio, for the exact core forms.
#[must_use]
pub const fn pair(x: RmRatio) -> (i64, i64) {
    (x.num, x.den)
}

/// The `double` of a ratio, rounded one time; `None` for the denominator 0.
#[must_use]
pub fn real(x: RmRatio) -> Option<f64> {
    pair(x).to_f64()
}

/// The `double` of an integer; `None` when `double` cannot hold it (it is not rounded).
#[must_use]
pub fn whole(x: i64) -> Option<f64> {
    x.to_f64()
}

/// The status of an input that is not an exact number: `RM_COMP_INVALID_INPUT` with the name.
pub fn refuse(name: &'static str, names: &[&str], detail: *mut RmCompErrorDetail) -> i32 {
    let error = Error::InvalidInput {
        name,
        reason: "must be an integer that `double` holds, or a ratio with a denominator other than 0",
    };
    finish(Err(fault_of(&error, names)), detail)
}

fn fit(value: Fraction) -> Result<RmRatio, Error> {
    match (i64::try_from(value.numer()), i64::try_from(value.denom())) {
        (Ok(num), Ok(den)) => Ok(RmRatio { num, den }),
        _ => Err(Error::NoValue {
            reason: "the exact result does not fit in an rm_ratio",
        }),
    }
}

/// Runs an exact core form and writes its result to `out`, only on success.
pub(crate) fn exact(
    out: *mut RmRatio,
    names: &[&str],
    detail: *mut RmCompErrorDetail,
    call: impl FnOnce() -> Result<Fraction, Error>,
) -> i32 {
    finish(
        invoke(
            out.is_null(),
            names,
            || Ok(()),
            |()| call().and_then(fit),
            |value| {
                // SAFETY: invoke checked non-null; the caller guarantees valid exclusive storage.
                unsafe { *out = value };
            },
        ),
        detail,
    )
}
