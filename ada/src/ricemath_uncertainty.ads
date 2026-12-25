--  Copyright (c) 2026 Kevin J. Rice
with Ricemath_Fluid_Compressible;

generic
   type Real is digits <>;
   with package F is new Ricemath_Fluid_Compressible.Numerics (Real);
package Ricemath_Uncertainty with SPARK_Mode => Off is
   --  Floating-point arithmetic needs IEEE behavior.
   --  Check one deviation. Invalid_Input names std_dev: negative, infinite
   --  and NaN deviations are errors.
   function Check_Std_Dev (Name : String; U : Real) return F.Result;
   --  Variance is the double sum of g[i] g[j] u[i] u[j] r[i][j]. An absent
   --  correlation is the identity. The result is the square root, at least 0.
   function Std_Dev (G, U : F.Gradient; R : F.Correlation) return Real
   with
     Pre =>
       G'First = 1
       and then U'First = 1
       and then G'Length = U'Length
       and then R'Length (1) = G'Length
       and then R'Length (2) = G'Length
       and then R'First (1) = 1
       and then R'First (2) = 1;
   function Std_Dev (G, U : F.Gradient) return Real
   with Pre => G'First = 1 and then U'First = 1 and then G'Length = U'Length;
   --  Build the result: the plain nominal value is kept bit for bit.
   --  Names is a comma list. Lows are the lowest valid values of the inputs;
   --  a valid input whose nominal - 2 u is below its low gets near_limit.
   --  A Correlation with no rows means the identity.
   function Build
     (Nominal : Real;
      G, U    : F.Gradient;
      Names   : String;
      Lows    : F.Gradient;
      Values  : F.Gradient;
      R       : F.Correlation) return F.Measured_Result;

   --  Measured form of a plain call by Richardson extrapolation of central
   --  differences. Plain takes the inputs in plain-call order. The value is
   --  the plain result. Names is the comma list of input names; Lows are
   --  the lowest valid inputs. The step stays inside the valid range.
   generic
      with function Plain (X : F.Gradient) return F.Result;
   function Numeric
     (X, U, Lows : F.Gradient; Names : String; R : F.Correlation)
      return F.Measured_Result;

   --  As Numeric, for an inverse of a smooth Forward (gamma, x) function:
   --  the gradient comes from the slopes of Forward at the solution, which
   --  has no solver noise. Two inputs: gamma and the target.
   generic
      with function Plain (X : F.Gradient) return F.Result;
      with function Forward (X : F.Gradient) return F.Result;
   function Numeric_Inverse
     (X, U, Lows : F.Gradient; Names : String; R : F.Correlation)
      return F.Measured_Result;

   --  Measured form of a call with Outputs results. Plain (X, K) is output
   --  K of the plain call. Each output uses Numeric. Cov comes from the
   --  gradients, the deviations and R.
   generic
      Outputs : Positive;
      with function Plain (X : F.Gradient; K : Positive) return F.Result;
   function Numeric_Set
     (X, U, Lows : F.Gradient; Names : String; R : F.Correlation)
      return F.Measured_Set_Result;
end Ricemath_Uncertainty;
