with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Compressible
  with SPARK_Mode => On
is
   function Display (Item : Error) return String
   is (case Item.Kind is
         when Invalid_Input  =>
           "invalid input " & Item.Name & ": " & Item.Reason,
         when No_Value       => "no value: " & Item.Reason,
         when No_Convergence => "no convergence: " & Item.Reason);
   function Display (Item : Batch_Error) return String is
      Actual   : constant String := Interfaces.Unsigned_64'Image (Item.Actual);
      Expected : constant String :=
        Interfaces.Unsigned_64'Image (Item.Expected);
   begin
      return
        Item.Input
        & " length "
        & Actual (2 .. Actual'Last)
        & ", expected "
        & Expected (2 .. Expected'Last);
   end Display;
   package body Numerics
     with SPARK_Mode => Off
   is
      --  Elementary functions and IEEE arithmetic are outside SPARK proof.
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Infinity : constant Real := Real'Base (IEEE_Bits.Infinity);
      function From_F64 (X : Long_Float) return Real
      is (if X > Long_Float (Max)
          then Infinity
          elsif X < -Long_Float (Max)
          then -Infinity
          else Real (X));
      function To_F64 (X : Real) return Long_Float
      is (Long_Float (X));
      function Abs_Value (X : Real) return Real
      is (abs X);
      function Minimum (X, Y : Real) return Real
      is (if X < Y then X else Y);
      function Maximum (X, Y : Real) return Real
      is (if X > Y then X else Y);
      function Is_NaN (X : Real) return Boolean
      is (X /= X);
      function Is_Finite (X : Real) return Boolean
      is (X >= -Max and then X <= Max);
      function Sqrt (X : Real) return Real
      is (if X < Zero or else Is_NaN (X)
          then NaN
          elsif X = Infinity
          then X
          else Math.Sqrt (X));
      function Exp (X : Real) return Real is
      begin
         if Is_NaN (X) or else X = Infinity then
            return X;
         elsif X = -Infinity then
            return Zero;
         end if;
         return Math.Exp (X);
      exception
         when Constraint_Error =>
            return (if X < Zero then Zero else Infinity);
      end Exp;
      function Exp_M1 (X : Real) return Real is
         Term : Real := X;
         Sum  : Real := X;
      begin
         if abs X > Half or else not Is_Finite (X) then
            return Exp (X) - One;
         end if;
         --  Taylor terms avoid subtraction of two values near one.
         for N in 2 .. 64 loop
            Term := Term * (X / Real (N));
            exit when abs Term <= abs Sum * Epsilon * Half;
            Sum := Sum + Term;
         end loop;
         return Sum;
      end Exp_M1;
      function Ln (X : Real) return Real
      is (if X < Zero or else Is_NaN (X)
          then NaN
          elsif X = Zero
          then -Infinity
          elsif X = Infinity
          then X
          else Math.Log (X));
      function Ln_1p (X : Real) return Real is
         U : constant Real := One + X;
      begin
         if X < -One or else Is_NaN (X) then
            return NaN;
         elsif X = -One then
            return -Infinity;
         elsif U = One then
            return X;
         elsif X = Infinity then
            return X;
         end if;
         --  Correct the rounding error in the addition before taking log.
         return Ln (U) - ((U - One) - X) / U;
      end Ln_1p;
      function Sin (X : Real) return Real
      is (if Is_Finite (X) then Math.Sin (X) else NaN);
      function Cos (X : Real) return Real
      is (if Is_Finite (X) then Math.Cos (X) else NaN);
      function Tan (X : Real) return Real
      is (if Is_Finite (X) then Math.Tan (X) else NaN);
      function Asin (X : Real) return Real
      is (if abs X <= One then Math.Arcsin (X) else NaN);
      function Atan (X : Real) return Real
      is (if Is_NaN (X)
          then NaN
          elsif X = Infinity
          then Frac_Pi_2
          elsif X = -Infinity
          then -Frac_Pi_2
          else Math.Arctan (X));
      function Atan2 (X, Y : Real) return Real is
      begin
         if Is_NaN (X) or else Is_NaN (Y) then
            return NaN;
         elsif X = Zero then
            return
              (if Real'Copy_Sign (One, Y) < Zero
               then Real'Copy_Sign (Pi, X)
               else X);
         elsif Y = Zero then
            return Real'Copy_Sign (Frac_Pi_2, X);
         elsif abs X = Infinity then
            if abs Y = Infinity then
               return
                 Math.Arctan
                   (Real'Copy_Sign (One, X), Real'Copy_Sign (One, Y));
            end if;
            return Real'Copy_Sign (Frac_Pi_2, X);
         elsif abs Y = Infinity then
            return Real'Copy_Sign ((if Y < Zero then Pi else Zero), X);
         end if;
         return Math.Arctan (X, Y);
      end Atan2;
   end Numerics;
end Ricemath_Fluid_Compressible;
