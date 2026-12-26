namespace RiceMath.FluidCompressible;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>Success.</summary>
    Ok = 0,

    /// <summary>An input is outside its domain.</summary>
    InvalidInput = 1,

    /// <summary>No finite value exists for the inputs.</summary>
    NoValue = 2,

    /// <summary>The solver did not converge.</summary>
    NoConvergence = 3,

    /// <summary>The output pointer is null.</summary>
    NullPointer = 4,

    /// <summary>The core call panicked.</summary>
    Panic = 5,

    /// <summary>An unrecognized core error.</summary>
    UnknownError = 6,

    /// <summary>An uncertain output has no correct standard deviation.</summary>
    Unavailable = 7,
}
