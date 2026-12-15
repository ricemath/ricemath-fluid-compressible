--  Copyright (c) 2026 Kevin J. Rice
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Float_Helpers
  with SPARK_Mode => Off
is
   --  Elementary functions and IEEE arithmetic are outside SPARK proof.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Exp (X : Real) return Real is
   begin
      if (X /= X) or else X = Infinity then
         return X;
      elsif X = -Infinity then
         return 0.0;
      end if;
      return Math.Exp (X);
   exception
      when Constraint_Error =>
         return (if X < 0.0 then 0.0 else Infinity);
   end Exp;
   function Exp_M1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
   begin
      if abs X > 0.5 or else not (abs X <= Real'Last) then
         return Exp (X) - 1.0;
      end if;
      --  Taylor terms avoid subtraction of two values near one.
      for N in 2 .. 64 loop
         Term := Term * (X / Real (N));
         exit when abs Term <= abs Sum * Real'Model_Epsilon * 0.5;
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Exp_M1;
   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if X < -1.0 or else (X /= X) then
         return NaN;
      elsif X = -1.0 then
         return -Infinity;
      elsif U = 1.0 then
         return X;
      elsif X = Infinity then
         return X;
      end if;
      --  Correct the rounding error in the addition before taking log.
      return Math.Log (U) - ((U - 1.0) - X) / U;
   end Ln_1p;
   function Atan2 (X, Y : Real) return Real is
      A : Real := X;
      B : Real := Y;
   begin
      if (X /= X) or else (Y /= Y) then
         return NaN;
      elsif abs X = Infinity or else abs Y = Infinity then
         A := Real'Copy_Sign ((if abs X = Infinity then 1.0 else 0.0), X);
         B := Real'Copy_Sign ((if abs Y = Infinity then 1.0 else 0.0), Y);
      end if;
      if A = 0.0 then
         return
           Real'Copy_Sign
             ((if B < 0.0 or else Real'Copy_Sign (1.0, B) < 0.0
               then Pi
               else 0.0),
              A);
      end if;
      return Math.Arctan (Y => A, X => B);
   end Atan2;
end Ricemath_Float_Helpers;
